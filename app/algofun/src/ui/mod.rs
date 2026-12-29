//! Views and small shared building blocks.

mod appearance;
mod calendar;
mod cells;
mod fractal;
mod go;
mod gomoku;
mod graph;
mod grid;
mod guess;
mod guide;
mod life;
mod lights;
pub mod main_view;
mod maze;
mod mines;
mod nodes;
mod overview;
mod paint;
mod plane;
mod player;
mod roles;
mod scenes;
mod search;
mod slider;
mod stage;
mod stones;
mod structure;
mod sudoku;
mod trace;
mod update;
mod xiangqi;

use crate::theme::Palette;
use gpui_kit::base::A11yDisabledExt;
use gpui_kit::component::Sizable;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::{IntoElement, *};

pub fn icon(name: &'static str, size: f32, color: Hsla) -> Svg {
    svg().path(SharedString::new_static(name)).size(px(size)).flex_none().text_color(color)
}

/// Where the outline of the focused control goes.
#[derive(Clone, Copy, PartialEq)]
pub enum Outline {
    /// Only for controls with an opaque fill: GPUI paints it behind the whole control.
    Around,
    Inside,
}

/// Reachable with Tab, with a visible outline while the keyboard is used. Enter and Space click it.
pub trait KeyboardExt: Sized {
    fn keyboard(self, outline: Outline, p: &Palette) -> Self;
}

impl KeyboardExt for Stateful<Div> {
    fn keyboard(self, outline: Outline, p: &Palette) -> Self {
        // The accent color would blend into the title bar and the filled buttons.
        let ring = p.text;
        self.tab_index(0).focus_visible(move |s| {
            s.shadow(vec![BoxShadow {
                color: ring,
                offset: point(px(0.), px(0.)),
                blur_radius: px(0.),
                spread_radius: px(2.),
                inset: outline == Outline::Inside,
            }])
        })
    }
}

/// Lets the scrollable area around this control follow the focus to it. Only the wrapper that gpui-kit's own
/// controls get from `a11y_disabled` tells the area where they are. It goes last, after every other setting.
pub fn revealed(control: Stateful<Div>) -> impl IntoElement {
    control.a11y_disabled(false)
}

/// Square, borderless icon button. The label is its tooltip and its name for screen readers.
pub fn icon_button(id: impl Into<ElementId>, name: &'static str, label: impl Into<SharedString>, p: &Palette) -> Stateful<Div> {
    icon_on(id, name, label, (transparent_black(), p.hover, p.muted), p).rounded_md()
}

/// The one to press most of the time.
pub fn filled_icon_button(id: impl Into<ElementId>, name: &'static str, label: impl Into<SharedString>, p: &Palette) -> Stateful<Div> {
    icon_on(id, name, label, (p.accent, p.accent_hover, p.on_accent), p).rounded_full()
}

