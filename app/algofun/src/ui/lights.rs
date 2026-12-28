//! Lights out, with the mouse or the keyboard.

use super::grid::{Grid, disc, moved, ring};
use super::roles;
use super::slider::{Amount, Range, labeled};
use super::stage::{Tone, note, stage, toolbar};
use super::{cells::tint, primary_button, text_button};
use crate::theme::Palette;
use algo_game::lights::{Lights, MAX_SIDE, MIN_SIDE};
use algo_steps::Role as Mark;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::time::Duration;

const LARGEST_LAMP: f32 = 76.;
const SIDES: Range = Range { min: MIN_SIDE as f64, max: MAX_SIDE as f64, step: 1. };
const PAUSE: Duration = Duration::from_millis(350);

pub struct LightsPage {
    game: Lights,
    /// What still has to be pressed.
    solution: Vec<usize>,
    hints: bool,
    /// Presses one lamp after the other.
    solving: Option<Task<()>>,
    cursor: usize,
    /// Only once the keyboard is used.
    cursor_shown: bool,
    grid: Grid,
    focus: FocusHandle,
}

impl LightsPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let game = Lights::new(5, super::fresh_seed());
        let solution = game.solution();
        Self { game, solution, hints: false, solving: None, cursor: 12, cursor_shown: false, grid: Grid::default(), focus: cx.focus_handle().tab_index(0).tab_stop(true) }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.focus.focus(window, cx);
    }

    fn start(&mut self, side: usize, cx: &mut Context<Self>) {
        self.game = Lights::new(side, super::fresh_seed());
        self.cursor = self.game.lamps() / 2;
        self.touched(cx);
    }

    fn touched(&mut self, cx: &mut Context<Self>) {
        self.solving = None;
        self.solution = self.game.solution();
        cx.notify();
    }

    fn press(&mut self, at: usize, cx: &mut Context<Self>) {
        self.game.press(at);
        self.touched(cx);
    }

    fn toggle_solving(&mut self, cx: &mut Context<Self>) {
        if self.solving.take().is_none() && !self.game.is_done() {
            self.solving = Some(cx.spawn(async move |this, cx| {
                loop {
                    let goes_on = this.update(cx, |this, cx| {
                        if let Some(at) = this.solution.first() {
                            this.game.press(*at);
                            this.solution.remove(0);
                        }
                        if this.game.is_done() {
                            this.solving = None;
                        }
                        cx.notify();
                        !this.game.is_done()
                    });
                    if !goes_on.unwrap_or(false) {
                        break;
                    }
                    cx.background_executor().timer(PAUSE).await;
                }
            }));
        }
        cx.notify();
    }

    fn on_key(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if e.keystroke.modifiers.modified() {
            return;
        }
        match e.keystroke.key.as_str() {
            "enter" | "space" => self.press(self.cursor, cx),
            "h" => self.hints = !self.hints,
            "n" => self.start(self.game.side, cx),
            key => match moved(self.cursor, key, self.game.side) {
                Some(to) => self.cursor = to,
                None => return,
            },
        }
        self.cursor_shown = true;
        cx.stop_propagation();
        cx.notify();
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, p: &Palette, window: &mut Window) {
        self.grid = Grid::fit(bounds, self.game.side, self.game.side, LARGEST_LAMP);
        let gap = px((self.grid.cell * 0.05).max(1.));
        for at in 0..self.game.lamps() {
            let place = self.grid.place(at).dilate(-gap);
            let is_lit = self.game.is_lit(at);
            let ground = if is_lit { roles::color(Mark::Best, p.dark) } else { tint(p.surface, p.text, 0.2) };
            let radius = self.grid.cell * 0.16;
            window.paint_quad(fill(place, ground).corner_radii(px(radius)));
            if self.hints && self.solution.contains(&at) {
                let color = if is_lit { roles::on(Mark::Best, p.dark) } else { p.text };
                window.paint_quad(disc(place.center(), self.grid.cell * 0.26, color));
            }
            if self.cursor_shown && self.cursor == at {
                window.paint_quad(ring(place, radius, 3., p.text));
            }
        }
    }
}

impl Render for LightsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let side = Amount { name: "边长", value: self.game.side as f64, range: SIDES };
        let side = labeled(side, 100., &p, window, cx, |this, side, _, cx| {
            if this.game.side != side as usize {
                this.start(side as usize, cx);
            }
        });
        let controls = toolbar(&p)
            .child(side)
            .child(text_button("hints", if self.hints { "隐藏提示" } else { "显示提示" }, &p).on_click(cx.listener(|this, _, _, cx| {
                this.hints = !this.hints;
                cx.notify();
            })))
            .child(text_button("solve", if self.solving.is_some() { "停下" } else { "自动完成" }, &p).on_click(cx.listener(|this, _, _, cx| this.toggle_solving(cx))))
            .child(text_button("again", "重来", &p).on_click(cx.listener(|this, _, _, cx| {
                this.game.restart();
                this.touched(cx);
            })))
            .child(primary_button("new", "新的一局", &p).on_click(cx.listener(|this, _, _, cx| this.start(this.game.side, cx))));
        let (tone, text) = if self.game.is_done() {
            (Tone::Done, format!("全部熄灭了，按了 {} 次", self.game.presses))
        } else if self.hints {
            (Tone::Step, "按下所有带圆点的灯，先后顺序没有关系".to_string())
        } else {
            (Tone::Step, "按一盏灯，它和上下左右一起变。键盘：方向键移动，空格按下，H 提示，N 新的一局".to_string())
        };
        let aside = format!("按了 {} 次 · 最少还要 {} 次", self.game.presses, self.solution.len());
        let (row, column) = (self.cursor / self.game.side + 1, self.cursor % self.game.side + 1);
        let hinted = if self.hints && self.solution.contains(&self.cursor) { "，要按" } else { "" };
        let about = format!("点灯，第 {row} 行第 {column} 列，{}{hinted}", if self.game.is_lit(self.cursor) { "亮" } else { "灭" });
        let this = cx.weak_entity();
        let board = stage(&self.focus, about, &p, move |bounds, window, cx| {
            let _ = this.update(cx, |this, _| this.paint(bounds, &p, window));
        });
        let board = board.on_key_down(cx.listener(Self::on_key)).on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, e: &MouseDownEvent, window, cx| {
                this.focus.focus(window, cx);
                this.cursor_shown = false;
                if let Some(at) = this.grid.at(e.position) {
                    this.cursor = at;
                    this.press(at, cx);
                }
            }),
        );
        div().size_full().flex().flex_col().child(controls).child(board).child(note(tone, text, aside, &p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` has a macro of the same name.
    use std::prelude::v1::test;

    #[gpui_kit::test]
    fn it_solves_itself_and_can_be_stopped(cx: &mut TestAppContext) {
        let page = cx.new(LightsPage::new);
        page.update(cx, |page, cx| {
            page.start(6, cx);
            page.toggle_solving(cx);
        });
        cx.run_until_parked();
        page.update(cx, |page, cx| {
            assert_eq!(page.game.presses, 1);
            page.toggle_solving(cx);
        });
        cx.executor().advance_clock(PAUSE * 3);
        cx.run_until_parked();
        page.update(cx, |page, cx| {
            assert_eq!(page.game.presses, 1);
            page.toggle_solving(cx);
        });
        for _ in 0..36 {
            cx.run_until_parked();
            cx.executor().advance_clock(PAUSE);
        }
        page.update(cx, |page, _| assert!(page.game.is_done() && page.solving.is_none() && page.solution.is_empty()));
    }
}
