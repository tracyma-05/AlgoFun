//! Self-update through Next.Hub, the same as in Next.Calculator. Everything here blocks: call it off the UI
//! thread. The state and the timing are in `updater.rs`.
//!
//! 1. **Check.** `GET {HUB_URL}api/app/desktop-apps/algofun/latest` returns the latest release. Is it newer
//!    than `CARGO_PKG_VERSION`?
//! 2. **Prepare.** Download this platform's zip into the work folder, compare its SHA-256 with the manifest, extract
//!    it and find the app inside.
//! 3. **Install.** A running exe can be renamed. So the running app swaps the files itself: each shipped file already
//!    installed is moved into the work folder's `backup` and the new one copied in. Any failure moves everything back.
//!    Then the new version starts with `--updated <pid>` and this process quits; the new one waits for it to exit
//!    before taking the single-instance lock.
//! 4. **Next start.** The work folder (the backup and the log) is deleted.
//!
//! User data lives in `%APPDATA%\AlgoFun`, so nothing has to be carried over. Errors are messages a user can
//! act on.

use anyhow::{Result, anyhow, bail};
use chrono::{DateTime, Utc};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError, TryLockError};
use std::time::Duration;

const HUB_URL: &str = "https://www.lemontree.asia/hub-api/";
/// Next.Hub desktop-app key (Hub: Apps → algofun).
const APP_KEY: &str = "algofun";
/// Package this build installs, as named in the manifest's `downloads` and in the package file names.
const PLATFORM: &str = if cfg!(target_arch = "aarch64") { "win-arm64" } else { "win-x64" };
/// `algofun.exe --updated <pid>`: started by the previous version after an update.
const UPDATED_ARG: &str = "--updated";
/// Overrides the manifest address (testing against a local server).
const URL_ENV: &str = "ALGOFUN_UPDATE_URL";
/// Inside the app folder, so the swap is a rename on one volume. Named after the app: another Next app in the same
/// folder must not delete it.
const WORK_DIR: &str = ".algofun-update";
const LOG_FILE: &str = "update.log";
/// Package links that are installers, not zips: offered as a browser download only.
const INSTALLER_EXTENSIONS: [&str; 6] = [".msi", ".exe", ".msix", ".appx", ".appinstaller", ".dmg"];

const MAX_MANIFEST: u64 = 1 << 20;
const MAX_NOTES_CHARS: usize = 4000;
const MAX_PACKAGE: u64 = 300 << 20;
const MAX_UNPACKED: u64 = 1 << 30;
const MAX_FILES: usize = 1000;

// ---- versions -------------------------------------------------------------------

/// `major.minor.patch.revision`; missing parts are 0, so 1.2 == 1.2.0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version([u64; 4]);

impl Version {
    /// Accepts `1.2`, `1.2.3`, `1.2.3.4` and a leading `v`; ignores SemVer pre-release and build suffixes
    /// (`1.2.3-beta+abc` reads as 1.2.3).
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let text = text.strip_prefix(['v', 'V']).unwrap_or(text);
        let text = text.split(['-', '+']).next()?;
        let parts: Vec<&str> = text.split('.').collect();
        if !(2..=4).contains(&parts.len()) {
            return None;
        }
        let mut version = [0u64; 4];
        for (slot, part) in version.iter_mut().zip(&parts) {
            if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            *slot = part.parse().ok()?;
        }
        Some(Self(version))
    }

    pub fn current() -> Self {
        Self::parse(env!("CARGO_PKG_VERSION")).expect("Cargo.toml version is x.y.z")
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [a, b, c, d] = self.0;
        if d == 0 { write!(f, "{a}.{b}.{c}") } else { write!(f, "{a}.{b}.{c}.{d}") }
    }
}

// ---- manifest -------------------------------------------------------------------

/// A published release, reduced to what this computer needs.
#[derive(Debug, Clone, PartialEq)]
pub struct Release {
    pub version: Version,
    /// The package for [`PLATFORM`]; `None` when the release has none for it.
    pub download: Option<String>,
    /// SHA-256 (lower-case hex) of `download`, when the publisher gave one.
    pub sha256: Option<String>,
    /// A web page for the release: the fallback when there is no package.
    pub page_url: Option<String>,
    pub notes: Option<String>,
    pub published_at: Option<DateTime<Utc>>,
}

impl Release {
    /// What the "下载" button opens: the package, else the release page.
    pub fn browser_url(&self) -> Option<&str> {
        self.download.as_deref().or(self.page_url.as_deref())
    }
}

fn test_url() -> Option<String> {
    std::env::var(URL_ENV).ok().map(|url| url.trim().to_string()).filter(|url| !url.is_empty())
}

/// Where the manifest is read from.
pub fn manifest_url() -> String {
    test_url().unwrap_or_else(|| format!("{HUB_URL}api/app/desktop-apps/{APP_KEY}/latest"))
}

/// Whether to check quietly in the background. Development builds don't, unless pointed at a test manifest.
pub fn background_checks_enabled() -> bool {
    !cfg!(debug_assertions) || test_url().is_some()
}

/// The latest release when it is newer than this build.
pub fn check(url: &str) -> Result<Option<Release>> {
    let unreachable = |e: ureq::Error| {
        log::warn!("update check {url}: {e}");
        anyhow!("连不上升级服务器，请检查网络后重试。")
    };
    let response = crate::http::API
        .get(url)
        // Manifests often carry a short max-age; a proxy honoring it would hide a fresh release.
        .header("Cache-Control", "no-cache")
        .header("Accept", "application/json")
        .call()
        .map_err(unreachable)?;
    let status = response.status().as_u16();
    if status == 404 {
        bail!("还没有发布任何版本。");
    }
    if !(200..300).contains(&status) {
        bail!("升级服务器返回错误（HTTP {status}），请稍后再试。");
    }
    let text = response.into_body().into_with_config().limit(MAX_MANIFEST).read_to_string().map_err(unreachable)?;
    let release = parse_manifest(&text, url).ok_or_else(|| anyhow!("读不懂升级服务器返回的版本信息。"))?;
    if release.version <= Version::current() {
        return Ok(None);
    }
    if release.browser_url().is_none() {
        bail!("{} 已发布，但没有适合这台电脑（{PLATFORM}）的安装包。", release.version);
    }
    Ok(Some(release))
}

