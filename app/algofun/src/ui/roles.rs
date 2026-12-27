//! The colors of highlights. They do not follow the theme color: what they mean must stay the same.

use crate::theme::Palette;
use algo_steps::{Legend, Role};
use gpui_kit::prelude::*;
use gpui_kit::{Role as A11yRole, *};

/// At least 3:1 against the ground of the pictures, but for `Faint`, and for `Black` in the dark, which has an outline.
pub fn color(role: Role, dark: bool) -> Hsla {
    let (light, night) = match role {
        Role::Plain => (0x8792A6, 0x7C879C),
        Role::Range => (0x4F8FE6, 0x4C86D6),
        Role::Active => (0xE8590C, 0xFF8A3D),
        Role::Other => (0x0A7F8B, 0x2CC3CF),
        Role::Pivot => (0x8B3FD9, 0xB98AF5),
        Role::Low => (0x2F56D0, 0x7C9BFF),
        Role::High => (0xC2407F, 0xF27DB4),
        Role::Best => (0xB27700, 0xF2C230),
        Role::Done => (0x2B9A4B, 0x4CC46A),
        Role::Path => (0x13804A, 0x7BE3A4),
        Role::Fail => (0xD32F2F, 0xFF6B63),
        Role::Faint => (0xC9CFD9, 0x454C59),
        Role::Red => (0xD6293A, 0xF0525F),
        Role::Black => (0x2B2F38, 0x0E1013),
    };
    rgb(if dark { night } else { light }).into()
}

/// For text on a ground of that color.
pub fn on(role: Role, dark: bool) -> Hsla {
    let light_text = if dark {
        matches!(role, Role::Faint | Role::Black)
    } else {
        matches!(role, Role::Other | Role::Pivot | Role::Low | Role::High | Role::Path | Role::Fail | Role::Red | Role::Black)
    };
    rgb(if light_text { 0xFFFFFF } else { 0x14161A }).into()
}

/// What the colors of a picture mean.
pub fn legend(legend: Legend, p: &Palette) -> Div {
    div().flex().flex_wrap().gap_x_4().gap_y_1().text_xs().text_color(p.muted).children(legend.iter().map(|(role, text)| {
        let outline = if *role == Role::Black && p.dark { p.muted } else { transparent_black() };
        div()
            .id(*text)
            .role(A11yRole::Label)
            .aria_label(*text)
            .flex()
            .items_center()
            .gap_1p5()
            .child(div().size(px(11.)).flex_none().rounded_sm().border_1().border_color(outline).bg(color(*role, p.dark)))
            .child(*text)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` has a macro of the same name.
    use std::prelude::v1::test;

    fn luminance(c: Hsla) -> f32 {
        let c = Rgba::from(c);
        let [r, g, b] = [c.r, c.g, c.b].map(|v| if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    fn contrast(a: Hsla, b: Hsla) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn highlights_and_their_text_can_be_seen() {
        use Role::*;
        for dark in [false, true] {
            let ground = Palette::build(dark, next_theme::DEFAULT_ACCENT).surface;
            for role in [Plain, Range, Active, Other, Pivot, Low, High, Best, Done, Path, Fail, Faint, Red, Black] {
                let c = color(role, dark);
                if role != Faint && !(dark && role == Black) {
                    assert!(contrast(c, ground) >= 3., "{role:?} {dark}: {}", contrast(c, ground));
                }
                assert!(contrast(c, on(role, dark)) >= 4.5, "text on {role:?} {dark}: {}", contrast(c, on(role, dark)));
            }
        }
    }
}
