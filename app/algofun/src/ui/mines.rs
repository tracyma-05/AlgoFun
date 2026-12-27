//! Minesweeper, with the mouse or the keyboard.

use super::paint::{Align, Pen};
use super::roles;
use super::slider::{Amount, Range, labeled};
use super::stage::{Tone, note, stage, toolbar};
use super::{cells::tint, choice, primary_button};
use crate::theme::Palette;
use algo_game::mines::{Cover, Field, MAX_SIDE, MIN_SIDE, Mines, State};
use algo_steps::Role as Mark;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::time::Duration;

const MARGIN: f32 = 16.;
const LARGEST_FIELD: f32 = 40.;
const SIDES: Range = Range { min: MIN_SIDE as f64, max: MAX_SIDE as f64, step: 1. };

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Level {
    Easy,
    Middle,
    Hard,
    Own,
}

const LEVELS: [(Level, &str, [usize; 3]); 3] = [(Level::Easy, "初级", [9, 9, 10]), (Level::Middle, "中级", [16, 16, 40]), (Level::Hard, "高级", [16, 30, 99])];

pub struct MinesPage {
    game: Mines,
    level: Level,
    /// Rows, columns and mines of the next game.
    wanted: [usize; 3],
    /// The field the keyboard is at. Shown once it is used.
    cursor: usize,
    cursor_shown: bool,
    seconds: u32,
    clock: Option<Task<()>>,
    bounds: Bounds<Pixels>,
    focus: FocusHandle,
}

impl MinesPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let wanted = LEVELS[0].2;
        let game = Mines::new(wanted[0], wanted[1], wanted[2], super::fresh_seed());
        Self { game, level: Level::Easy, wanted, cursor: 0, cursor_shown: false, seconds: 0, clock: None, bounds: Bounds::default(), focus: cx.focus_handle().tab_index(0).tab_stop(true) }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.focus.focus(window, cx);
    }

    fn restart(&mut self, cx: &mut Context<Self>) {
        let [rows, columns, mines] = self.wanted;
        self.game = Mines::new(rows, columns, mines, super::fresh_seed());
        self.cursor = rows / 2 * columns + columns / 2;
        (self.seconds, self.clock) = (0, None);
        cx.notify();
    }

    fn field_size(&self) -> f32 {
        let [w, h] = [self.bounds.size.width, self.bounds.size.height].map(|s| f32::from(s) - 2. * MARGIN);
        (w / self.game.columns as f32).min(h / self.game.rows as f32).clamp(1., LARGEST_FIELD)
    }

    fn origin(&self) -> Point<Pixels> {
        let size = self.field_size();
        self.bounds.center() - point(px(size * self.game.columns as f32 / 2.), px(size * self.game.rows as f32 / 2.))
    }

    fn field_at(&self, at: Point<Pixels>) -> Option<usize> {
        let from = at - self.origin();
        let size = self.field_size();
        let [column, row] = [from.x, from.y].map(|d| (f32::from(d) / size).floor());
        (column >= 0. && row >= 0. && (column as usize) < self.game.columns && (row as usize) < self.game.rows).then(|| row as usize * self.game.columns + column as usize)
    }

    fn open(&mut self, at: usize, cx: &mut Context<Self>) {
        if self.game.fields()[at].cover == Cover::Open { self.game.open_around(at) } else { self.game.open(at) }
        if self.game.state() != State::Playing {
            self.clock = None;
        } else if self.game.has_started() && self.clock.is_none() {
            self.clock = Some(cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(Duration::from_secs(1)).await;
                    let went_on = this.update(cx, |this, cx| {
                        this.seconds += 1;
                        cx.notify();
                    });
                    if went_on.is_err() {
                        break;
                    }
                }
            }));
        }
        cx.notify();
    }

    fn on_key(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if e.keystroke.modifiers.modified() {
            return;
        }
        let (columns, last) = (self.game.columns, self.game.fields().len() - 1);
        match e.keystroke.key.as_str() {
            "left" if self.cursor % columns > 0 => self.cursor -= 1,
            "right" if self.cursor % columns + 1 < columns => self.cursor += 1,
            "up" if self.cursor >= columns => self.cursor -= columns,
            "down" if self.cursor + columns <= last => self.cursor += columns,
            "left" | "right" | "up" | "down" => {}
            "enter" | "space" => self.open(self.cursor, cx),
            "f" => self.game.toggle_flag(self.cursor),
            "n" => self.restart(cx),
            _ => return,
        }
        self.cursor_shown = true;
        cx.stop_propagation();
        cx.notify();
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, p: &Palette, window: &mut Window, cx: &mut App) {
        self.bounds = bounds;
        let (size, origin) = (self.field_size(), self.origin());
        let is_over = self.game.state() != State::Playing;
        let mut pen = Pen { window, cx };
        for (i, field) in self.game.fields().iter().enumerate() {
            let (row, column) = (i / self.game.columns, i % self.game.columns);
            let corner = origin + point(px(column as f32 * size), px(row as f32 * size));
            let place = Bounds::new(corner, gpui_kit::size(px(size - 1.5), px(size - 1.5)));
            let is_hit = self.game.state() == State::Lost(i);
            let ground = match field.cover {
                _ if is_hit => roles::color(Mark::Fail, p.dark),
                Cover::Open => p.surface_alt,
                _ => tint(p.surface, p.text, 0.2),
            };
            pen.window.paint_quad(fill(place, ground).corner_radii(px((size * 0.12).min(4.))));
            paint_content(field, is_hit, is_over, place, size, p, &mut pen);
            if self.cursor_shown && self.cursor == i {
                pen.window.paint_quad(quad(place, px(3.), transparent_black(), px(2.), p.text, BorderStyle::default()));
            }
        }
    }
}

