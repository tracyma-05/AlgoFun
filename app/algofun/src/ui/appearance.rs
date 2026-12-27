//! The appearance menu: light/dark, theme color, the holiday themes of Next.Theme, and updates.

use super::main_view::{MainView, TITLE_BAR_H};
use super::{KeyboardExt, Outline, TipExt, icon, revealed, segments};
use crate::theme::{self, ACCENT_PRESETS, Palette, SYSTEM_ACCENT, ThemeMode, widgets};
use gpui_kit::component::FocusTrapElement;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::*;
use gpui_kit::*;

impl MainView {
    /// Saves what the shared holiday theme widgets change.
    pub(super) fn save_season(&self) -> widgets::OnChange {
        let app = self.app.clone();
        std::rc::Rc::new(move |season, _, cx| app.update(cx, |app, cx| app.update_look(|s| s.season = season, cx)))
    }

    pub(super) fn render_appearance(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let settings = &self.app.read(cx).settings;
        let section = |title: &'static str| div().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(p.muted).child(title);

        let app = self.app.clone();
        let modes = [(ThemeMode::System, "跟随系统"), (ThemeMode::Light, "浅色"), (ThemeMode::Dark, "深色")];
        let modes = segments(modes.map(|(m, label)| (m, label.into())), settings.theme, p, move |mode, _, cx| {
            app.update(cx, |app, cx| app.update_look(|s| s.theme = mode, cx));
        });

        let swatch = |color: u32, value: String, name: &'static str| {
            let system = value == SYSTEM_ACCENT;
            let selected = settings.accent.eq_ignore_ascii_case(&value);
            let swatch = div()
                .id(name)
                .size(px(30.))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(theme::readable(rgb(color).into()))
                .cursor_pointer()
                .border_2()
                .border_color(if selected { p.text } else { transparent_black() })
                .hover(|s| s.opacity(0.85))
                .keyboard(Outline::Around, p)
                .role(Role::RadioButton)
                .aria_label(name)
                .aria_toggled(if selected { Toggled::True } else { Toggled::False })
                .when(selected, |d| d.child(icon("icons/check.svg", 14., white())))
                .when(system && !selected, |d| d.child(icon("icons/monitor.svg", 13., white())))
                .tip(name)
                .on_click(cx.listener(move |this, _, _, cx| {
                    let value = value.clone();
                    this.app.update(cx, |app, cx| app.update_look(|s| s.accent = value, cx));
                }));
            revealed(swatch)
        };
        let system = swatch(theme::system_accent().unwrap_or(theme::DEFAULT_ACCENT), SYSTEM_ACCENT.into(), "跟随系统强调色");
        let presets = ACCENT_PRESETS.map(|(name, color)| swatch(color, format!("#{color:06X}"), name));

        let content = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(section("主题"))
            .child(modes)
            .child(section("主题色"))
            .child(div().flex().flex_wrap().gap_2().child(system).children(presets))
            .children(widgets::accent_hint(p, cx))
            .child(section("更新"))
            .child(super::update::settings_block(&self.updater, p, cx))
            // Last: it is much longer than the rest.
            .child(section("节日主题"))
            .child(widgets::season_picker(&settings.season, p, self.save_season(), cx));

        let panel = div()
            .id("menu")
            .role(Role::Dialog)
            .aria_label("外观")
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded_xl()
            .bg(p.elevated)
            .border_1()
            .border_color(p.border)
            .shadow_lg()
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(div().h_auto().p_3().child(content).overflow_y_scrollbar().id("menu-appearance"))
            .focus_trap("menu", &self.appearance_focus);

        div()
            .id("menu-backdrop")
            .absolute()
            .inset_0()
            // Otherwise a click on the palette button closes the menu here and opens it again there.
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.close_appearance(window, cx)),
            )
            // Spans the space below the title bar, so a taller panel shrinks to it and scrolls.
            .child(div().absolute().top(px(TITLE_BAR_H - 2.)).bottom_3().right(px(146.)).w(px(320.)).flex().flex_col().child(panel))
            .into_any_element()
    }
}
