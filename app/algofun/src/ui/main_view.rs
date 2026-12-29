//! Main window: title bar, the categories on the left, their algorithms next to them, then the open one.

use super::calendar::CalendarPage;
use super::fractal::FractalPage;
use super::go::GoPage;
use super::gomoku::GomokuPage;
use super::graph::GraphPage;
use super::guess::GuessPage;
use super::guide::{GUIDE_W, guide};
use super::life::LifePage;
use super::lights::LightsPage;
use super::maze::MazePage;
use super::mines::MinesPage;
use super::plane::PlanePage;
use super::structure::StructurePage;
use super::sudoku::SudokuPage;
use super::trace::{MethodPage, SortPage};
use super::xiangqi::XiangqiPage;
use super::{KeyboardExt, Outline, TipExt, icon, icon_button};
use crate::app::AlgoFun;
use crate::platform;
use crate::theme::{self, Active, Palette, widgets};
use crate::updater::Updater;
use algo_catalog::{CATEGORIES, Entry};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::*;
use gpui_kit::*;

actions!(algofun, [CloseOverlay, Find, ShowOverview, ToggleGuide]);

/// Shows a category, counted from 0.
#[derive(Clone, PartialEq, Debug, Action)]
#[action(namespace = algofun, no_json)]
pub struct ShowCategory(usize);

/// In the order of [`CATEGORIES`].
pub(super) const CATEGORY_ICONS: [&str; CATEGORIES.len()] = [
    "icons/arrow-up-narrow-wide.svg",
    "icons/binoculars.svg",
    "icons/type.svg",
    "icons/table-2.svg",
    "icons/undo-2.svg",
    "icons/hash.svg",
    "icons/network.svg",
    "icons/waypoints.svg",
    "icons/snowflake.svg",
    "icons/puzzle.svg",
];

pub fn bind_keys(cx: &mut App) {
    super::update::bind_keys(cx);
    let context = Some("MainView");
    cx.bind_keys([
        KeyBinding::new("escape", CloseOverlay, context),
        KeyBinding::new("ctrl-f", Find, context),
        KeyBinding::new("f1", ToggleGuide, context),
        KeyBinding::new("ctrl-0", ShowOverview, context),
    ]);
    let categories = ["ctrl-1", "ctrl-2", "ctrl-3", "ctrl-4", "ctrl-5", "ctrl-6", "ctrl-7", "ctrl-8", "ctrl-9"];
    cx.bind_keys(categories.into_iter().enumerate().map(|(i, keys)| KeyBinding::new(keys, ShowCategory(i), context)));
}

pub(super) const TITLE_BAR_H: f32 = 52.;
const RAIL_W: f32 = 160.;
/// With icons only.
const NARROW_RAIL_W: f32 = 57.;
const LIST_W: f32 = 212.;
/// Narrower windows show the rail as icons only.
const WIDE_ENOUGH_FOR_NAMES: f32 = 1080.;
/// In narrower windows the explanation covers the right part of the page, and only when asked for.
const WIDE_ENOUGH_FOR_GUIDE: f32 = 1240.;

/// Only the open one is kept.
enum Page {
    Overview,
    Sort(Entity<SortPage>),
    Method(Entity<MethodPage>),
    Structure(Entity<StructurePage>),
    Graph(Entity<GraphPage>),
    Plane(Entity<PlanePage>),
    Fractal(Entity<FractalPage>),
    Maze(Entity<MazePage>),
    Mines(Entity<MinesPage>),
    Calendar(Entity<CalendarPage>),
    Lights(Entity<LightsPage>),
    Sudoku(Entity<SudokuPage>),
    Guess(Entity<GuessPage>),
    Gomoku(Entity<GomokuPage>),
    Go(Entity<GoPage>),
    Xiangqi(Entity<XiangqiPage>),
    Life(Entity<LifePage>),
}

