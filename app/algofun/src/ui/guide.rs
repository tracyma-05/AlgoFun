//! What is worth knowing about the open algorithm.

use crate::theme::Palette;
use algo_catalog::Entry;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::*;
use gpui_kit::*;

pub const GUIDE_W: f32 = 300.;

pub fn guide(entry: &'static Entry, scroll: &ScrollHandle, p: &Palette) -> impl IntoElement + use<> {
    let heading = |text: &'static str| div().pt_2().text_sm().font_weight(FontWeight::SEMIBOLD).child(text);
    let facts = entry.facts.iter().map(|(name, value)| {
        div()
            .id(*name)
            .role(Role::Label)
            .aria_label(format!("{name}：{value}"))
            .flex()
            .justify_between()
            .gap_3()
            .py_1()
            .border_b_1()
            .border_color(p.border)
            .child(div().flex_none().max_w(px(130.)).text_color(p.muted).child(*name))
            .child(div().min_w_0().text_right().child(*value))
    });
    let content = div()
        .id("guide")
        .track_scroll(scroll)
        .size_full()
        .overflow_y_scroll()
        .p_4()
        .flex()
        .flex_col()
        .gap_1()
        .text_sm()
        .child(div().text_base().font_weight(FontWeight::SEMIBOLD).child(entry.name))
        .child(div().text_color(p.muted).child(entry.english))
        .child(div().pt_1().child(entry.summary))
        .child(heading("复杂度与特点"))
        .children(facts)
        .children(entry.sections().flat_map(|(title, text)| [heading(title), div().line_height(relative(1.65)).child(text)]));
    div().id("guide-panel").role(Role::Complementary).aria_label("说明").size_full().bg(p.surface).child(content).vertical_scrollbar(scroll)
}
