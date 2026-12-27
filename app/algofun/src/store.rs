//! What is kept in the data folder: `settings.json`.

use crate::platform;
use chrono::{DateTime, Utc};
use next_theme::{SYSTEM_ACCENT, SeasonSettings, ThemeMode};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub theme: ThemeMode,
    /// `#RRGGBB` or [`SYSTEM_ACCENT`].
    pub accent: String,
    pub season: SeasonSettings,
    pub main_window: Option<SavedWindow>,
    /// The algorithm that was open; `None` for the overview.
    pub algorithm: Option<String>,
    /// How many times faster than normal steps are played.
    pub speed: f32,
    /// The explanation is shown next to an algorithm.
    pub guide: bool,
    pub update: UpdateSettings,
}

/// When the app may offer an update by itself. The 检查更新 button works regardless.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UpdateSettings {
    pub auto_check: bool,
    /// Don't prompt for this version (x.y.z) again; a newer one prompts as usual.
    pub skipped_version: Option<String>,
    /// Don't prompt before this time ("稍后").
    pub snoozed_until: Option<DateTime<Utc>>,
}

impl Default for UpdateSettings {
    fn default() -> Self {
        Self { auto_check: true, skipped_version: None, snoozed_until: None }
    }
}

impl UpdateSettings {
    pub fn suppresses(&self, version: &str, now: DateTime<Utc>) -> bool {
        self.snoozed_until.is_some_and(|until| now < until) || self.skipped_version.as_deref() == Some(version)
    }
}

/// A window's last place.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedWindow {
    /// `[x, y, width, height]` of the normal window, physical screen pixels.
    pub bounds: [i32; 4],
    pub maximized: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { theme: ThemeMode::System, accent: SYSTEM_ACCENT.into(), season: SeasonSettings::default(), main_window: None, algorithm: None, speed: 1., guide: true, update: UpdateSettings::default() }
    }
}

fn settings_path() -> PathBuf {
    platform::data_dir().join("settings.json")
}

pub fn load_settings() -> Settings {
    let path = settings_path();
    let Ok(bytes) = std::fs::read(&path) else { return Settings::default() };
    serde_json::from_slice(&bytes).unwrap_or_else(|e| {
        log::warn!("{} unreadable ({e}); starting fresh", path.display());
        let _ = std::fs::rename(&path, path.with_extension("bad"));
        Settings::default()
    })
}

pub fn save_settings(settings: &Settings) -> std::io::Result<()> {
    platform::write_atomic(&settings_path(), &serde_json::to_vec_pretty(settings)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_from_another_version_still_load() {
        let settings: Settings = serde_json::from_str(r#"{"theme":"dark","somethingNew":1}"#).unwrap();
        assert_eq!((settings.theme, settings.speed, settings.guide), (ThemeMode::Dark, 1., true));
        assert_eq!(settings.accent, SYSTEM_ACCENT);
        assert!(settings.update.auto_check);
    }

    #[test]
    fn settings_survive_a_round_trip() {
        let settings = Settings {
            accent: "#112233".into(),
            main_window: Some(SavedWindow { bounds: [-5, 0, 900, 700], maximized: true }),
            algorithm: Some("sort.quick".into()),
            speed: 0.5,
            update: UpdateSettings { auto_check: false, skipped_version: Some("2.1.0".into()), snoozed_until: Some(DateTime::UNIX_EPOCH) },
            ..Settings::default()
        };
        assert_eq!(serde_json::from_slice::<Settings>(&serde_json::to_vec(&settings).unwrap()).unwrap(), settings);
    }
}
