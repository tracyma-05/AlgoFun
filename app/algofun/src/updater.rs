//! When the app looks for updates, what the user decided about them, and the update being installed. The work itself
//! is in `update.rs`, the views are in `ui/update.rs`.

use crate::app::AlgoFun;
use crate::update::{self, Cancelled, Progress, Release, Version};
use gpui_kit::*;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

const FIRST_CHECK: Duration = Duration::from_secs(20);
const CHECK_INTERVAL: Duration = Duration::from_secs(12 * 3600);
/// "稍后" on the dialog: no automatic prompt for this long.
const SNOOZE_HOURS: i64 = 24;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(200);

pub struct Offer {
    pub release: Release,
    /// It can be installed by the app itself; otherwise the browser downloads it.
    pub in_place: bool,
}

#[derive(Clone)]
pub enum Dialog {
    Available(Rc<Offer>),
    UpToDate,
    Failed(SharedString),
}

struct Check {
    /// The user asked for it and waits for an answer.
    manual: bool,
    _task: Task<()>,
}

struct Installing {
    progress: Arc<Progress>,
    _tasks: [Task<()>; 2],
}

pub struct Updater {
    app: Entity<AlgoFun>,
    manifest_url: String,
    focus: FocusHandle,
    dialog: Option<Dialog>,
    /// Known newer release, also when its dialog was closed. A failed check leaves it as it was.
    available: Option<Rc<Offer>>,
    check: Option<Check>,
    installing: Option<Installing>,
    /// Why installing failed; the dialog then offers a browser download.
    install_error: Option<SharedString>,
    _auto_check: Option<Task<()>>,
    _quit: Subscription,
}

impl Updater {
    pub fn new(app: Entity<AlgoFun>, cx: &mut Context<Self>) -> Self {
        cx.background_spawn(async { update::clean_up() }).detach();
        Self::with_source(app, update::manifest_url(), update::background_checks_enabled(), cx)
    }

    fn with_source(app: Entity<AlgoFun>, manifest_url: String, auto_check: bool, cx: &mut Context<Self>) -> Self {
        Self {
            app,
            manifest_url,
            focus: cx.focus_handle(),
            dialog: None,
            available: None,
            check: None,
            installing: None,
            install_error: None,
            _auto_check: auto_check.then(|| Self::check_regularly(cx)),
            _quit: cx.on_app_quit(|this, _| {
                if let Some(installing) = &this.installing {
                    installing.progress.quit();
                }
                async {}
            }),
        }
    }

