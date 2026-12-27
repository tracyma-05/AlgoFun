//! Embedded icons (Lucide, see assets/icons/LICENSE). Only the ones the app uses.

use gpui_kit::{AssetSource, Result, SharedString};
use std::borrow::Cow;

macro_rules! icons {
    ($($name:literal),* $(,)?) => {
        const ICONS: &[(&str, &[u8])] = &[
            $((concat!("icons/", $name, ".svg"), include_bytes!(concat!("../assets/icons/", $name, ".svg")))),*
        ];
    };
}

icons!(
    "arrow-up-narrow-wide", "binoculars", "bomb", "book-open", "check", "chevron-left", "chevron-right", "circle-arrow-up", "circle-check", "cloud-off", "eraser", "flag", "flip-horizontal-2", "folder-open", "hash", "layout-dashboard", "lightbulb",
    "maximize", "minus", "monitor", "network", "palette", "pause", "play", "plus", "puzzle", "rotate-ccw", "rotate-cw", "search", "shuffle", "skip-back", "skip-forward", "snowflake", "step-back", "step-forward", "table-2",
    "trash", "triangle-alert", "type", "undo", "undo-2", "waypoints", "x",
);

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == "app/icon.png" {
            return Ok(Some(Cow::Borrowed(include_bytes!("../assets/icon/app64.png"))));
        }
        if let Some((_, bytes)) = ICONS.iter().find(|(p, _)| *p == path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        // Icons the component library itself uses.
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut list: Vec<SharedString> =
            ICONS.iter().filter(|(p, _)| p.starts_with(path)).map(|(p, _)| SharedString::from(*p)).collect();
        list.extend(gpui_kit::assets::Assets.list(path)?);
        Ok(list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn check(folder: &Path) {
        for entry in std::fs::read_dir(folder).unwrap().map(|e| e.unwrap().path()) {
            if entry.is_dir() {
                check(&entry);
                continue;
            }
            let text = std::fs::read_to_string(&entry).unwrap();
            for name in text.split("\"icons/").skip(1).filter_map(|rest| rest.split('"').next()).filter(|name| name.ends_with(".svg")) {
                let path = format!("icons/{name}");
                assert!(Assets.load(&path).is_ok_and(|icon| icon.is_some()), "{path} in {}", entry.display());
            }
        }
    }

    /// A missing one is just an empty place in the window.
    #[test]
    fn every_icon_the_app_names_is_there() {
        check(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
    }
}
