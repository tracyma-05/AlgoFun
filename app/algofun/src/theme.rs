//! The look comes from the shared `next-theme` crate (`Next.Theme`, next to
//! this repository); this only hands it the app's settings.

use crate::store::Settings;
use gpui_kit::App;
use next_theme::Look;
pub use next_theme::{ACCENT_PRESETS, Active, DEFAULT_ACCENT, Palette, ThemeMode, SYSTEM_ACCENT, readable, system_accent, widgets};

fn look(settings: &Settings) -> Look<'_> {
    Look { mode: settings.theme, accent: &settings.accent, season: &settings.season }
}

pub fn apply(settings: &Settings, cx: &mut App) {
    next_theme::apply(look(settings), cx);
}

/// For a window that opens or comes forward: the app runs for days, so a
/// holiday may have begun or ended, or the system changed, since the last time.
pub fn apply_if_changed(settings: &Settings, cx: &mut App) {
    next_theme::apply_if_changed(look(settings), cx);
}