    fn check_regularly(cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            let mut wait = FIRST_CHECK;
            loop {
                cx.background_executor().timer(wait).await;
                let checked = this.update(cx, |this, cx| {
                    if this.auto_check(cx) {
                        this.check(false, cx);
                    }
                });
                if checked.is_err() {
                    break;
                }
                wait = CHECK_INTERVAL;
            }
        })
    }

    pub fn dialog(&self) -> Option<&Dialog> {
        self.dialog.as_ref()
    }

    /// Where the keyboard focus belongs while the dialog is open.
    pub fn dialog_focus(&self) -> Option<&FocusHandle> {
        self.dialog.is_some().then_some(&self.focus)
    }

    pub fn progress(&self) -> Option<&Progress> {
        self.installing.as_ref().map(|i| &*i.progress)
    }

    pub fn install_error(&self) -> Option<&SharedString> {
        self.install_error.as_ref()
    }

    pub fn is_checking(&self) -> bool {
        self.check.is_some()
    }

    /// One line for the settings, when there is something to say.
    pub fn status(&self) -> Option<String> {
        match &self.available {
            Some(offer) => Some(format!("发现新版本 {}", offer.release.version)),
            None => update::just_updated().then(|| format!("已更新到 {}", Version::current())),
        }
    }

    pub fn auto_check(&self, cx: &App) -> bool {
        self.app.read(cx).settings.update.auto_check
    }

    pub fn set_auto_check(&mut self, on: bool, cx: &mut Context<Self>) {
        self.app.update(cx, |app, cx| app.update_settings(|s| s.update.auto_check = on, cx));
        cx.notify();
    }

    /// Asks Next.Hub for the latest release. A `manual` check (the 检查更新 button) always shows the outcome; a quiet
    /// one only a newer version that the user has not skipped or postponed.
    pub fn check(&mut self, manual: bool, cx: &mut Context<Self>) {
        // A quiet check must not replace what the user is reading.
        if self.installing.is_some() || (!manual && self.dialog.is_some()) {
            return;
        }
        if let Some(check) = &mut self.check {
            check.manual |= manual;
            return;
        }
        let url = self.manifest_url.clone();
        let task = cx.spawn(async move |this, cx| {
            let found = cx.background_spawn(async move {
                let release = update::check(&url)?;
                anyhow::Ok(release.map(|release| {
                    let obstacle = update::why_not_installable(&release);
                    if let Some(reason) = &obstacle {
                        log::info!("update {} has to be downloaded in the browser: {reason}", release.version);
                    }
                    Offer { release, in_place: obstacle.is_none() }
                }))
            });
            let found = found.await;
            let _ = this.update(cx, |this, cx| this.finish_check(found, cx));
        });
        self.check = Some(Check { manual, _task: task });
        cx.notify();
    }

    fn finish_check(&mut self, found: anyhow::Result<Option<Offer>>, cx: &mut Context<Self>) {
        let manual = self.check.take().is_some_and(|check| check.manual);
        match found {
            Ok(Some(offer)) => {
                let offer = Rc::new(offer);
                self.available = Some(offer.clone());
                let version = offer.release.version.to_string();
                let suppressed = || self.app.read(cx).settings.update.suppresses(&version, chrono::Utc::now());
                if manual || (self.dialog.is_none() && !suppressed()) {
                    self.install_error = None;
                    self.dialog = Some(Dialog::Available(offer));
                }
            }
            Ok(None) => {
                self.available = None;
                if manual {
                    self.dialog = Some(Dialog::UpToDate);
                }
            }
            Err(e) => {
                log::warn!("update check failed: {e:#}");
                if manual {
                    self.dialog = Some(Dialog::Failed(e.to_string().into()));
                }
            }
        }
        cx.notify();
    }

    /// Whether the main button installs ("更新并重启") rather than opening the download in the browser ("下载").
    pub fn installs_in_place(&self, offer: &Offer) -> bool {
        offer.in_place && self.install_error.is_none()
    }

    /// The main button of the dialog.
    pub fn install(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Available(offer)) = self.dialog.clone() else { return };
        if self.installing.is_some() {
            return;
        }
        if !self.installs_in_place(&offer) {
            if let Some(url) = offer.release.browser_url() {
                cx.open_url(url);
            }
            self.dialog = None;
            cx.notify();
            return;
        }
        let release = offer.release.clone();
        let progress = Arc::new(Progress::default());
        let task = cx.spawn({
            let progress = progress.clone();
            async move |this, cx| {
                let result = cx.background_spawn(async move { update::run(&release, &progress) }).await;
                let _ = this.update(cx, |this, cx| this.finish_install(result, cx));
            }
        });
        self.installing = Some(Installing { _tasks: [task, Self::show_progress(progress.clone(), cx)], progress });
        cx.notify();
    }

    fn show_progress(progress: Arc<Progress>, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            let mut shown = None;
            loop {
                cx.background_executor().timer(PROGRESS_INTERVAL).await;
                let now = Some((progress.get(), progress.is_installing()));
                if now != shown {
                    shown = now;
                    if this.update(cx, |_, cx| cx.notify()).is_err() {
                        break;
                    }
                }
            }
        })
    }

    fn finish_install(&mut self, result: anyhow::Result<()>, cx: &mut Context<Self>) {
        self.installing = None;
        match result {
            Ok(()) => {
                log::info!("update installed; restarting");
                self.app.update(cx, AlgoFun::shut_down);
                cx.quit();
            }
            Err(e) if e.is::<Cancelled>() => {}
            Err(e) => {
                log::warn!("the update was not installed: {e}");
                self.install_error = Some(e.to_string().into());
            }
        }
        cx.notify();
    }

    /// "稍后" and "好", or "取消" while downloading. Closing an offer postpones the automatic prompts for a day.
    pub fn dismiss(&mut self, cx: &mut Context<Self>) {
        if let Some(installing) = &self.installing {
            if !installing.progress.cancel() {
                return;
            }
            self.installing = None;
        } else if matches!(self.dialog, Some(Dialog::Available(_))) {
            let until = chrono::Utc::now() + chrono::TimeDelta::hours(SNOOZE_HOURS);
            self.app.update(cx, |app, cx| app.update_settings(|s| s.update.snoozed_until = Some(until), cx));
        }
        self.dialog = None;
        cx.notify();
    }

    /// "忽略此版本": no automatic prompt for it; the next release prompts again.
    pub fn skip(&mut self, cx: &mut Context<Self>) {
        if self.installing.is_some() {
            return;
        }
        if let Some(Dialog::Available(offer)) = self.dialog.take() {
            let version = offer.release.version.to_string();
            self.app.update(cx, |app, cx| app.update_settings(|s| s.update.skipped_version = Some(version), cx));
        }
        cx.notify();
    }
}