pub struct MainView {
    pub(super) app: Entity<AlgoFun>,
    pub(super) updater: Entity<Updater>,
    focus: FocusHandle,
    pub(super) appearance_focus: FocusHandle,
    /// The button that opens the appearance menu; it gets the focus back when the menu closes.
    appearance_button: FocusHandle,
    appearance_open: bool,
    page: Page,
    /// The open algorithm and its category; `None` for the overview.
    current: Option<(usize, &'static Entry)>,
    /// What was last open in each category.
    last: [&'static Entry; CATEGORIES.len()],
    pub(super) search: Entity<InputState>,
    pub(super) query: String,
    list_focus: FocusHandle,
    list_scroll: ScrollHandle,
    pub(super) overview_scroll: ScrollHandle,
    guide_scroll: ScrollHandle,
    /// The explanation is open over the page of a narrow window.
    guide_over: bool,
    _subs: Vec<Subscription>,
}

impl MainView {
    pub fn new(app: Entity<AlgoFun>, updater: Entity<Updater>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("搜索算法"));
        let subs = vec![
            cx.observe(&app, |_, _, cx| cx.notify()),
            super::update::watch(&updater, window, cx),
            cx.subscribe_in(&search, window, |this, search, e: &InputEvent, window, cx| match e {
                InputEvent::Change => {
                    this.query = search.read(cx).value().trim().to_string();
                    this.list_scroll.set_offset(Point::default());
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => {
                    if let Some((_, entry)) = this.found().first() {
                        this.open(entry, window, cx);
                    }
                }
                _ => {}
            }),
            // A focused control can disappear: a menu closes, a page changes. Without a focus inside this view
            // its shortcuts would be dead.
            cx.on_focus_lost(window, |this, window, cx| {
                let focus = if this.appearance_open { &this.appearance_focus } else { &this.focus };
                let focus = this.updater.read(cx).dialog_focus().unwrap_or(focus).clone();
                focus.focus(window, cx);
            }),
            cx.observe_window_bounds(window, |this, window, cx| {
                crate::remember_window(&this.app, window, cx);
                cx.notify();
            }),
            cx.observe_window_appearance(window, |this, _, cx| this.refresh_look(cx)),
            cx.observe_window_activation(window, |this, window, cx| {
                if window.is_window_active() {
                    this.refresh_look(cx);
                }
            }),
        ];
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let saved = app.read(cx).settings.algorithm.as_deref().and_then(algo_catalog::find);
        let mut view = Self {
            app,
            updater,
            focus,
            appearance_focus: cx.focus_handle(),
            appearance_button: cx.focus_handle().tab_index(0).tab_stop(true),
            appearance_open: false,
            page: Page::Overview,
            current: None,
            last: std::array::from_fn(|i| &CATEGORIES[i].groups[0].entries[0]),
            search,
            query: String::new(),
            list_focus: cx.focus_handle().tab_index(0).tab_stop(true),
            list_scroll: ScrollHandle::new(),
            overview_scroll: ScrollHandle::new(),
            guide_scroll: ScrollHandle::new(),
            guide_over: false,
            _subs: subs,
        };
        if let Some((_, entry)) = saved {
            view.open(entry, window, cx);
        }
        view
    }

    /// Windows light/dark or accent changed, or a holiday began.
    fn refresh_look(&mut self, cx: &mut Context<Self>) {
        let settings = self.app.read(cx).settings.clone();
        theme::apply_if_changed(&settings, cx);
    }

    pub(super) fn found(&self) -> Vec<(usize, &'static Entry)> {
        if self.query.is_empty() { Vec::new() } else { algo_catalog::search(&self.query) }
    }

    pub(super) fn open(&mut self, entry: &'static Entry, window: &mut Window, cx: &mut Context<Self>) {
        self.end_search(window, cx);
        self.show(entry, window, cx);
        self.focus_page(window, cx);
    }

    fn end_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.query.is_empty() {
            self.query.clear();
            self.search.update(cx, |search, cx| search.set_value("", window, cx));
            self.list_scroll.set_offset(Point::default());
        }
    }

    fn show(&mut self, entry: &'static Entry, window: &mut Window, cx: &mut Context<Self>) {
        let Some((category, _)) = algo_catalog::find(entry.id) else { return };
        self.appearance_open = false;
        if self.current.is_some_and(|(_, open)| open.id == entry.id) {
            return cx.notify();
        }
        if self.current.is_none_or(|(open, _)| open != category) {
            self.list_scroll.set_offset(Point::default());
        }
        let Some(page) = self.page_for(entry.id, window, cx) else {
            log::error!("nothing shows {}", entry.id);
            return self.show_overview(window, cx);
        };
        self.page = page;
        self.current = Some((category, entry));
        self.last[category] = entry;
        self.guide_scroll.set_offset(Point::default());
        if let Some((place, _)) = self.listed().into_iter().find(|(_, listed)| listed.id == entry.id) {
            self.list_scroll.scroll_to_item(place);
        }
        self.app.update(cx, |app, cx| app.update_settings(|s| s.algorithm = Some(entry.id.into()), cx));
        cx.notify();
    }

    /// The sort page and the page of points stay for their next algorithm and keep their data.
    fn page_for(&self, id: &'static str, window: &mut Window, cx: &mut Context<Self>) -> Option<Page> {
        let app = self.app.clone();
        Some(match id {
            "game.maze" => Page::Maze(cx.new(|cx| MazePage::new(app, cx))),
            "game.mines" => Page::Mines(cx.new(MinesPage::new)),
            "game.calendar" => Page::Calendar(cx.new(CalendarPage::new)),
            "game.lights" => Page::Lights(cx.new(LightsPage::new)),
            "game.sudoku" => Page::Sudoku(cx.new(SudokuPage::new)),
            "game.guess" => Page::Guess(cx.new(GuessPage::new)),
            "game.gomoku" => Page::Gomoku(cx.new(GomokuPage::new)),
            "game.go" => Page::Go(cx.new(GoPage::new)),
            "game.xiangqi" => Page::Xiangqi(cx.new(XiangqiPage::new)),
            "game.life" => Page::Life(cx.new(LifePage::new)),
            _ if algo_classic::sort::ids().any(|sort| sort == id) => match &self.page {
                Page::Sort(page) => {
                    page.update(cx, |page, cx| page.show(id, cx));
                    Page::Sort(page.clone())
                }
                _ => Page::Sort(cx.new(|cx| SortPage::new(app, id, cx))),
            },
            _ => {
                if let Some(method) = algo_classic::method::find(id) {
                    Page::Method(cx.new(|cx| MethodPage::new(app, method, window, cx)))
                } else if let Some(algorithm) = algo_graph::find(id) {
                    Page::Graph(cx.new(|cx| GraphPage::new(app, algorithm, window, cx)))
                } else if let Some(algorithm) = algo_graph::plane::find(id) {
                    match &self.page {
                        Page::Plane(page) => {
                            page.update(cx, |page, cx| page.show(algorithm, cx));
                            Page::Plane(page.clone())
                        }
                        _ => Page::Plane(cx.new(|cx| PlanePage::new(app, algorithm, cx))),
                    }
                } else if let Some(fractal) = algo_fractal::find(id) {
                    Page::Fractal(cx.new(|cx| FractalPage::new(fractal, cx)))
                } else {
                    let structure = algo_structure::create(id)?;
                    Page::Structure(cx.new(|cx| StructurePage::new(app, structure, window, cx)))
                }
            }
        })
    }

    pub(super) fn show_overview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        (self.page, self.current, self.appearance_open) = (Page::Overview, None, false);
        self.end_search(window, cx);
        self.app.update(cx, |app, cx| app.update_settings(|s| s.algorithm = None, cx));
        self.focus.focus(window, cx);
        cx.notify();
    }

