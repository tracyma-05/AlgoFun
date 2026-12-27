//! Win32 helpers, kept behind safe functions (same approach as Next.Planner).

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::time::Duration;
use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL, MonitorFromPoint};
use windows_sys::Win32::System::Threading as threading;
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::WindowsAndMessaging as wm;

struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        // SAFETY: the handle is valid and owned by this value.
        unsafe { CloseHandle(self.0) };
    }
}

fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(std::iter::once(0)).collect()
}

// ---- data folder -----------------------------------------------------------

/// `%APPDATA%\AlgoFun`, created on first use. `ALGOFUN_DATA_DIR` overrides it for
/// development; such a copy also counts as a separate instance.
pub fn data_dir() -> PathBuf {
    if cfg!(test) {
        // Not where the user's own settings are.
        return std::env::temp_dir();
    }
    let dir = match std::env::var_os("ALGOFUN_DATA_DIR").filter(|d| !d.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("AlgoFun"),
    };
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// Temp file + rename, so a crash never leaves half a file.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

// ---- single instance -----------------------------------------------------------

fn instance_name(what: &str) -> String {
    match std::env::var("ALGOFUN_DATA_DIR") {
        Ok(dir) if !dir.is_empty() => {
            let hash = dir.to_lowercase().bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
            format!("Local\\AlgoFun.{what}.{hash:016x}")
        }
        _ => format!("Local\\AlgoFun.{what}"),
    }
}

/// False if another copy already runs in this session.
pub fn acquire_single_instance() -> bool {
    let name = wide(instance_name("SingleInstance"));
    // SAFETY: plain call; the handle is leaked on purpose, the mutex lives as long as the process.
    unsafe {
        let handle = threading::CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        !handle.is_null() && GetLastError() != ERROR_ALREADY_EXISTS
    }
}

/// Asks the running copy to show its window.
pub fn signal_activation() {
    let name = wide(instance_name("Activate"));
    // The first copy creates the event a moment after taking the lock.
    for _ in 0..20 {
        // SAFETY: the handle is checked and closed by its guard.
        unsafe {
            wm::AllowSetForegroundWindow(wm::ASFW_ANY);
            let event = threading::OpenEventW(threading::EVENT_MODIFY_STATE, 0, name.as_ptr());
            if !event.is_null() {
                let event = OwnedHandle(event);
                threading::SetEvent(event.0);
                return;
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Returns at once if the process has exited already.
pub fn wait_for_process_exit(pid: u32, timeout: Duration) {
    // SAFETY: the handle is checked and closed by its guard.
    unsafe {
        let process = threading::OpenProcess(threading::PROCESS_SYNCHRONIZE, 0, pid);
        if !process.is_null() {
            let process = OwnedHandle(process);
            threading::WaitForSingleObject(process.0, timeout.as_millis().try_into().unwrap_or(u32::MAX - 1));
        }
    }
}

/// Runs `on_signal` on a parked thread each time a second copy starts.
pub fn listen_for_activation(on_signal: impl Fn() + Send + 'static) {
    let name = wide(instance_name("Activate"));
    // SAFETY: an auto-reset event that lives as long as the process.
    let event = unsafe { threading::CreateEventW(std::ptr::null(), 0, 0, name.as_ptr()) } as usize;
    if event == 0 {
        return;
    }
    let thread = std::thread::Builder::new().name("activation".into()).stack_size(64 * 1024);
    let started = thread.spawn(move || {
        // SAFETY: the event is never closed.
        while unsafe { threading::WaitForSingleObject(event as HANDLE, threading::INFINITE) } == 0 {
            on_signal();
        }
    });
    if let Err(e) = started {
        log::warn!("no activation listener: {e}");
    }
}

// ---- window placement (same approach as Next.Planner) ----------------------------

/// The native handle of a GPUI window (0 when there is none).
pub fn hwnd_of(window: &gpui_kit::Window) -> isize {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window).map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
        _ => 0,
    }
}

/// Outer rectangle in physical pixels `[x, y, w, h]` and whether the window is maximized. `None`
/// while minimized.
pub fn window_rect(hwnd: isize) -> Option<([i32; 4], bool)> {
    let hwnd = hwnd as HWND;
    // SAFETY: plain queries on a window handle.
    unsafe {
        let mut r: RECT = std::mem::zeroed();
        if wm::IsIconic(hwnd) != 0 || wm::GetWindowRect(hwnd, &mut r) == 0 {
            return None;
        }
        Some(([r.left, r.top, r.right - r.left, r.bottom - r.top], wm::IsZoomed(hwnd) != 0))
    }
}

fn center([x, y, w, h]: [i32; 4]) -> POINT {
    POINT { x: x + w / 2, y: y + h / 2 }
}

pub fn rect_on_screen(rect: [i32; 4]) -> bool {
    // SAFETY: plain query.
    rect[2] > 0 && rect[3] > 0 && !unsafe { MonitorFromPoint(center(rect), MONITOR_DEFAULTTONULL) }.is_null()
}

/// Display scale of the monitor under a rectangle's center (1.0 = 96 DPI).
pub fn scale_at(rect: [i32; 4]) -> f32 {
    let (mut dx, mut dy) = (96u32, 96u32);
    // SAFETY: plain query with valid out pointers.
    let hr = unsafe { GetDpiForMonitor(MonitorFromPoint(center(rect), MONITOR_DEFAULTTONEAREST), MDT_EFFECTIVE_DPI, &mut dx, &mut dy) };
    if hr == 0 { dx as f32 / 96.0 } else { 1.0 }
}

/// Moves a window exactly to a physical rectangle. The second call corrects the size after Windows
/// rescaled the window on its way to a monitor with another scale.
pub fn place_window(hwnd: isize, [x, y, w, h]: [i32; 4], maximized: bool) {
    let hwnd = hwnd as HWND;
    // SAFETY: a stale handle only makes the calls fail.
    unsafe {
        for _ in 0..2 {
            wm::SetWindowPos(hwnd, std::ptr::null_mut(), x, y, w, h, wm::SWP_NOZORDER | wm::SWP_NOACTIVATE);
        }
        if maximized {
            wm::ShowWindow(hwnd, wm::SW_MAXIMIZE);
        }
    }
}

/// Whether Windows is set to show animations (设置 > 辅助功能 > 视觉效果).
pub fn animations_enabled() -> bool {
    let mut enabled: i32 = 1;
    // SAFETY: the call writes one BOOL into a valid place.
    let ok = unsafe { wm::SystemParametersInfoW(wm::SPI_GETCLIENTAREAANIMATION, 0, (&raw mut enabled).cast(), 0) };
    ok == 0 || enabled != 0
}