fn paint_content(field: &Field, is_hit: bool, is_over: bool, place: Bounds<Pixels>, size: f32, p: &Palette, pen: &mut Pen) {
    let picture = |name: &'static str, color: Hsla, pen: &mut Pen| {
        let place = Bounds::centered_at(place.center(), gpui_kit::size(px(size * 0.58), px(size * 0.58)));
        let _ = pen.window.paint_svg(place, SharedString::new_static(name), None, TransformationMatrix::unit(), color, pen.cx);
    };
    match field.cover {
        Cover::Flagged if is_over && !field.mine => picture("icons/x.svg", roles::color(Mark::Fail, p.dark), pen),
        Cover::Flagged => picture("icons/flag.svg", roles::color(Mark::Fail, p.dark), pen),
        Cover::Closed if is_over && field.mine => picture("icons/bomb.svg", if is_hit { roles::on(Mark::Fail, p.dark) } else { p.text }, pen),
        Cover::Open if field.near > 0 => {
            let color = match field.near {
                1 => roles::color(Mark::Low, p.dark),
                2 => roles::color(Mark::Path, p.dark),
                3 => roles::color(Mark::Fail, p.dark),
                4 => roles::color(Mark::Pivot, p.dark),
                5 => roles::color(Mark::Active, p.dark),
                6 => roles::color(Mark::Other, p.dark),
                _ => p.text,
            };
            pen.text(&field.near.to_string(), size * 0.55, color, place.center(), Align::Center, size);
        }
        _ => {}
    }
}

impl Render for MinesPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let this = cx.entity();
        let levels = LEVELS.iter().map(|(level, label, _)| (*level, SharedString::from(*label))).chain([(Level::Own, "自定义".into())]).collect();
        let level = choice("level", "难度", levels, self.level, &p, move |level, _, cx| {
            this.update(cx, |this, cx| {
                this.level = level;
                if let Some((_, _, wanted)) = LEVELS.iter().find(|l| l.0 == level) {
                    this.wanted = *wanted;
                }
                this.restart(cx);
            })
        });
        let mut controls = toolbar(&p).child(level);
        if self.level == Level::Own {
            let mines = Range::new(1., (self.wanted[0] * self.wanted[1] - 9) as f64, 1.);
            for (i, (name, range)) in [("行", SIDES), ("列", SIDES), ("地雷", mines)].into_iter().enumerate() {
                let amount = Amount { name, value: self.wanted[i] as f64, range };
                controls = controls.child(labeled(amount, 90., &p, window, cx, move |this, value, _, cx| {
                    if this.wanted[i] != value as usize {
                        this.wanted[i] = value as usize;
                        this.wanted[2] = this.wanted[2].min(this.wanted[0] * this.wanted[1] - 9);
                        this.restart(cx);
                    }
                }));
            }
        }
        let controls = controls.child(primary_button("restart", "新的一局", &p).on_click(cx.listener(|this, _, _, cx| this.restart(cx))));
        let left = self.game.mines as i64 - self.game.flags() as i64;
        let (tone, text) = match self.game.state() {
            State::Playing => (Tone::Step, "左键打开，右键插旗；点已打开的数字，旗子够了就打开周围。键盘：方向键移动，空格打开，F 插旗，N 重来".to_string()),
            State::Won => (Tone::Done, format!("全部找出来了，用了 {} 秒", self.seconds)),
            State::Lost(_) => (Tone::Problem, "踩到地雷了".to_string()),
        };
        let (row, column) = (self.cursor / self.game.columns, self.cursor % self.game.columns);
        let field = self.game.fields()[self.cursor];
        let here = match field.cover {
            Cover::Closed => "未打开".to_string(),
            Cover::Flagged => "已插旗".to_string(),
            Cover::Open => format!("周围 {} 个雷", field.near),
        };
        let this = cx.weak_entity();
        let board = stage(&self.focus, format!("扫雷，第 {} 行第 {} 列，{here}", row + 1, column + 1), &p, move |bounds, window, cx| {
            let _ = this.update(cx, |this, cx| this.paint(bounds, &p, window, cx));
        });
        let board = board
            .on_key_down(cx.listener(Self::on_key))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &MouseDownEvent, window, cx| {
                    this.focus.focus(window, cx);
                    this.cursor_shown = false;
                    if let Some(at) = this.field_at(e.position) {
                        this.cursor = at;
                        this.open(at, cx);
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, e: &MouseDownEvent, _, cx| {
                    if let Some(at) = this.field_at(e.position) {
                        this.cursor = at;
                        this.game.toggle_flag(at);
                        cx.notify();
                    }
                }),
            );
        div().size_full().flex().flex_col().child(controls).child(board).child(note(tone, text, format!("剩余 {left} · {} 秒", self.seconds), &p))
    }
}