    fn show_category(&mut self, category: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(entry) = self.last.get(category) {
            self.open(entry, window, cx);
        }
    }

    /// Where the keys of the player and the games go.
    fn focus_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match &self.page {
            Page::Overview => self.focus.focus(window, cx),
            Page::Sort(page) => page.clone().update(cx, |page, cx| page.focus(window, cx)),
            Page::Method(page) => page.clone().update(cx, |page, cx| page.focus(window, cx)),
            Page::Structure(page) => page.clone().update(cx, |page, cx| page.focus(window, cx)),
            Page::Graph(page) => page.clone().update(cx, |page, cx| page.focus(window, cx)),
            Page::Plane(page) => page.clone().update(cx, |page, cx| page.focus(window, cx)),
            Page::Fractal(page) => page.clone().update(cx, |page, cx| page.focus(window, cx)),
            Page::Maze(page) => page.clone().update(cx, |page, cx| page.focus(window, cx)),
            Page::Mines(page) => page.clone().update(cx, |page, cx| page.focus(window, cx)),
            Page::Calendar(page) => page.clone().update(cx, |page, cx| page.focus(window, cx)),
            Page::Lights(page) => page.clone().update(cx, |page, cx| page.focus(window, cx)),
            Page::Sudoku(page) => page.clone().update(cx, |page, cx| page.focus(window, cx)),
            Page::Guess(page) => page.clone().update(cx, |page, cx| page.focus(window, cx)),
            Page::Gomoku(page) => page.clone().update(cx, |page, cx| page.focus(window, cx)),
            Page::Go(page) => page.clone().update(cx, |page, cx| page.focus(window, cx)),
            Page::Xiangqi(page) => page.clone().update(cx, |page, cx| page.focus(window, cx)),
            Page::Life(page) => page.clone().update(cx, |page, cx| page.focus(window, cx)),
        }
    }

    fn render_page(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        match &self.page {
            Page::Overview => self.render_overview(p, cx),
            Page::Sort(page) => page.clone().into_any_element(),
            Page::Method(page) => page.clone().into_any_element(),
            Page::Structure(page) => page.clone().into_any_element(),
            Page::Graph(page) => page.clone().into_any_element(),
            Page::Plane(page) => page.clone().into_any_element(),
            Page::Fractal(page) => page.clone().into_any_element(),
            Page::Maze(page) => page.clone().into_any_element(),
            Page::Mines(page) => page.clone().into_any_element(),
            Page::Calendar(page) => page.clone().into_any_element(),
            Page::Lights(page) => page.clone().into_any_element(),
            Page::Sudoku(page) => page.clone().into_any_element(),
            Page::Guess(page) => page.clone().into_any_element(),
            Page::Gomoku(page) => page.clone().into_any_element(),
            Page::Go(page) => page.clone().into_any_element(),
            Page::Xiangqi(page) => page.clone().into_any_element(),
            Page::Life(page) => page.clone().into_any_element(),
        }
    }

    fn has_room_for_guide(window: &Window) -> bool {
        window.viewport_size().width >= px(WIDE_ENOUGH_FOR_GUIDE)
    }

    fn is_guide_shown(&self, window: &Window, cx: &App) -> bool {
        self.current.is_some() && if Self::has_room_for_guide(window) { self.app.read(cx).settings.guide } else { self.guide_over }
    }

    fn toggle_guide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if Self::has_room_for_guide(window) {
            self.app.update(cx, |app, cx| app.update_settings(|s| s.guide = !s.guide, cx));
        } else {
            self.guide_over = !self.guide_over;
        }
        cx.notify();
    }

    fn on_close_overlay(&mut self, _: &CloseOverlay, window: &mut Window, cx: &mut Context<Self>) {
        if self.appearance_open {
            self.close_appearance(window, cx);
        } else if !self.query.is_empty() {
            self.end_search(window, cx);
        } else if self.guide_over {
            self.guide_over = false;
        }
        cx.notify();
    }

    fn open_appearance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.appearance_open = true;
        self.appearance_focus.focus(window, cx);
        cx.notify();
    }

    pub(super) fn close_appearance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.appearance_open = false;
        self.appearance_button.focus(window, cx);
        cx.notify();
    }

    fn render_title_bar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = Palette::get(cx).title_bar();
        let control = |id: &'static str, glyph: &'static str, label: &'static str, area: WindowControlArea| {
            let close = area == WindowControlArea::Close;
            let hover: Hsla = if close { rgb(0xC42B1C).into() } else { p.hover };
            div()
                .id(id)
                .w(px(46.))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .font_family("Segoe Fluent Icons")
                .text_size(px(10.))
                .text_color(p.muted)
                .role(Role::Button)
                .aria_label(label)
                .window_control_area(area)
                .hover(move |s| s.bg(hover))
                .child(glyph)
        };
        let separator = || div().w(px(1.)).h(px(18.)).bg(p.border).mx_1();
        let title = self.current.map(|(category, entry)| format!("{} · {}", CATEGORIES[category].name, entry.name));
        let guide_shown = self.is_guide_shown(window, cx);
        let guide = self.current.is_some().then(|| {
            icon_button("guide-toggle", "icons/book-open.svg", "说明（F1）", &p)
                .aria_toggled(if guide_shown { Toggled::True } else { Toggled::False })
                .when(guide_shown, |b| b.bg(p.hover))
                .on_click(cx.listener(|this, _, window, cx| this.toggle_guide(window, cx)))
        });
        let tools = div()
            .flex()
            .items_center()
            .gap_0p5()
            .children(guide)
            .child(icon_button("folder", "icons/folder-open.svg", "打开数据和日志文件夹", &p).on_click(|_, _, cx| cx.open_with_system(&platform::data_dir())))
            .child(
                icon_button("appearance", "icons/palette.svg", "外观与更新", &p)
                    .track_focus(&self.appearance_button)
                    .when(self.appearance_open, |b| b.bg(p.hover))
                    .on_click(cx.listener(|this, _, window, cx| {
                        if this.appearance_open {
                            this.close_appearance(window, cx);
                        } else {
                            this.open_appearance(window, cx);
                        }
                    })),
            );
        let maximize = if window.is_maximized() { ("\u{E923}", "还原") } else { ("\u{E922}", "最大化") };
        div()
            .relative()
            .h(px(TITLE_BAR_H))
            .w_full()
            .flex_none()
            .flex()
            .items_center()
            .bg(p.surface)
            .child(
                div()
                    .relative()
                    .h_full()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .pl_4()
                    .window_control_area(WindowControlArea::Drag)
                    .children(Active::season(cx).map(|s| widgets::title_bar_decor(s, &p)))
                    .child(img("app/icon.png").size(px(24.)).flex_none())
                    .child(div().flex_none().text_base().font_weight(FontWeight::SEMIBOLD).text_color(p.text).child("AlgoFun"))
                    .children(title.map(|title| div().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_sm().text_color(p.muted).child(title))),
            )
            .child(tools)
            .child(separator())
            .child(control("min", "\u{E921}", "最小化", WindowControlArea::Min))
            .child(control("max", maximize.0, maximize.1, WindowControlArea::Max))
            .child(control("close", "\u{E8BB}", "关闭", WindowControlArea::Close))
    }

    fn render_rail(&self, p: &Palette, window: &Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let named = window.viewport_size().width >= px(WIDE_ENOUGH_FOR_NAMES);
        let current = self.current.map(|(category, _)| category);
        let hover = p.hover;
        let item = |id: &'static str, label: &'static str, keys: String, ic: &'static str, active: bool| {
            div()
                .id(id)
                .h(px(36.))
                .flex_none()
                .px_2()
                .flex()
                .items_center()
                .gap_2p5()
                .rounded_lg()
                .text_sm()
                .cursor_pointer()
                .keyboard(Outline::Inside, p)
                .role(Role::Tab)
                .aria_label(label)
                .aria_selected(active)
                .when(!keys.is_empty(), |d| d.aria_keyshortcuts(keys.clone()))
                .map(|d| {
                    if active {
                        d.bg(p.accent_soft).text_color(p.accent_text).font_weight(FontWeight::MEDIUM)
                    } else {
                        d.text_color(p.text).hover(move |s| s.bg(hover))
                    }
                })
                .child(icon(ic, 16., if active { p.accent_text } else { p.muted }))
                .map(|d| {
                    if named {
                        d.child(div().flex_1().whitespace_nowrap().child(label))
                    } else {
                        d.justify_center().tip(if keys.is_empty() { label.to_string() } else { format!("{label}（{keys}）") })
                    }
                })
        };
        let overview = item("overview-tab", "总览", "Ctrl+0".into(), "icons/layout-dashboard.svg", current.is_none())
            .on_click(cx.listener(|this, _, window, cx| this.show_overview(window, cx)));
        let categories: Vec<_> = CATEGORIES
            .iter()
            .enumerate()
            .map(|(i, category)| {
                let keys = if i < 9 { format!("Ctrl+{}", i + 1) } else { String::new() };
                item(category.id, category.name, keys, CATEGORY_ICONS[i], current == Some(i))
                    .on_click(cx.listener(move |this, _, window, cx| this.show_category(i, window, cx)))
            })
            .collect();
        div()
            .id("rail")
            .role(Role::TabList)
            .aria_label("分类")
            .w(px(if named { RAIL_W } else { NARROW_RAIL_W }))
            .flex_none()
            .h_full()
            .overflow_y_scroll()
            .p_2()
            .flex()
            .flex_col()
            .gap_1()
            .bg(p.rail(Active::season(cx)))
            .border_r_1()
            .border_color(p.border)
            .child(overview)
            .child(div().flex_none().h(px(1.)).mx_1().my_1().bg(p.border))
            .children(categories)
    }

    /// The algorithms in the list, each with its place among the headings and rows.
    fn listed(&self) -> Vec<(usize, &'static Entry)> {
        if !self.query.is_empty() {
            return self.found().into_iter().enumerate().map(|(i, (_, entry))| (i, entry)).collect();
        }
        let Some((category, _)) = self.current else { return Vec::new() };
        let mut place = 0;
        let mut listed = Vec::new();
        for group in CATEGORIES[category].groups {
            place += 1;
            for entry in group.entries {
                listed.push((place, entry));
                place += 1;
            }
        }
        listed
    }

    fn on_list_key(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if e.keystroke.modifiers.modified() || !self.list_focus.is_focused(window) {
            return;
        }
        let listed = self.listed();
        let Some(last) = listed.len().checked_sub(1) else { return };
        let open = self.current.map(|(_, entry)| entry.id);
        let at = listed.iter().position(|(_, entry)| Some(entry.id) == open);
        let to = match e.keystroke.key.as_str() {
            "down" => at.map_or(0, |i| (i + 1).min(last)),
            "up" => at.map_or(last, |i| i.saturating_sub(1)),
            "home" => 0,
            "end" => last,
            "enter" => {
                cx.stop_propagation();
                return self.focus_page(window, cx);
            }
            _ => return,
        };
        cx.stop_propagation();
        self.show(listed[to].1, window, cx);
    }

    fn render_list(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let searching = !self.query.is_empty();
        let open = self.current.map(|(_, entry)| entry.id);
        let hover = p.hover;
        let row = |entry: &'static Entry, category: Option<usize>, cx: &mut Context<Self>| {
            let active = Some(entry.id) == open;
            div()
                .id(entry.id)
                .flex_none()
                .min_h(px(30.))
                .px_2p5()
                .py_1()
                .flex()
                .items_center()
                .gap_2()
                .rounded_md()
                .text_sm()
                .cursor_pointer()
                .role(Role::ListBoxOption)
                .aria_label(entry.name)
                .aria_selected(active)
                .when(active, |d| d.aria_active_descendant())
                .map(|d| {
                    if active {
                        d.bg(p.accent_soft).text_color(p.accent_text).font_weight(FontWeight::MEDIUM)
                    } else {
                        d.hover(move |s| s.bg(hover))
                    }
                })
                .child(div().flex_1().min_w_0().child(entry.name))
                .children(category.map(|i| div().flex_none().text_xs().text_color(p.muted).child(CATEGORIES[i].name)))
                .on_click(cx.listener(move |this, _, window, cx| this.open(entry, window, cx)))
                .into_any_element()
        };
        let mut rows = Vec::new();
        if searching {
            rows.extend(self.found().into_iter().map(|(category, entry)| row(entry, Some(category), cx)));
            if rows.is_empty() {
                rows.push(div().p_2().text_sm().text_color(p.muted).child("没有找到，换个词试试").into_any_element());
            }
        } else if let Some((category, _)) = self.current {
            for group in CATEGORIES[category].groups {
                rows.push(div().flex_none().px_2p5().pt_2().pb_1().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(p.muted).child(group.name).into_any_element());
                rows.extend(group.entries.iter().map(|entry| row(entry, None, cx)));
            }
        }
        let list = div()
            .id("algorithms")
            .role(Role::ListBox)
            .aria_label("算法")
            .track_focus(&self.list_focus)
            .keyboard(Outline::Inside, p)
            .on_key_down(cx.listener(Self::on_list_key))
            .track_scroll(&self.list_scroll)
            .size_full()
            .overflow_y_scroll()
            .px_2()
            .pb_3()
            .flex()
            .flex_col()
            .gap_0p5()
            .children(rows);
        div()
            .w(px(LIST_W))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .bg(p.surface)
            .border_r_1()
            .border_color(p.border)
            .child(div().flex_none().p_2().child(self.render_search(p)))
            .child(div().relative().flex_1().min_h_0().child(list).vertical_scrollbar(&self.list_scroll))
    }
}