/// Parse the manifest (property names case-insensitive, links may be relative):
///
/// ```json
/// { "version": "1.2.0",
///   "downloads": { "win-x64": "https://…/algofun-1.2.0-win-x64.zip" },
///   "checksums": { "win-x64": "<sha256>" },
///   "downloadUrl": "…", "sha256": "…", "pageUrl": "…",
///   "releaseNotes": "…", "publishedAt": "2026-12-01T08:00:00Z" }
/// ```
///
/// A `downloads` entry may also be `{ "url": "…", "sha256": "…" }`. When `downloads` is present the package is picked
/// from it and `downloadUrl` is ignored. The top-level `sha256` belongs to `downloadUrl`, and to the only `downloads`
/// entry when there is exactly one (Next.Hub's shape). `None` when malformed or when it names no version or no link.
fn parse_manifest(json: &str, manifest_url: &str) -> Option<Release> {
    let root: Value = serde_json::from_str(json).ok()?;
    let root = root.as_object()?;
    let version = Version::parse(text_of(root, "version")?)?;
    let link = |s: Option<&str>| s.and_then(|s| resolve_link(s, manifest_url));
    let sum = |s: Option<&str>| s.and_then(normalize_sha256);
    let download_url = link(text_of(root, "downloadUrl"));
    let page_url = link(text_of(root, "pageUrl"));
    let release_sha = sum(text_of(root, "sha256"));

    // platform, link, checksum
    let mut downloads: Vec<(String, String, Option<String>)> = Vec::new();
    if let Some(Value::Object(map)) = field(root, "downloads") {
        for (name, value) in map {
            let (url, sha) = match value {
                Value::String(s) => (link(Some(s)), None),
                Value::Object(o) => (link(text_of(o, "url")), sum(text_of(o, "sha256"))),
                _ => (None, None),
            };
            if let (Some(url), false) = (url, name.trim().is_empty()) {
                downloads.push((name.trim().to_ascii_lowercase(), url, sha));
            }
        }
    }
    if let Some(Value::Object(sums)) = field(root, "checksums") {
        for (name, value) in sums {
            if let Some(entry) = downloads.iter_mut().find(|d| d.0.eq_ignore_ascii_case(name.trim())) {
                entry.2 = entry.2.take().or_else(|| sum(value.as_str()));
            }
        }
    }
    if let [only] = downloads.as_mut_slice() {
        only.2 = only.2.take().or_else(|| release_sha.clone());
    }

    if download_url.is_none() && page_url.is_none() && downloads.is_empty() {
        return None;
    }
    let (download, sha256) = if downloads.is_empty() {
        (download_url, release_sha)
    } else {
        // This platform first, then packages that fit all of Windows or any computer.
        [PLATFORM, "win", "any"]
            .iter()
            .find_map(|want| downloads.iter().find(|d| d.0 == *want))
            .map_or((None, None), |(_, url, sha)| (Some(url.clone()), sha.clone()))
    };
    let notes = text_of(root, "releaseNotes").map(str::trim).filter(|s| !s.is_empty());
    Some(Release {
        version,
        download,
        sha256,
        page_url,
        notes: notes.map(|s| s.chars().take(MAX_NOTES_CHARS).collect()),
        published_at: text_of(root, "publishedAt")
            .and_then(|s| DateTime::parse_from_rfc3339(s.trim()).ok())
            .map(|d| d.with_timezone(&Utc)),
    })
}

fn field<'a>(object: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    object.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v)
}

fn text_of<'a>(object: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    field(object, key).and_then(Value::as_str)
}

/// An http(s) link, resolved against `base` when relative. Anything else is dropped: the link may end up in the
/// default browser.
fn resolve_link(value: &str, base: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    let is_http = |s: &str| {
        let lower = s.to_ascii_lowercase();
        lower.starts_with("https://") || lower.starts_with("http://")
    };
    if is_http(value) {
        return Some(value.to_string());
    }
    if value.contains(':') && !value.starts_with('/') || !is_http(base) {
        return None;
    }
    let scheme_end = base.find("://")? + 3;
    let base_path = base.split(['?', '#']).next().unwrap_or(base);
    if let Some(rest) = value.strip_prefix("//") {
        return Some(format!("{}{rest}", &base[..scheme_end]));
    }
    if value.starts_with('/') {
        let origin_end = base_path[scheme_end..].find('/').map_or(base_path.len(), |i| scheme_end + i);
        return Some(format!("{}{value}", &base_path[..origin_end]));
    }
    let dir_end = base_path.rfind('/').filter(|i| *i >= scheme_end).unwrap_or(base_path.len());
    Some(format!("{}/{value}", &base_path[..dir_end]))
}

/// 64 hex digits, lower-cased; `None` for anything else.
fn normalize_sha256(value: &str) -> Option<String> {
    let value = value.trim();
    (value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit())).then(|| value.to_ascii_lowercase())
}

// ---- installation ---------------------------------------------------------------

/// What an update replaces: the files next to the exe.
#[derive(Debug, Clone)]
struct Install {
    root: PathBuf,
    /// The file name of the exe in `root`.
    exe: PathBuf,
}

impl Install {
    fn current() -> Option<Install> {
        Install::of(&std::env::current_exe().ok()?)
    }