fn icon_on(id: impl Into<ElementId>, name: &'static str, label: impl Into<SharedString>, (ground, hover, ink): (Hsla, Hsla, Hsla), p: &Palette) -> Stateful<Div> {
    let label = label.into();
    div()
        .id(id.into())
        .size(px(32.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .bg(ground)
        .cursor_pointer()
        .keyboard(Outline::Inside, p)
        .role(Role::Button)
        .aria_label(label.clone())
        .hover(move |s| s.bg(hover))
        .child(icon(name, 16., ink))
        .tip(label)
}

/// A button with words on it.
pub fn text_button(id: impl Into<ElementId>, label: impl Into<SharedString>, p: &Palette) -> Stateful<Div> {
    words(id, label, (p.surface, p.hover, p.border_strong, p.text), p)
}

/// The one to press most of the time.
pub fn primary_button(id: impl Into<ElementId>, label: impl Into<SharedString>, p: &Palette) -> Stateful<Div> {
    words(id, label, (p.accent, p.accent_hover, p.accent, p.on_accent), p)
}

fn words(id: impl Into<ElementId>, label: impl Into<SharedString>, (ground, hover, border, text): (Hsla, Hsla, Hsla, Hsla), p: &Palette) -> Stateful<Div> {
    let label = label.into();
    div()
        .id(id.into())
        .h(px(30.))
        .px_3()
        .flex_none()
        .flex()
        .items_center()
        .rounded_md()
        .border_1()
        .border_color(border)
        .bg(ground)
        .text_sm()
        .text_color(text)
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .keyboard(Outline::Inside, p)
        .role(Role::Button)
        .aria_label(label.clone())
        .child(label)
}

/// One choice out of a few, side by side.
pub fn segments<T: Copy + PartialEq + 'static>(
    options: impl IntoIterator<Item = (T, SharedString)>,
    current: T,
    p: &Palette,
    on_pick: impl Fn(T, &mut Window, &mut App) + 'static,
) -> Div {
    let on_pick = std::rc::Rc::new(on_pick);
    div().flex().p_0p5().gap_0p5().rounded_lg().bg(p.hover).children(options.into_iter().map(|(value, label)| {
        let active = value == current;
        let on_pick = on_pick.clone();
        let segment = div()
            .id(label.clone())
            .flex_1()
            .h(px(28.))
            .px_3()
            .flex()
            .items_center()
            .justify_center()
            .whitespace_nowrap()
            .rounded_md()
            .text_sm()
            .cursor_pointer()
            .keyboard(Outline::Inside, p)
            .role(Role::RadioButton)
            .aria_label(label.clone())
            .aria_toggled(if active { Toggled::True } else { Toggled::False })
            .when(active, |d| d.bg(p.surface).shadow_sm())
            .text_color(if active { p.text } else { p.muted })
            .child(label)
            .on_click(move |_, window, cx| on_pick(value, window, cx));
        revealed(segment)
    }))
}

/// One choice out of many, as a menu.
pub fn choice<T: Clone + PartialEq + 'static>(
    id: &'static str,
    label: &'static str,
    options: Vec<(T, SharedString)>,
    current: T,
    p: &Palette,
    on_pick: impl Fn(T, &mut Window, &mut App) + 'static,
) -> Div {
    let shown = options.iter().find(|(value, _)| *value == current).map_or_else(|| "—".into(), |(_, text)| text.clone());
    choice_named(id, (label, shown), options, current, p, on_pick)
}

/// A [`choice`] whose button says something else than the menu, for options with an explanation.
pub fn choice_named<T: Clone + PartialEq + 'static>(
    id: &'static str,
    (label, shown): (&'static str, SharedString),
    options: Vec<(T, SharedString)>,
    current: T,
    p: &Palette,
    on_pick: impl Fn(T, &mut Window, &mut App) + 'static,
) -> Div {
    let on_pick = std::rc::Rc::new(on_pick);
    let button = Button::new(id).small().outline().dropdown_caret(true).label(shown.clone()).accessibility_label(format!("{label}：{shown}"));
    let menu = button.dropdown_menu(move |menu, _, _| {
        let menu = menu.scrollable(true).max_h(px(320.));
        options.iter().fold(menu, |menu, (value, text)| {
            let (on_pick, value) = (on_pick.clone(), value.clone());
            let item = PopupMenuItem::new(text.clone()).checked(value == current);
            menu.item(item.on_click(move |_, window, cx| on_pick(value.clone(), window, cx)))
        })
    });
    div().flex().items_center().gap_1p5().child(div().text_sm().text_color(p.muted).child(label)).child(menu)
}

/// Buttons that float over a picture, top right.
pub fn floating_tools(p: &Palette) -> Div {
    div()
        .absolute()
        .top_3()
        .right_3()
        .p_0p5()
        .flex()
        .flex_col()
        .gap_0p5()
        .rounded_lg()
        .bg(p.elevated)
        .border_1()
        .border_color(p.border)
        .shadow_sm()
        .occlude()
}

pub trait TipExt: Sized {
    fn tip(self, text: impl Into<SharedString>) -> Self;
}

impl TipExt for Stateful<Div> {
    fn tip(self, text: impl Into<SharedString>) -> Self {
        let text: SharedString = text.into();
        self.tooltip(move |window, cx| gpui_kit::component::tooltip::Tooltip::new(text.clone()).build(window, cx))
    }
}

/// Different every time, for random examples.
pub fn fresh_seed() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    std::hash::RandomState::new().build_hasher().finish()
}
