//! All categories with their algorithms, and what a search finds.

use super::main_view::{CATEGORY_ICONS, MainView};
use super::{KeyboardExt, Outline, TipExt, icon, revealed};
use crate::theme::Palette;
use algo_catalog::{CATEGORIES, Entry};
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::*;
use gpui_kit::*;

impl MainView {
    fn chip(&self, entry: &'static Entry, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (hover, border) = (p.hover, p.accent);
        let chip = div()
            .id(entry.id)
            .h(px(30.))
            .px_3()
            .flex()
            .items_center()
            .rounded_md()
            .border_1()
            .border_color(p.border)
            .bg(p.surface)
            .text_sm()
            .cursor_pointer()
            .hover(move |s| s.bg(hover).border_color(border))
            .keyboard(Outline::Inside, p)
            .role(Role::Link)
            .aria_label(format!("{}，{}", entry.name, entry.summary))
            .child(entry.name)
            .tip(entry.summary)
            .on_click(cx.listener(move |this, _, window, cx| this.open(entry, window, cx)));
        revealed(chip)
    }

    pub(super) fn render_overview(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let found = self.found();
        let is_searching = !self.query.is_empty();
        let mut list = div().flex().flex_col().gap_4();
        if is_searching {
            let chips: Vec<_> = found.iter().map(|(_, entry)| self.chip(entry, p, cx).into_any_element()).collect();
            let title = if chips.is_empty() { "没有找到，换个词试试".to_string() } else { format!("找到 {} 个", chips.len()) };
            list = list.child(div().text_sm().text_color(p.muted).child(title)).child(div().flex().flex_wrap().gap_2().children(chips));
        } else {
            for (i, category) in CATEGORIES.iter().enumerate() {
                let groups: Vec<_> = category
                    .groups
                    .iter()
                    .map(|group| {
                        let chips: Vec<_> = group.entries.iter().map(|entry| self.chip(entry, p, cx).into_any_element()).collect();
                        div()
                            .flex()
                            .gap_3()
                            .child(div().w(px(104.)).flex_none().pt(px(6.)).text_sm().text_color(p.muted).child(group.name))
                            .child(div().flex_1().min_w_0().flex().flex_wrap().gap_2().children(chips))
                    })
                    .collect();
                let head = div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon(CATEGORY_ICONS[i], 18., p.accent_text))
                    .child(div().id(category.id).role(Role::Heading).aria_label(category.name).text_base().font_weight(FontWeight::SEMIBOLD).child(category.name))
                    .child(div().text_sm().text_color(p.muted).child(format!("{} 个", category.entries().count())))
                    .child(div().flex_1().min_w_0().text_sm().text_color(p.muted).child(category.summary));
                list = list.child(div().p_4().flex().flex_col().gap_3().rounded_xl().bg(p.elevated).border_1().border_color(p.border).child(head).children(groups));
            }
        }
        let intro = div()
            .flex()
            .flex_wrap()
            .items_end()
            .justify_between()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().text_xl().font_weight(FontWeight::SEMIBOLD).child("看得见的算法"))
                    .child(div().text_sm().text_color(p.muted).child(format!("{} 类，{} 个。选一个，一步步看它怎么工作。", CATEGORIES.len(), algo_catalog::count()))),
            )
            .child(div().w(px(280.)).child(self.render_search(p)));
        div()
            .size_full()
            .child(
                div()
                    .id("overview")
                    .track_scroll(&self.overview_scroll)
                    .size_full()
                    .overflow_y_scroll()
                    .p_6()
                    .child(div().max_w(px(1180.)).mx_auto().flex().flex_col().gap_5().child(intro).child(list)),
            )
            .vertical_scrollbar(&self.overview_scroll)
            .into_any_element()
    }

    pub(super) fn render_search(&self, p: &Palette) -> impl IntoElement + use<> {
        Input::new(&self.search).prefix(icon("icons/search.svg", 14., p.muted)).cleanable(true).aria_label("搜索算法（Ctrl+F）")
    }
}