    fn of(exe: &Path) -> Option<Install> {
        Some(Install { root: exe.parent()?.to_path_buf(), exe: exe.file_name()?.into() })
    }

    fn work(&self) -> PathBuf {
        self.root.join(WORK_DIR)
    }
}

/// Why this release can't be installed in place (the dialog then offers a browser download instead); `None` when it
/// can. Writes a test file, so ask once per release.
pub fn why_not_installable(release: &Release) -> Option<String> {
    if cfg!(debug_assertions) {
        return Some("development build".into());
    }
    match Install::current() {
        Some(install) => why_not_installable_in(&install, release),
        None => Some("the app's path is unknown".into()),
    }
}

fn why_not_installable_in(install: &Install, release: &Release) -> Option<String> {
    let Some(url) = &release.download else { return Some("the release has no package for this platform".into()) };
    let path = url.split(['?', '#']).next().unwrap_or(url).to_ascii_lowercase();
    if let Some(ext) = INSTALLER_EXTENSIONS.iter().find(|e| path.ends_with(*e)) {
        return Some(format!("the package is an installer ({ext})"));
    }
    if release.sha256.is_none() {
        return Some("the release gives no SHA-256 for the package".into());
    }
    (!can_write_in(&install.root)).then(|| format!("{} is not writable", install.root.display()))
}

fn can_write_in(dir: &Path) -> bool {
    let probe = dir.join(format!(".write-test-{}", std::process::id()));
    let ok = fs::write(&probe, b"").is_ok();
    let _ = fs::remove_file(&probe);
    ok
}

const DOWNLOADING: u8 = 0;
const CANCELLED: u8 = 1;
const INSTALLING: u8 = 2;

/// One running update, shared with the UI.
#[derive(Default)]
pub struct Progress {
    received: AtomicU64,
    /// 0 while unknown (no Content-Length).
    total: AtomicU64,
    /// A single value, so that a cancel and the start of the file swap can't both win.
    stage: AtomicU8,
    quitting: AtomicBool,
    /// Held while files are being replaced and the new version is started.
    swap: Mutex<()>,
}

impl Progress {
    /// `(received, total)`; total is `None` while unknown.
    pub fn get(&self) -> (u64, Option<u64>) {
        let total = self.total.load(Ordering::Relaxed);
        (self.received.load(Ordering::Relaxed), (total > 0).then_some(total))
    }

    /// Files are being replaced: too late to cancel.
    pub fn is_installing(&self) -> bool {
        self.stage.load(Ordering::SeqCst) == INSTALLING
    }

    /// Stops the update. False once the files are being replaced; it then goes on.
    pub fn cancel(&self) -> bool {
        self.leave_download(CANCELLED) != Err(INSTALLING)
    }

