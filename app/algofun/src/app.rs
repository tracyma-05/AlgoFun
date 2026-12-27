//! What the whole app shares: the settings and how they are saved.

use crate::store::{self, Settings};
use crate::theme;
use gpui_kit::*;
use std::time::Duration;

/// Settings are written this long after the last change.
const SETTINGS_DEBOUNCE: Duration = Duration::from_millis(500);

pub struct AlgoFun {
    pub settings: Settings,
    settings_save: Option<Task<()>>,
}

impl AlgoFun {
    pub fn new(settings: Settings) -> Self {
        Self { settings, settings_save: None }
    }

    pub fn update_settings(&mut self, edit: impl FnOnce(&mut Settings), cx: &mut Context<Self>) {
        let before = self.settings.clone();
        edit(&mut self.settings);
        if self.settings == before {
            return;
        }
        self.settings_save = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTINGS_DEBOUNCE).await;
            let Ok(snapshot) = this.update(cx, |app, _| {
                app.settings_save = None;
                app.settings.clone()
            }) else {
                return;
            };
            // Detached: a later edit replaces this task and must not cut the write short.
            cx.background_spawn(async move {
                if let Err(e) = store::save_settings(&snapshot) {
                    log::error!("saving settings failed: {e}");
                }
            })
            .detach();
        }));
        cx.notify();
    }

    /// For a change of theme, theme color or holiday theme: shows it at once.
    pub fn update_look(&mut self, edit: impl FnOnce(&mut Settings), cx: &mut Context<Self>) {
        self.update_settings(edit, cx);
        theme::apply(&self.settings, cx);
    }

    /// Before the app exits: writes what is still waiting.
    pub fn shut_down(&mut self, _: &mut Context<Self>) {
        if self.settings_save.take().is_some()
            && let Err(e) = store::save_settings(&self.settings)
        {
            log::error!("saving settings failed: {e}");
        }
    }
}
