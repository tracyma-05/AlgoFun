//! The game of life: cells are drawn with the mouse.

use super::roles;
use super::slider::{Amount, Range, labeled};
use super::stage::{Tone, note, stage, toolbar};
use super::{primary_button, text_button};
use crate::theme::Palette;
use algo_game::life::{Life, PATTERNS};
use algo_steps::Role as Mark;
use gpui_kit::component::Sizable;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::time::Duration;

const ROWS: usize = 64;
const COLUMNS: usize = 110;
const MARGIN: f32 = 12.;
const SPEEDS: Range = Range { min: 1., max: 60., step: 1. };

pub struct LifePage {
    life: Life,
    speed: f64,
    running: Option<Task<()>>,
    /// What the mouse draws while it is down: living cells or empty ones.
    drawing: Option<bool>,
    bounds: Bounds<Pixels>,
    focus: FocusHandle,
}

impl LifePage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut life = Life::new(ROWS, COLUMNS);
        life.place(&PATTERNS[PATTERNS.len() - 1]);
        Self { life, speed: 12., running: None, drawing: None, bounds: Bounds::default(), focus: cx.focus_handle().tab_index(0).tab_stop(true) }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.focus.focus(window, cx);
    }

    fn run(&mut self, cx: &mut Context<Self>) {
        let pause = Duration::from_secs_f64(1. / self.speed);
        self.running = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(pause).await;
                let went_on = this.update(cx, |this, cx| {
                    this.life.step();
                    cx.notify();
                });
                if went_on.is_err() {
                    break;
                }
            }
        }));
        cx.notify();
    }

    fn toggle(&mut self, cx: &mut Context<Self>) {
        if self.running.take().is_none() {
            self.run(cx);
        }
        cx.notify();
    }

    fn step(&mut self, cx: &mut Context<Self>) {
        self.running = None;
        self.life.step();
        cx.notify();
    }

    fn cell_size(&self) -> f32 {
        let [w, h] = [self.bounds.size.width, self.bounds.size.height].map(|s| f32::from(s) - 2. * MARGIN);
        (w / COLUMNS as f32).min(h / ROWS as f32).max(1.)
    }

    fn origin(&self) -> Point<Pixels> {
        let size = self.cell_size();
        self.bounds.center() - point(px(size * COLUMNS as f32 / 2.), px(size * ROWS as f32 / 2.))
    }

    fn cell_at(&self, at: Point<Pixels>) -> Option<(usize, usize)> {
        let from = at - self.origin();
        let [column, row] = [from.x, from.y].map(|d| (f32::from(d) / self.cell_size()).floor());
        (column >= 0. && row >= 0. && column < COLUMNS as f32 && row < ROWS as f32).then_some((row as usize, column as usize))
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, p: &Palette, window: &mut Window) {
        self.bounds = bounds;
        let (size, origin) = (self.cell_size(), self.origin());
        let field = Bounds::new(origin, gpui_kit::size(px(size * COLUMNS as f32), px(size * ROWS as f32)));
        window.paint_quad(quad(field, px(0.), p.surface_alt, px(1.), p.border, BorderStyle::default()));
        let color = roles::color(Mark::Done, p.dark);
        let gap = if size >= 6. { 1. } else { 0. };
        for (row, cells) in self.life.cells().chunks(COLUMNS).enumerate() {
            for (column, _) in cells.iter().enumerate().filter(|(_, alive)| **alive) {
                let corner = origin + point(px(column as f32 * size), px(row as f32 * size));
                window.paint_quad(fill(Bounds::new(corner, gpui_kit::size(px(size - gap), px(size - gap))), color));
            }
        }
    }
}

impl Render for LifePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let running = self.running.is_some();
        let this = cx.entity();
        let patterns = Button::new("patterns").small().outline().dropdown_caret(true).label("图案").dropdown_menu(move |menu, _, _| {
            PATTERNS.iter().fold(menu, |menu, pattern| {
                let this = this.clone();
                menu.item(PopupMenuItem::new(pattern.label).on_click(move |_, _, cx| {
                    this.update(cx, |this, cx| {
                        this.life.place(pattern);
                        cx.notify();
                    })
                }))
            })
        });
        let speed = Amount { name: "每秒代数", value: self.speed, range: SPEEDS };
        let speed = labeled(speed, 120., &p, window, cx, |this, speed, _, cx| {
            this.speed = speed;
            if this.running.is_some() {
                this.run(cx);
            }
            cx.notify();
        });
        let controls = toolbar(&p)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(primary_button("run", if running { "暂停" } else { "开始" }, &p).on_click(cx.listener(|this, _, _, cx| this.toggle(cx))))
                    .child(text_button("step", "下一代", &p).on_click(cx.listener(|this, _, _, cx| this.step(cx)))),
            )
            .child(speed)
            .child(patterns)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(text_button("random", "随机", &p).on_click(cx.listener(|this, _, _, cx| {
                        this.life.scatter(0.28, super::fresh_seed());
                        cx.notify();
                    })))
                    .child(text_button("clear", "清空", &p).on_click(cx.listener(|this, _, _, cx| {
                        this.running = None;
                        this.life.clear();
                        cx.notify();
                    }))),
            );
        let weak = cx.weak_entity();
        let field = stage(&self.focus, "生命游戏。空格开始或暂停，右方向键走一代，鼠标可以画细胞", &p, move |bounds, window, cx| {
            let _ = weak.update(cx, |this, _| this.paint(bounds, &p, window));
        });
        let field = field
            .cursor(CursorStyle::Crosshair)
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                match e.keystroke.key.as_str() {
                    _ if e.keystroke.modifiers.modified() => return,
                    "space" => this.toggle(cx),
                    "right" => this.step(cx),
                    _ => return,
                }
                cx.stop_propagation();
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &MouseDownEvent, window, cx| {
                    this.focus.focus(window, cx);
                    let Some((row, column)) = this.cell_at(e.position) else { return };
                    let alive = !this.life.cells()[row * COLUMNS + column];
                    this.drawing = Some(alive);
                    this.life.set(row, column, alive);
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| {
                let Some(alive) = this.drawing else { return };
                if e.pressed_button != Some(MouseButton::Left) {
                    // Released outside the window.
                    this.drawing = None;
                } else if let Some((row, column)) = this.cell_at(e.position) {
                    this.life.set(row, column, alive);
                    cx.notify();
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, _| this.drawing = None));
        let aside = format!("第 {} 代 · {} 个活细胞", self.life.generation, self.life.count());
        div().size_full().flex().flex_col().child(controls).child(field).child(note(Tone::Step, "按住鼠标画出或擦掉细胞；上下左右的边缘是相连的", aside, &p))
    }
}