impl Drop for Updater {
    fn drop(&mut self) {
        // Closing the window drops this before the app gets to its quit handlers. The update runs on a thread of its
        // own, which does not notice that its task is gone.
        if let Some(installing) = &self.installing {
            installing.progress.quit();
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::store::Settings;
    use crate::update::tests::{Answer, Server, begin_swap, manifest};
    // `gpui_kit::*` has a macro of the same name.
    use std::prelude::v1::test;
    use std::sync::atomic::Ordering;

    /// An updater that asks a local server, which offers `version`.
    pub(crate) fn updater(version: &'static str, cx: &mut TestAppContext) -> (Server, Entity<AlgoFun>, Entity<Updater>) {
        cx.executor().allow_parking();
        let server = Server::start(move |_, _| Answer::from(manifest(version, b"").into_bytes()));
        let url = server.url.clone();
        let app = cx.new(|_| AlgoFun::new(Settings::default()));
        let updater = cx.new(|cx| Updater::with_source(app.clone(), url, true, cx));
        (server, app, updater)
    }

    fn pass(time: Duration, cx: &mut TestAppContext) {
        cx.executor().advance_clock(time);
        cx.run_until_parked();
    }

    fn requests(server: &Server) -> usize {
        server.requests.load(Ordering::SeqCst)
    }

    fn offers(updater: &Entity<Updater>, cx: &mut TestAppContext) -> bool {
        updater.read_with(cx, |u, _| matches!(u.dialog, Some(Dialog::Available(_))))
    }

    /// Not through `update_settings`: that writes to the user's data folder once the clock moves on.
    fn edit(app: &Entity<AlgoFun>, cx: &mut TestAppContext, edit: impl FnOnce(&mut Settings)) {
        app.update(cx, |app, _| edit(&mut app.settings));
    }

    #[gpui_kit::test]
    fn checks_after_the_start_and_twice_a_day(cx: &mut TestAppContext) {
        let (server, _, _updater) = updater(env!("CARGO_PKG_VERSION"), cx);
        pass(Duration::from_secs(19), cx);
        assert_eq!(requests(&server), 0);
        pass(Duration::from_secs(1), cx);
        assert_eq!(requests(&server), 1);
        pass(CHECK_INTERVAL, cx);
        assert_eq!(requests(&server), 2);
    }

    #[gpui_kit::test]
    fn a_quiet_check_respects_the_settings(cx: &mut TestAppContext) {
        let (server, app, updater) = updater("99.0.0", cx);
        edit(&app, cx, |s| s.update.auto_check = false);
        pass(FIRST_CHECK, cx);
        assert_eq!(requests(&server), 0);

        edit(&app, cx, |s| {
            s.update.auto_check = true;
            s.update.skipped_version = Some("99.0.0".into());
        });
        pass(CHECK_INTERVAL, cx);
        assert_eq!(requests(&server), 1);
        assert!(!offers(&updater, cx));
        assert!(updater.read_with(cx, |u, _| u.status()).unwrap().contains("99.0.0"));

        edit(&app, cx, |s| s.update.skipped_version = Some("98.0.0".into()));
        pass(CHECK_INTERVAL, cx);
        assert!(offers(&updater, cx));
    }

    #[gpui_kit::test]
    fn a_manual_check_always_answers(cx: &mut TestAppContext) {
        let (_server, app, current) = updater(env!("CARGO_PKG_VERSION"), cx);
        current.update(cx, |u, cx| u.check(true, cx));
        cx.run_until_parked();
        assert!(current.read_with(cx, |u, _| matches!(u.dialog, Some(Dialog::UpToDate)) && !u.is_checking()));

        edit(&app, cx, |s| s.update.auto_check = false);
        let nowhere = cx.new(|cx| Updater::with_source(app, "http://127.0.0.1:1/".into(), false, cx));
        nowhere.update(cx, |u, cx| u.check(true, cx));
        cx.run_until_parked();
        assert!(nowhere.read_with(cx, |u, _| matches!(u.dialog, Some(Dialog::Failed(_)))));
    }

    #[gpui_kit::test]
    fn a_click_during_a_quiet_check_still_gets_an_answer(cx: &mut TestAppContext) {
        let (server, _, updater) = updater(env!("CARGO_PKG_VERSION"), cx);
        updater.update(cx, |u, cx| {
            u.check(false, cx);
            u.check(true, cx);
        });
        cx.run_until_parked();
        assert_eq!(requests(&server), 1);
        assert!(updater.read_with(cx, |u, _| matches!(u.dialog, Some(Dialog::UpToDate))));
    }

    #[gpui_kit::test]
    fn a_quiet_check_leaves_an_open_dialog_alone(cx: &mut TestAppContext) {
        let (server, _, updater) = updater("99.0.0", cx);
        pass(FIRST_CHECK, cx);
        updater.update(cx, |u, cx| u.finish_install(Err(anyhow::anyhow!("damaged")), cx));
        pass(CHECK_INTERVAL, cx);
        assert_eq!(requests(&server), 1);
        assert!(updater.read_with(cx, |u, _| u.install_error.is_some()) && offers(&updater, cx));
    }

    #[gpui_kit::test]
    fn skipping_and_postponing_are_remembered(cx: &mut TestAppContext) {
        let (_server, app, updater) = updater("99.0.0", cx);
        pass(FIRST_CHECK, cx);
        updater.update(cx, |u, cx| u.dismiss(cx));
        app.update(cx, |app, _| {
            assert!(app.settings.update.suppresses("99.0.0", chrono::Utc::now()));
            assert!(!app.settings.update.suppresses("99.0.0", chrono::Utc::now() + chrono::TimeDelta::hours(25)));
        });
        updater.update(cx, |u, cx| u.check(true, cx));
        cx.run_until_parked();
        updater.update(cx, |u, cx| u.skip(cx));
        app.read_with(cx, |app, _| assert_eq!(app.settings.update.skipped_version.as_deref(), Some("99.0.0")));
        assert!(!offers(&updater, cx));
    }

    #[gpui_kit::test]
    fn an_offer_that_cannot_be_installed_opens_the_browser(cx: &mut TestAppContext) {
        let (server, _, updater) = updater("99.0.0", cx);
        pass(FIRST_CHECK, cx);
        updater.update(cx, |u, cx| u.install(cx));
        assert_eq!(cx.opened_url(), Some(format!("{}pkg/algofun.zip", server.url)));
        assert!(updater.read_with(cx, |u, _| u.dialog.is_none() && u.installing.is_none()));
    }

    #[gpui_kit::test]
    fn nothing_goes_on_after_the_updater_is_gone(cx: &mut TestAppContext) {
        let (server, _, updater) = updater("99.0.0", cx);
        let progress = Arc::new(Progress::default());
        updater.update(cx, |u, _| {
            u.installing = Some(Installing { progress: progress.clone(), _tasks: [Task::ready(()), Task::ready(())] });
        });
        let weak = updater.downgrade();
        drop(updater);
        // Entities without handles are released at the end of the next update.
        cx.update(|_| {});
        assert!(weak.upgrade().is_none());
        assert!(!progress.start_installing());
        pass(FIRST_CHECK, cx);
        pass(CHECK_INTERVAL, cx);
        assert_eq!(requests(&server), 0);
    }

    #[gpui_kit::test]
    fn closing_the_window_waits_for_files_that_are_being_replaced(cx: &mut TestAppContext) {
        let (_server, _, updater) = updater("99.0.0", cx);
        let progress = Arc::new(Progress::default());
        let swapped = begin_swap(&progress);
        updater.update(cx, |u, _| {
            u.installing = Some(Installing { progress, _tasks: [Task::ready(()), Task::ready(())] });
        });
        drop(updater);
        // Entities without handles are released at the end of the next update.
        cx.update(|_| {});
        assert!(swapped.load(Ordering::SeqCst));
    }
}
