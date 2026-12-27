//! What the pages have in common: a toolbar, a picture that takes the keyboard, and a line about the current step.

use super::{KeyboardExt, Outline, icon};
use crate::theme::Palette;
use gpui_kit::prelude::*;
use gpui_kit::*;

pub fn toolbar(p: &Palette) -> Div {
    div().flex_none().px_4().py_3().flex().flex_wrap().items_center().gap_x_4().gap_y_2().border_b_1().border_color(p.border)
}

/// The place of a picture. `about` tells screen readers what it shows and which keys it takes.
pub fn stage(focus: &FocusHandle, about: impl Into<SharedString>, p: &Palette, paint: impl FnOnce(Bounds<Pixels>, &mut Window, &mut App) + 'static) -> Stateful<Div> {
    div()
        .id("stage")
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .bg(p.surface)
        .track_focus(focus)
        .keyboard(Outline::Inside, p)
        .role(Role::GraphicsDocument)
        .aria_label(about)
        .child(canvas(|_, _, _| (), move |bounds, _, window, cx| window.with_content_mask(Some(ContentMask { bounds }), |window| paint(bounds, window, cx))).size_full())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Step,
    Done,
    Problem,
}

/// `aside` is at the right end.
pub fn note(tone: Tone, text: impl Into<SharedString>, aside: impl Into<SharedString>, p: &Palette) -> Stateful<Div> {
    let (text, aside) = (text.into(), aside.into());
    let mark = match tone {
        Tone::Step => None,
        Tone::Done => Some(icon("icons/circle-check.svg", 15., p.green)),
        Tone::Problem => Some(icon("icons/triangle-alert.svg", 15., p.danger)),
    };
    div()
        .id("note")
        .role(Role::Status)
        .aria_label(text.clone())
        .flex_none()
        .min_h(px(38.))
        .px_4()
        .py_2()
        .flex()
        .items_center()
        .gap_2()
        .border_t_1()
        .border_color(p.border)
        .text_sm()
        .children(mark)
        .child(div().flex_1().min_w_0().text_color(if tone == Tone::Problem { p.danger } else { p.text }).child(text))
        .child(div().flex_none().text_color(p.muted).child(aside))
}

pub fn problem(text: impl Into<SharedString>, p: &Palette) -> Stateful<Div> {
    let text = text.into();
    div()
        .id("problem")
        .role(Role::Alert)
        .aria_label(text.clone())
        .flex()
        .items_center()
        .gap_1()
        .text_sm()
        .text_color(p.danger)
        .child(icon("icons/triangle-alert.svg", 14., p.danger))
        .child(div().min_w_0().child(text))
}
