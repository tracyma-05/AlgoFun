// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(windows))]
compile_error!("AlgoFun is a Windows app");

mod app;
mod assets;
mod http;
mod logging;
mod platform;
mod store;
mod theme;
mod ui;
mod update;
mod updater;

use app::AlgoFun;
use gpui_kit::component::TitleBar;
use gpui_kit::*;
use ui::main_view::{self, MainView};
use updater::Updater;

fn main() {
    update::handle_updated_arg();
    if !platform::acquire_single_instance() {
        platform::signal_activation();
        return;
    }
    logging::init(&platform::data_dir().join("algofun.log"));
    log::info!("AlgoFun {} starting", env!("CARGO_PKG_VERSION"));
    let settings = store::load_settings();
    gpui_kit::application().with_assets(assets::Assets).run(move |cx: &mut App| {
        gpui_kit::init(cx);
        main_view::bind_keys(cx);
        theme::apply(&settings, cx);
        cx.set_reduce_motion(!platform::animations_enabled());
        let app = cx.new(|_| AlgoFun::new(settings));
        open_main_window(app, cx);
    });
}

fn open_main_window(app: Entity<AlgoFun>, cx: &mut App) {
    let saved = app.read(cx).settings.main_window.filter(|w| platform::rect_on_screen(w.bounds));
    let (bounds, display_id) = match saved {
        Some(w) => initial_bounds(w.bounds, cx),
        None => (Bounds::centered(None, size(px(1360.), px(860.)), cx), None),
    };
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        display_id,
        window_min_size: Some(size(px(860.), px(560.))),
        app_id: Some("AlgoFun".into()),
        ..TitleBar::window_options()
    };
    let opened = gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_window_title("AlgoFun");
        let closing = app.clone();
        window.on_window_should_close(cx, move |window, cx| {
            remember_window(&closing, window, cx);
            closing.update(cx, AlgoFun::shut_down);
            cx.quit();
            true
        });
        let updater = cx.new(|cx| Updater::new(app.clone(), cx));
        cx.new(|cx| MainView::new(app, updater, window, cx))
    });
    cx.spawn(async move |cx| {
        let handle = match opened.await {
            Ok((handle, _)) => handle,
            Err(e) => {
                log::error!("the main window did not open: {e}");
                cx.update(|cx| cx.quit());
                return;
            }
        };
        cx.update(|cx| {
            if let Some(w) = saved {
                place_outside_update(handle, w, cx);
            }
            cx.activate(true);
        });
        // A second start brings this window forward. One pending request is enough.
        let (tx, rx) = async_channel::bounded(1);
        platform::listen_for_activation(move || {
            let _ = tx.try_send(());
        });
        while rx.recv().await.is_ok() {
            if handle.update(cx, |_, window, _| window.activate_window()).is_err() {
                break;
            }
        }
    })
    .detach();
}

/// GPUI takes logical pixels and only the primary monitor's scale; [`platform::place_window`]
/// then puts the window exactly in place.
fn initial_bounds(rect: [i32; 4], cx: &App) -> (Bounds<Pixels>, Option<DisplayId>) {
    let scale = platform::scale_at(rect);
    let [x, y, w, h] = rect.map(|v| v as f32 / scale);
    let bounds = Bounds::new(point(px(x), px(y)), size(px(w), px(h)));
    let display = cx.displays().into_iter().find(|d| d.bounds().contains(&bounds.center())).map(|d| d.id());
    (bounds, display)
}

/// From a thread of its own: moved inside GPUI's update, the resulting `WM_SIZE` arrives while the
/// app is borrowed and GPUI keeps laying out at the old size (see Next.Planner).
fn place_outside_update(handle: AnyWindowHandle, saved: store::SavedWindow, cx: &mut App) {
    if let Ok(hwnd) = handle.update(cx, |_, window, _| platform::hwnd_of(window)) {
        std::thread::spawn(move || platform::place_window(hwnd, saved.bounds, saved.maximized));
    }
}

/// Keeps the main window's place in settings (written after a short pause).
pub(crate) fn remember_window(app: &Entity<AlgoFun>, window: &Window, cx: &mut App) {
    let Some((rect, maximized)) = platform::window_rect(platform::hwnd_of(window)) else { return };
    app.update(cx, |app, cx| {
        // While maximized keep the normal size, so un-maximizing after a restart works.
        let bounds = app.settings.main_window.filter(|_| maximized).map_or(rect, |w| w.bounds);
        app.update_settings(|s| s.main_window = Some(store::SavedWindow { bounds, maximized }), cx);
    });
}