impl Render for MainView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let season = Active::season(cx);
        let season_prompt = season.filter(|s| s.ask).map(|s| widgets::season_prompt(s, &self.app.read(cx).settings.season, &p, self.save_season()));
        let appearance = self.appearance_open.then(|| self.render_appearance(&p, cx));
        let over = !Self::has_room_for_guide(window);
        let guide = self.current.filter(|_| self.is_guide_shown(window, cx)).map(|(_, entry)| {
            let place = div().w(px(GUIDE_W)).h_full().flex_none().border_l_1().border_color(p.border).child(guide(entry, &self.guide_scroll, &p));
            if over { place.absolute().top_0().right_0().shadow_lg().occlude() } else { place }
        });
        let list = self.current.is_some().then(|| self.render_list(&p, cx));
        let update = super::update::dialog(&self.updater, &p, cx);
        let main = div()
            .id("main")
            .key_context("MainView")
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::on_close_overlay))
            .on_action(cx.listener(|this, _: &Find, window, cx| this.search.update(cx, |search, cx| search.focus(window, cx))))
            .on_action(cx.listener(|this, _: &ShowOverview, window, cx| this.show_overview(window, cx)))
            .on_action(cx.listener(|this, category: &ShowCategory, window, cx| this.show_category(category.0, window, cx)))
            .on_action(cx.listener(|this, _: &ToggleGuide, window, cx| this.toggle_guide(window, cx)))
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(p.bg)
            .text_color(p.text)
            .font_family(".SystemUIFont")
            .child(self.render_title_bar(window, cx))
            .children(season_prompt)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .children(season.and_then(|s| widgets::body_decor(s, p.dark)))
                    .child(self.render_rail(&p, window, cx))
                    .children(list)
                    .child(div().relative().flex_1().min_w_0().h_full().child(self.render_page(&p, cx)))
                    .children(guide),
            )
            // Above everything else in the window.
            .children(appearance.map(|a| deferred(a).with_priority(1)));
        // Next to the main view, not in it: no shortcut of the main view works while it is open.
        div().relative().size_full().font_family(".SystemUIFont").child(main).children(update.map(|u| deferred(u).with_priority(2)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Settings;
    use gpui_kit::test::TestWindowExt;
    use next_theme::{ThemeMode, skins};
    // `gpui_kit::*` has a macro of the same name.
    use std::prelude::v1::test;

    fn open_window(width: f32, cx: &mut TestAppContext) -> (Entity<AlgoFun>, WindowHandle<MainView>) {
        // Traces and pictures are made on background threads.
        cx.executor().allow_parking();
        cx.update(|cx| {
            gpui_kit::init(cx);
            bind_keys(cx);
            theme::apply(&Settings::default(), cx);
        });
        let app = cx.new(|_| AlgoFun::new(Settings::default()));
        let window = cx.open_window(size(px(width), px(760.)), {
            let app = app.clone();
            move |window, cx| {
                let updater = cx.new(|cx| Updater::new(app.clone(), cx));
                MainView::new(app, updater, window, cx)
            }
        });
        (app, window)
    }

    fn frame(window: WindowHandle<MainView>, cx: &mut TestAppContext) {
        cx.run_until_parked();
        cx.update_window(window.into(), |_, window, cx| window.render_frame(cx)).unwrap();
    }

    fn open_id(window: WindowHandle<MainView>, cx: &mut TestAppContext) -> Option<&'static str> {
        window.read_with(cx, |m, _| m.current.map(|(_, entry)| entry.id)).unwrap()
    }

    #[gpui_kit::test]
    fn every_page_shows_in_every_look(cx: &mut TestAppContext) {
        let (app, window) = open_window(1360., cx);
        let seasons: Vec<_> = skins::all().iter().step_by(5).map(|s| s.mode()).collect();
        for (i, entry) in CATEGORIES.iter().flat_map(|c| c.entries()).enumerate() {
            app.update(cx, |app, cx| {
                app.update_look(
                    |s| {
                        s.theme = if i % 2 == 0 { ThemeMode::Dark } else { ThemeMode::Light };
                        s.season.mode = seasons[i / 4 % seasons.len()];
                    },
                    cx,
                )
            });
            window.update(cx, |m, window, cx| m.open(entry, window, cx)).unwrap();
            assert_eq!(open_id(window, cx), Some(entry.id));
            frame(window, cx);
            // The player goes to the end and back.
            for keys in ["end", "home", "right", "space"] {
                cx.simulate_keystrokes(window.into(), keys);
                frame(window, cx);
            }
        }
        window.update(cx, |m, window, cx| m.show_overview(window, cx)).unwrap();
        frame(window, cx);
        window.update(cx, |m, window, cx| m.open_appearance(window, cx)).unwrap();
        frame(window, cx);
        assert_eq!(app.read_with(cx, |app, _| app.settings.algorithm.clone()), None);
    }

    #[gpui_kit::test]
    fn the_keyboard_reaches_every_algorithm(cx: &mut TestAppContext) {
        let (_, window) = open_window(900., cx);
        frame(window, cx);
        cx.simulate_keystrokes(window.into(), "ctrl-1");
        frame(window, cx);
        assert_eq!(open_id(window, cx), Some("sort.bubble"));
        window.update(cx, |m, window, cx| m.list_focus.clone().focus(window, cx)).unwrap();
        cx.simulate_keystrokes(window.into(), "down");
        frame(window, cx);
        assert_eq!(open_id(window, cx), Some("sort.bubble-early"));
        cx.simulate_keystrokes(window.into(), "end down");
        assert_eq!(open_id(window, cx), CATEGORIES[0].entries().last().map(|e| e.id));
        frame(window, cx);
        window.read_with(cx, |m, _| assert!(m.list_scroll.offset().y < px(0.))).unwrap();

        // Each category remembers its algorithm.
        cx.simulate_keystrokes(window.into(), "ctrl-7");
        frame(window, cx);
        assert_eq!(open_id(window, cx).unwrap().split('.').next(), CATEGORIES[6].entries().next().unwrap().id.split('.').next());
        cx.simulate_keystrokes(window.into(), "ctrl-1");
        assert_eq!(open_id(window, cx), CATEGORIES[0].entries().last().map(|e| e.id));

        // There is no room for the explanation: it covers the page until Escape.
        cx.simulate_keystrokes(window.into(), "f1");
        frame(window, cx);
        window.read_with(cx, |m, _| assert!(m.guide_over)).unwrap();
        cx.simulate_keystrokes(window.into(), "escape");
        window.read_with(cx, |m, _| assert!(!m.guide_over)).unwrap();

        cx.simulate_keystrokes(window.into(), "ctrl-0");
        frame(window, cx);
        assert_eq!(open_id(window, cx), None);
        cx.simulate_keystrokes(window.into(), "ctrl-f");
        cx.simulate_input(window.into(), "dijkstra");
        frame(window, cx);
        window.read_with(cx, |m, _| assert_eq!(m.query, "dijkstra")).unwrap();
        cx.simulate_keystrokes(window.into(), "enter");
        frame(window, cx);
        assert_eq!(open_id(window, cx).map(|id| id.contains("dijkstra")), Some(true));
        window.read_with(cx, |m, _| assert!(m.query.is_empty())).unwrap();
    }

    #[gpui_kit::test]
    fn the_update_dialog_takes_the_keyboard_and_gives_it_back(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            bind_keys(cx);
            theme::apply(&Settings::default(), cx);
        });
        let (server, app, updater) = crate::updater::tests::updater("99.0.0", cx);
        let opened = cx.update(|cx| {
            let updater = updater.clone();
            // With the root element of the real window: it moves the focus on Tab.
            gpui_kit::open_window(WindowOptions::default(), cx, move |window, cx| cx.new(|cx| MainView::new(app, updater, window, cx)))
        });
        let (window, view) = cx.foreground_executor().block_test(opened).unwrap();
        let frame = |cx: &mut TestAppContext| {
            cx.run_until_parked();
            cx.update_window(window, |_, window, cx| window.render_frame(cx)).unwrap();
        };
        let check = |cx: &mut TestAppContext| {
            updater.update(cx, |u, cx| u.check(true, cx));
            frame(cx);
        };
        let press = |keys: &'static str, cx: &mut TestAppContext| {
            for key in keys.split(' ') {
                let keystroke = Keystroke::parse(key).unwrap();
                cx.simulate_keystrokes(window, key);
                // A focused control is clicked when the key comes up.
                cx.update_window(window, |_, window, cx| window.dispatch_event(gpui_kit::InputEvent::to_platform_input(KeyUpEvent { keystroke }), cx)).unwrap();
                frame(cx);
            }
        };
        let focused = |cx: &mut TestAppContext| cx.update_window(window, |_, window, cx| window.focused(cx)).unwrap();

        cx.update_window(window, |_, window, cx| view.update(cx, |m, cx| m.open_appearance(window, cx))).unwrap();
        frame(cx);
        press("tab", cx);
        let before = focused(cx);
        check(cx);
        let dialog = updater.read_with(cx, |u, _| u.dialog_focus().cloned());
        assert!(dialog.is_some());
        assert_eq!(focused(cx), dialog);

        // No shortcut of the main view works under it.
        press("enter ctrl-1 f1 ctrl-f", cx);
        assert_eq!(focused(cx), dialog);
        view.read_with(cx, |m, _| assert!(m.current.is_none() && m.appearance_open && !m.guide_over));

        press("escape", cx);
        updater.read_with(cx, |u, _| assert!(u.dialog().is_none()));
        view.read_with(cx, |m, _| assert!(m.appearance_open));
        assert_eq!(focused(cx), before);

        // Notes, 忽略此版本, 稍后, 下载, and round again.
        check(cx);
        press("tab tab tab tab", cx);
        let last = focused(cx);
        press("tab tab tab tab", cx);
        assert!(last != dialog && focused(cx) == last);
        press("enter", cx);
        assert_eq!(cx.opened_url(), Some(format!("{}pkg/algofun.zip", server.url)));
    }
}