    /// The app exits now. An app folder with half its files replaced would not start again, so a swap that has begun
    /// is waited for (normally milliseconds). The new version is not started then. A download gets a moment to delete
    /// its files; what a stalled one leaves goes at the next start.
    pub fn quit(&self) {
        if !self.cancel() {
            self.quitting.store(true, Ordering::SeqCst);
            drop(self.swap.lock());
            return;
        }
        for _ in 0..25 {
            if !matches!(WORK.try_lock(), Err(TryLockError::WouldBlock)) {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// False when the update was cancelled.
    pub fn start_installing(&self) -> bool {
        self.leave_download(INSTALLING).is_ok()
    }

    fn leave_download(&self, stage: u8) -> std::result::Result<u8, u8> {
        self.stage.compare_exchange(DOWNLOADING, stage, Ordering::SeqCst, Ordering::SeqCst)
    }

    fn check_cancelled(&self) -> Result<()> {
        if self.stage.load(Ordering::SeqCst) == CANCELLED { Err(Cancelled.into()) } else { Ok(()) }
    }
}

/// The user cancelled; nothing is left behind.
#[derive(Debug)]
pub struct Cancelled;

impl fmt::Display for Cancelled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("update cancelled")
    }
}

impl std::error::Error for Cancelled {}

/// One update at a time, and no cleaning up during one: they share the work folder.
static WORK: Mutex<()> = Mutex::new(());

/// The work folder of a running update. Deleted on drop unless it holds the way back.
struct WorkFolder {
    path: PathBuf,
    keep: bool,
    _lock: MutexGuard<'static, ()>,
}

impl WorkFolder {
    fn create(path: PathBuf, progress: &Progress) -> Result<Self> {
        // A cancelled download may still hold it until its next bytes arrive.
        let lock = loop {
            match WORK.try_lock() {
                Ok(lock) => break lock,
                Err(TryLockError::Poisoned(lock)) => break lock.into_inner(),
                Err(TryLockError::WouldBlock) => {
                    progress.check_cancelled()?;
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        };
        if path.exists() {
            fs::remove_dir_all(&path)?;
        }
        fs::create_dir_all(&path)?;
        Ok(Self { path, keep: false, _lock: lock })
    }

    fn backup(&self) -> PathBuf {
        self.path.join("backup")
    }

    fn log(&self, message: &str) {
        log::info!("update: {message}");
        let line = format!("{} {message}\r\n", chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f %:z"));
        // A failing log must never be why an update fails.
        let _ = File::options()
            .create(true)
            .append(true)
            .open(self.path.join(LOG_FILE))
            .and_then(|mut f| f.write_all(line.as_bytes()));
    }
}

impl Drop for WorkFolder {
    fn drop(&mut self) {
        if !self.keep {
            if let Err(e) = fs::remove_dir_all(&self.path) {
                log::warn!("{} could not be deleted: {e}", self.path.display());
            }
        }
    }
}

/// Downloads, verifies and installs the release and starts it. The caller must quit right after: the new copy waits
/// for this process to exit. Errors: [`Cancelled`], or a message for the user; the app folder is then as it was.
pub fn run(release: &Release, progress: &Progress) -> Result<()> {
    if let Some(reason) = why_not_installable(release) {
        bail!("没法自动安装（{reason}），请点「下载」手动安装。");
    }
    let install = Install::current().ok_or_else(|| anyhow!("找不到程序所在的文件夹，请点「下载」手动安装。"))?;
    run_in(&install, release, progress)
}

fn run_in(install: &Install, release: &Release, progress: &Progress) -> Result<()> {
    let result = prepare(install, release, progress).and_then(|prepared| {
        let _swap = progress.swap.lock().unwrap_or_else(PoisonError::into_inner);
        if !progress.start_installing() {
            return Err(Cancelled.into());
        }
        prepared.install_and_start(progress)
    });
    result.map_err(|e| {
        if e.is::<Cancelled>() || is_user_message(&e) {
            return e;
        }
        log::error!("the update failed: {e:#}");
        anyhow!("没能自动安装：{e}。请点「下载」手动安装。")
    })
}

/// `anyhow!` with a text makes a `&str` or a `String`; errors of the system and of libraries are other types.
fn is_user_message(e: &anyhow::Error) -> bool {
    e.is::<&'static str>() || e.is::<String>()
}

/// Downloaded, verified and extracted.
struct Prepared {
    install: Install,
    /// The new version's folder inside the work folder.
    new_root: PathBuf,
    version: Version,
    work: WorkFolder,
}

fn prepare(install: &Install, release: &Release, progress: &Progress) -> Result<Prepared> {
    let (Some(url), Some(expected)) = (&release.download, &release.sha256) else {
        bail!("这个版本没有可以自动安装的安装包，请点「下载」手动安装。");
    };
    let work = WorkFolder::create(install.work(), progress)?;
    let package = work.path.join("package.zip");
    if download(url, &package, progress)? != *expected {
        bail!("下载的安装包已损坏（校验和对不上）。请重试，或点「下载」手动安装。");
    }
    if !is_zip(&package) {
        bail!("安装包不是 zip 压缩包，没法自动安装。请点「下载」手动安装。");
    }
    let staging = work.path.join("staging");
    extract(&package, &staging, progress)?;
    let _ = fs::remove_file(&package);
    let new_root = find_app(&staging, &install.exe, 2)
        .ok_or_else(|| anyhow!("安装包里没有 {}，没法自动安装。请点「下载」手动安装。", install.exe.display()))?;
    Ok(Prepared { install: install.clone(), new_root, version: release.version, work })
}

/// Returns the SHA-256 of what it wrote.
fn download(url: &str, path: &Path, progress: &Progress) -> Result<String> {
    let interrupted = |e: &dyn fmt::Display| {
        log::warn!("update download {url}: {e}");
        anyhow!("下载中断了，请检查网络后重试。")
    };
    let too_large = || anyhow!("安装包太大，没法自动安装。请点「下载」手动安装。");
    let response = crate::http::DOWNLOAD.get(url).call().map_err(|e| interrupted(&e))?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        bail!("下载失败（HTTP {status}），请稍后再试。");
    }
    let total = response.body().content_length();
    if total.is_some_and(|t| t > MAX_PACKAGE) {
        return Err(too_large());
    }
    progress.total.store(total.unwrap_or(0), Ordering::Relaxed);
    let mut reader = response.into_body().into_reader();
    let mut file = File::create_new(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 64 * 1024];
    let mut received = 0u64;
    loop {
        progress.check_cancelled()?;
        let n = reader.read(&mut buffer).map_err(|e| interrupted(&e))?;
        if n == 0 {
            break;
        }
        received += n as u64;
        if received > MAX_PACKAGE {
            return Err(too_large());
        }
        file.write_all(&buffer[..n])?;
        hasher.update(&buffer[..n]);
        progress.received.store(received, Ordering::Relaxed);
    }
    if total.is_some_and(|t| t != received) {
        return Err(interrupted(&format!("{received} of {total:?} bytes")));
    }
    file.sync_all()?;
    Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

fn is_zip(path: &Path) -> bool {
    let mut header = [0u8; 4];
    File::open(path).and_then(|mut f| f.read_exact(&mut header)).is_ok() && header == *b"PK\x03\x04"
}

/// Counts the bytes that come out: the sizes a zip declares can be wrong.
fn extract(package: &Path, folder: &Path, progress: &Progress) -> Result<()> {
    let unusable = || anyhow!("安装包的内容不对，没法自动安装。请点「下载」手动安装。");
    let mut zip = zip::ZipArchive::new(io::BufReader::new(File::open(package)?))?;
    if zip.len() > MAX_FILES {
        return Err(unusable());
    }
    let mut left = MAX_UNPACKED;
    for i in 0..zip.len() {
        progress.check_cancelled()?;
        let mut entry = zip.by_index(i)?;
        // `enclosed_name` refuses paths that lead out of the folder.
        let target = folder.join(entry.enclosed_name().filter(|_| !entry.is_symlink()).ok_or_else(unusable)?);
        if entry.is_dir() {
            fs::create_dir_all(&target)?;
            continue;
        }
        create_parent(&target)?;
        let written = io::copy(&mut (&mut entry).take(left + 1), &mut File::create_new(&target)?)?;
        left = left.checked_sub(written).ok_or_else(unusable)?;
    }
    Ok(())
}

/// The package root, or a folder up to `depth` levels down (a zip of the folder rather than its contents), that holds
/// the exe.
fn find_app(folder: &Path, exe: &Path, depth: usize) -> Option<PathBuf> {
    if folder.join(exe).is_file() {
        return Some(folder.to_path_buf());
    }
    if depth == 0 {
        return None;
    }
    let mut children: Vec<PathBuf> = fs::read_dir(folder)
        .ok()?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .collect();
    children.sort();
    children.iter().find_map(|c| find_app(c, exe, depth - 1))
}

/// What a swap changed, as paths relative to the app folder, so it can be undone.
#[derive(Default)]
struct Swap {
    /// Moved from the app folder into the backup.
    moved: Vec<PathBuf>,
    /// Added by the new version.
    added: Vec<PathBuf>,
}

impl Prepared {
    fn install_and_start(mut self, progress: &Progress) -> Result<()> {
        let dir = self.install.root.clone();
        self.work.log(&format!("Updating {} to {}.", dir.display(), self.version));
        let mut swap = Swap::default();
        if let Err(e) = swap_in(&dir, &self.new_root, &self.work.backup(), &mut swap) {
            return Err(self.roll_back(&swap, &format!("没能替换程序文件：{e}")));
        }
        self.work.log("Installed.");
        if !progress.quitting.load(Ordering::SeqCst) {
            let started = std::process::Command::new(dir.join(&self.install.exe))
                .args([UPDATED_ARG, &std::process::id().to_string()])
                .current_dir(&dir)
                .spawn();
            if let Err(e) = started {
                return Err(self.roll_back(&swap, &format!("新版本没能启动：{e}")));
            }
        }
        // The backup holds the exe that is still running; the next start deletes it.
        self.work.keep = true;
        Ok(())
    }

    fn roll_back(&mut self, swap: &Swap, what: &str) -> anyhow::Error {
        self.work.log(&format!("FAILED, restoring the previous version: {what}"));
        let backup = self.work.backup();
        if undo(&self.install.root, &backup, swap) {
            anyhow!("{what}。旧版本已保留，可以点「下载」手动安装。")
        } else {
            self.work.keep = true;
            anyhow!("{what}。旧版本没能完全恢复，原来的文件在 {}。请点「下载」手动安装。", backup.display())
        }
    }
}

fn swap_in(dir: &Path, new_root: &Path, backup: &Path, swap: &mut Swap) -> io::Result<()> {
    for relative in files_under(new_root)? {
        let source = new_root.join(&relative);
        let target = dir.join(&relative);
        if target.exists() {
            let saved = backup.join(&relative);
            create_parent(&saved)?;
            // Renaming works even for the running exe; copying over it would not.
            retry(|| fs::rename(&target, &saved))?;
            swap.moved.push(relative);
        } else {
            create_parent(&target)?;
            swap.added.push(relative);
        }
        retry(|| fs::copy(&source, &target).map(|_| ()))?;
    }
    Ok(())
}

/// False when a file could not be put back.
fn undo(dir: &Path, backup: &Path, swap: &Swap) -> bool {
    for relative in &swap.added {
        let _ = fs::remove_file(dir.join(relative));
    }
    let mut complete = true;
    for relative in swap.moved.iter().rev() {
        let target = dir.join(relative);
        // Replaces the new file when there is one.
        if let Err(e) = retry(|| fs::rename(backup.join(relative), &target)) {
            log::error!("restoring {} failed: {e}", target.display());
            complete = false;
        }
    }
    complete
}

/// Every file below `root`, as paths relative to it.
fn files_under(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut folders = vec![PathBuf::new()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(root.join(&folder))? {
            let entry = entry?;
            let path = folder.join(entry.file_name());
            if entry.file_type()?.is_dir() { folders.push(path) } else { files.push(path) }
        }
    }
    files.sort();
    Ok(files)
}

fn create_parent(path: &Path) -> io::Result<()> {
    path.parent().map_or(Ok(()), fs::create_dir_all)
}

/// Antivirus and the indexer briefly hold files that were just written or closed.
fn retry(mut action: impl FnMut() -> io::Result<()>) -> io::Result<()> {
    for _ in 0..9 {
        match action() {
            Err(e) if e.kind() != io::ErrorKind::NotFound => std::thread::sleep(Duration::from_millis(300)),
            done => return done,
        }
    }
    action()
}

// ---- after an update --------------------------------------------------------------

static JUST_UPDATED: AtomicBool = AtomicBool::new(false);

/// Called first thing in `main`: when started by the previous version (`--updated <pid>`), waits for it to exit so
/// the single-instance lock is free.
pub fn handle_updated_arg() {
    let mut args = std::env::args_os().skip_while(|arg| arg != UPDATED_ARG).skip(1);
    let Some(pid) = args.next().and_then(|pid| pid.to_str()?.parse().ok()) else { return };
    crate::platform::wait_for_process_exit(pid, Duration::from_secs(30));
    JUST_UPDATED.store(true, Ordering::Relaxed);
}

/// Whether this run was started by an update.
pub fn just_updated() -> bool {
    JUST_UPDATED.load(Ordering::Relaxed)
}

/// Deletes what an update left (backup of the old exe, log). Retried a little while: the old process may still be on
/// its way out.
pub fn clean_up() {
    if let Some(install) = Install::current() {
        clean_up_in(&install.work());
    }
}

fn clean_up_in(work: &Path) {
    for _ in 0..10 {
        {
            // Taken: an update is running, and it empties the folder itself.
            let Ok(_lock) = WORK.try_lock() else { return };
            match fs::remove_dir_all(work) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => {}
                _ => return,
            }
        }
        std::thread::sleep(Duration::from_secs(2));
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::net::{TcpListener, TcpStream};
    use std::sync::Arc;
    use std::sync::atomic::AtomicUsize;

    const HUB: &str = "https://hub.example/hub-api/api/app/desktop-apps/algofun/latest";
    const SHA: &str = "ABCDEF0123456789abcdef0123456789abcdef0123456789abcdef0123456789";

    #[test]
    fn versions_compare_numerically() {
        let v = |s| Version::parse(s).unwrap();
        assert_eq!(v("1.2"), v("1.2.0"));
        assert_eq!(v("v1.2.3-beta+abc"), v("1.2.3"));
        assert!(v("0.10.0") > v("0.9.9"));
        assert!(v("1.0.0.1") > v("1.0.0"));
        assert_eq!(v("2.1").to_string(), "2.1.0");
        for bad in ["1", "1.x.3", "", "1.2.3.4.5", "99999999999999999999999.0"] {
            assert!(Version::parse(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn hub_manifest_picks_platform_and_checksum() {
        let json = format!(
            r#"{{"Version":"0.2.0","downloads":{{"osx-arm64":"https://x/a.zip","{PLATFORM}":"/files/b.zip"}},
               "checksums":{{"{PLATFORM}":"{SHA}"}},"releaseNotes":"  fixed  ","publishedAt":"2026-12-01T08:00:00Z"}}"#
        );
        let r = parse_manifest(&json, HUB).unwrap();
        assert_eq!(r.version, Version::parse("0.2.0").unwrap());
        assert_eq!(r.download.as_deref(), Some("https://hub.example/files/b.zip"));
        assert_eq!(r.sha256.as_deref(), Some(SHA.to_ascii_lowercase().as_str()));
        assert_eq!(r.notes.as_deref(), Some("fixed"));
        assert!(r.published_at.is_some());
    }

    #[test]
    fn single_package_takes_top_level_checksum() {
        let json = format!(r#"{{"version":"1.0.0","downloads":{{"{PLATFORM}":{{"url":"pkg.zip"}}}},"sha256":"{SHA}"}}"#);
        let r = parse_manifest(&json, HUB).unwrap();
        assert_eq!(r.download.as_deref(), Some("https://hub.example/hub-api/api/app/desktop-apps/algofun/pkg.zip"));
        assert_eq!(r.sha256.as_deref(), Some(SHA.to_ascii_lowercase().as_str()));
    }

    #[test]
    fn no_matching_package_falls_back_to_page() {
        let json = r#"{"version":"1.0.0","downloads":{"osx-x64":"https://x/a.zip"},"pageUrl":"https://x/page"}"#;
        let r = parse_manifest(json, HUB).unwrap();
        assert_eq!(r.download, None);
        assert_eq!(r.browser_url(), Some("https://x/page"));
    }

    #[test]
    fn rejects_unusable_manifests() {
        for json in [
            "not json",
            "[]",
            r#"{"version":"1.0.0"}"#,
            r#"{"downloadUrl":"https://x/a.zip"}"#,
            r#"{"version":7,"downloadUrl":"https://x/a.zip"}"#,
            // Could launch any program when opened in the browser.
            r#"{"version":"1.0.0","downloadUrl":"file:///c:/x.zip"}"#,
        ] {
            assert!(parse_manifest(json, HUB).is_none(), "{json}");
        }
    }

    #[test]
    fn relative_links_resolve() {
        assert_eq!(resolve_link("a.zip", "https://h/x/y.json").as_deref(), Some("https://h/x/a.zip"));
        assert_eq!(resolve_link("a.zip", "https://h").as_deref(), Some("https://h/a.zip"));
        assert_eq!(resolve_link("/a.zip", "https://h/x/y.json?q=1").as_deref(), Some("https://h/a.zip"));
        assert_eq!(resolve_link("//cdn/a.zip", "https://h/x").as_deref(), Some("https://cdn/a.zip"));
        assert_eq!(resolve_link("javascript:alert(1)", "https://h/x"), None);
    }

    #[test]
    fn only_verifiable_zips_are_installed_in_place() {
        let temp = TempDir::new();
        let install = Install::of(&temp.0.join(EXE)).unwrap();
        let why = |json: &str| why_not_installable_in(&install, &parse_manifest(json, HUB).unwrap());
        assert!(why(r#"{"version":"9.0.0","downloadUrl":"https://x/setup.msi"}"#).unwrap().contains(".msi"));
        assert!(why(r#"{"version":"9.0.0","downloadUrl":"https://x/a.zip"}"#).unwrap().contains("SHA-256"));
        assert_eq!(why(&format!(r#"{{"version":"9.0.0","downloadUrl":"https://x/a.zip","sha256":"{SHA}"}}"#)), None);
        assert_eq!(fs::read_dir(&temp.0).unwrap().count(), 0);
    }

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!("algofun-update-{}-{n}", std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            // A program that a test started in it may still be ending.
            let _ = retry(|| fs::remove_dir_all(&self.0));
        }
    }

    #[test]
    fn swap_replaces_shipped_files_and_keeps_others() {
        let temp = TempDir::new();
        let (app, new, backup) = (temp.0.join("app"), temp.0.join("new"), temp.0.join("app/work/backup"));
        fs::create_dir_all(&app).unwrap();
        fs::create_dir_all(new.join("sub")).unwrap();
        fs::write(app.join(EXE), "old").unwrap();
        fs::write(app.join("keep.txt"), "mine").unwrap();
        fs::write(new.join(EXE), "new").unwrap();
        fs::write(new.join("sub/added.txt"), "added").unwrap();

        let mut swap = Swap::default();
        swap_in(&app, &new, &backup, &mut swap).unwrap();
        assert_eq!(fs::read_to_string(app.join(EXE)).unwrap(), "new");
        assert_eq!(fs::read_to_string(app.join("sub/added.txt")).unwrap(), "added");
        assert_eq!(fs::read_to_string(app.join("keep.txt")).unwrap(), "mine");
        assert_eq!(fs::read_to_string(backup.join(EXE)).unwrap(), "old");

        assert!(undo(&app, &backup, &swap));
        assert_eq!(fs::read_to_string(app.join(EXE)).unwrap(), "old");
        assert!(!app.join("sub/added.txt").exists());
        assert_eq!(fs::read_to_string(app.join("keep.txt")).unwrap(), "mine");
    }

    #[test]
    fn finds_exe_in_nested_package_folder() {
        let temp = TempDir::new();
        let nested = temp.0.join("algofun-1.0.0");
        fs::create_dir_all(&nested).unwrap();
        fs::write(nested.join(EXE), "x").unwrap();
        assert_eq!(find_app(&temp.0, Path::new(EXE), 2), Some(nested));
        assert_eq!(find_app(&temp.0, Path::new("other.exe"), 2), None);
    }

    // ---- against a local server ---------------------------------------------------

    pub(crate) const EXE: &str = "algofun.exe";

    /// Answers every request on 127.0.0.1 with what `answer` makes of the path, until dropped.
    pub(crate) struct Server {
        pub(crate) url: String,
        pub(crate) requests: Arc<AtomicUsize>,
        stop: Arc<AtomicBool>,
        thread: Option<std::thread::JoinHandle<()>>,
    }

    pub(crate) struct Answer {
        pub(crate) status: u16,
        pub(crate) body: Vec<u8>,
        /// Claims this Content-Length instead of the real one.
        pub(crate) length: Option<u64>,
        /// Sends the body in this many parts, 20 ms apart.
        pub(crate) parts: usize,
    }

    impl From<Vec<u8>> for Answer {
        fn from(body: Vec<u8>) -> Self {
            Self { status: 200, body, length: None, parts: 1 }
        }
    }

    impl Server {
        pub(crate) fn start(answer: impl Fn(&str, &str) -> Answer + Send + 'static) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}/", listener.local_addr().unwrap());
            let (requests, stop) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicBool::new(false)));
            let thread = std::thread::spawn({
                let (url, requests, stop) = (url.clone(), requests.clone(), stop.clone());
                move || {
                    for stream in listener.incoming() {
                        if stop.load(Ordering::SeqCst) {
                            break;
                        }
                        requests.fetch_add(1, Ordering::SeqCst);
                        // The client hangs up early in some tests.
                        let _ = stream.and_then(|s| serve(s, |path| answer(path, &url)));
                    }
                }
            });
            Self { url, requests, stop, thread: Some(thread) }
        }
    }

    impl Drop for Server {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
            let _ = TcpStream::connect(self.url.trim_start_matches("http://").trim_end_matches('/'));
            let _ = self.thread.take().unwrap().join();
        }
    }

    fn serve(mut stream: TcpStream, answer: impl Fn(&str) -> Answer) -> io::Result<()> {
        let mut request = Vec::new();
        let mut buffer = [0u8; 1024];
        while !request.windows(4).any(|w| w == b"\r\n\r\n") {
            let n = stream.read(&mut buffer)?;
            if n == 0 {
                return Ok(());
            }
            request.extend_from_slice(&buffer[..n]);
        }
        let request = String::from_utf8_lossy(&request);
        let answer = answer(request.split_whitespace().nth(1).unwrap_or("/"));
        let length = answer.length.unwrap_or(answer.body.len() as u64);
        write!(stream, "HTTP/1.1 {} -\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n", answer.status)?;
        for part in answer.body.chunks(answer.body.len().div_ceil(answer.parts).max(1)) {
            stream.write_all(part)?;
            if answer.parts > 1 {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        Ok(())
    }

    /// A file swap that takes a while on another thread; the flag tells when it is done.
    pub(crate) fn begin_swap(progress: &Arc<Progress>) -> Arc<AtomicBool> {
        let done = Arc::new(AtomicBool::new(false));
        let (begun, wait) = std::sync::mpsc::channel();
        std::thread::spawn({
            let (progress, done) = (progress.clone(), done.clone());
            move || {
                let _swap = progress.swap.lock().unwrap();
                assert!(progress.start_installing());
                begun.send(()).unwrap();
                std::thread::sleep(Duration::from_millis(300));
                done.store(true, Ordering::SeqCst);
            }
        });
        wait.recv().unwrap();
        done
    }

    fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
        for (name, bytes) in files {
            zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    fn sha256(bytes: &[u8]) -> String {
        Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
    }

    pub(crate) fn manifest(version: &str, package: &[u8]) -> String {
        format!(
            r#"{{"version":"{version}","downloads":{{"{PLATFORM}":"pkg/algofun.zip"}},"checksums":{{"{PLATFORM}":"{}"}},"releaseNotes":"fixed"}}"#,
            sha256(package)
        )
    }

    /// An installed "old" version in a folder of its own, and a server that offers `package`.
    struct Bed {
        temp: TempDir,
        install: Install,
        server: Server,
    }

    impl Bed {
        fn new(package: Vec<u8>, answer: impl Fn(Vec<u8>) -> Answer + Send + 'static) -> Self {
            let temp = TempDir::new();
            fs::write(temp.0.join(EXE), "old").unwrap();
            fs::write(temp.0.join("keep.txt"), "mine").unwrap();
            let server = Server::start(move |path, _| match path {
                "/latest" => manifest("99.0.0", &package).into_bytes().into(),
                "/pkg/algofun.zip" => answer(package.clone()),
                _ => Answer { status: 404, ..Vec::new().into() },
            });
            Self { install: Install::of(&temp.0.join(EXE)).unwrap(), temp, server }
        }

        fn release(&self) -> Release {
            check(&format!("{}latest", self.server.url)).unwrap().expect("newer")
        }

        fn files(&self) -> Vec<(String, String)> {
            let read = |p: &PathBuf| String::from_utf8_lossy(&fs::read(self.temp.0.join(p)).unwrap()).into_owned();
            files_under(&self.temp.0).unwrap().iter().map(|p| (p.display().to_string(), read(p))).collect()
        }

        fn assert_untouched(&self) {
            assert_eq!(self.files(), [(EXE.into(), "old".into()), ("keep.txt".into(), "mine".into())]);
            assert!(!self.install.work().exists());
        }
    }

    fn message(result: Result<()>) -> String {
        result.unwrap_err().to_string()
    }

    #[test]
    fn check_reads_the_manifest_of_a_server() {
        let server = Server::start(|path, _| match path {
            "/new" => manifest("99.0.0", b"").into_bytes().into(),
            "/same" => manifest(env!("CARGO_PKG_VERSION"), b"").into_bytes().into(),
            "/other-platform" => br#"{"version":"99.0.0","downloads":{"osx-x64":"a.zip"}}"#.to_vec().into(),
            "/huge" => vec![b' '; MAX_MANIFEST as usize + 1].into(),
            "/broken" => Answer { status: 500, ..Vec::new().into() },
            _ => Answer { status: 404, ..Vec::new().into() },
        });
        let check = |path: &str| check(&format!("{}{path}", server.url));
        let release = check("new").unwrap().unwrap();
        assert_eq!(release.download, Some(format!("{}pkg/algofun.zip", server.url)));
        assert_eq!(check("same").unwrap(), None);
        assert!(check("other-platform").unwrap_err().to_string().contains(PLATFORM));
        assert!(check("huge").unwrap_err().to_string().contains("连不上"));
        assert!(check("broken").unwrap_err().to_string().contains("500"));
        assert!(check("none").unwrap_err().to_string().contains("还没有发布"));
    }

    #[test]
    fn a_damaged_or_broken_off_package_changes_nothing() {
        let package = zip_of(&[(EXE, b"new")]);
        let damaged = Bed::new(package.clone(), |mut p| {
            p[40] ^= 1;
            p.into()
        });
        assert!(message(run_in(&damaged.install, &damaged.release(), &Progress::default())).contains("校验和"));
        damaged.assert_untouched();

        let short = Bed::new(package.clone(), |p| Answer { length: Some(p.len() as u64 + 9), ..p.into() });
        assert!(message(run_in(&short.install, &short.release(), &Progress::default())).contains("下载中断"));
        short.assert_untouched();

        let huge = Bed::new(package, |p| Answer { length: Some(MAX_PACKAGE + 1), ..p.into() });
        assert!(message(run_in(&huge.install, &huge.release(), &Progress::default())).contains("太大"));
        huge.assert_untouched();
    }

    #[test]
    fn a_package_without_the_app_or_with_escaping_paths_changes_nothing() {
        let progress = Progress::default;
        let empty = Bed::new(zip_of(&[("readme.txt", b"hi")]), Answer::from);
        assert!(message(run_in(&empty.install, &empty.release(), &progress())).contains(EXE));
        empty.assert_untouched();

        let escaping = Bed::new(zip_of(&[("../evil.exe", b"evil"), (EXE, b"new")]), Answer::from);
        assert!(message(run_in(&escaping.install, &escaping.release(), &progress())).contains("内容不对"));
        escaping.assert_untouched();

        let no_zip = Bed::new(b"MZ, not a zip".to_vec(), Answer::from);
        assert!(message(run_in(&no_zip.install, &no_zip.release(), &progress())).contains("zip"));
        no_zip.assert_untouched();
    }

    #[test]
    fn a_cancelled_download_leaves_nothing_behind() {
        let package = zip_of(&[(EXE, &vec![7u8; 4 << 20])]);
        let bed = Bed::new(package, |p| Answer { parts: 200, ..p.into() });
        let (release, progress) = (bed.release(), Progress::default());
        std::thread::scope(|s| {
            let running = s.spawn(|| run_in(&bed.install, &release, &progress));
            while progress.get().0 == 0 && !running.is_finished() {
                std::thread::sleep(Duration::from_millis(5));
            }
            assert!(progress.cancel());
            assert!(running.join().unwrap().unwrap_err().is::<Cancelled>());
        });
        let (received, total) = progress.get();
        assert!(received < total.unwrap(), "{received} of {total:?}");
        bed.assert_untouched();
    }

    #[test]
    fn a_new_version_that_does_not_start_is_taken_back() {
        let bed = Bed::new(zip_of(&[(EXE, b"not an exe"), ("LICENSE.txt", b"new")]), Answer::from);
        assert!(message(run_in(&bed.install, &bed.release(), &Progress::default())).contains("旧版本已保留"));
        bed.assert_untouched();
    }

    #[test]
    fn an_update_replaces_the_app_and_starts_it() {
        // Any small program will do: it gets the arguments `--updated <pid>` and ends by itself.
        let program = fs::read(Path::new(&std::env::var_os("SystemRoot").unwrap()).join(r"System32\where.exe")).unwrap();
        let bed = Bed::new(zip_of(&[(&format!("algofun/{EXE}"), &program)]), Answer::from);
        run_in(&bed.install, &bed.release(), &Progress::default()).unwrap();
        assert_eq!(fs::read(bed.temp.0.join(EXE)).unwrap(), program);
        assert_eq!(fs::read_to_string(bed.temp.0.join("keep.txt")).unwrap(), "mine");
        let work = bed.install.work();
        assert_eq!(fs::read_to_string(work.join("backup").join(EXE)).unwrap(), "old");

        // Another test's update may hold the lock, and then the clean-up leaves it to that one.
        for _ in 0..100 {
            clean_up_in(&work);
            if !work.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(!work.exists());
    }

    #[test]
    fn quitting_during_the_swap_finishes_it_without_a_restart() {
        // Would fail to start and be taken back.
        let bed = Bed::new(zip_of(&[(EXE, b"new")]), Answer::from);
        let progress = Progress::default();
        let prepared = prepare(&bed.install, &bed.release(), &progress).unwrap();
        assert!(progress.start_installing());
        assert!(!progress.cancel());
        progress.quit();
        prepared.install_and_start(&progress).unwrap();
        assert_eq!(fs::read_to_string(bed.temp.0.join(EXE)).unwrap(), "new");
    }
}
