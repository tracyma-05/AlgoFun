//! Five in a row against the computer, which thinks in the background.

use super::grid::{Grid, disc, moved, ring};
use super::roles;
use super::stage::{Tone, note, stage, toolbar};
use super::{cells::tint, choice, icon_button, primary_button, segments, text_button};
use crate::theme::Palette;
use algo_game::gomoku::{self, CELLS, Gomoku, LEVELS, SIDE, Thought};
use algo_steps::Role as Mark;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

const LARGEST_CELL: f32 = 46.;
const STARS: [usize; 5] = [3 * SIDE + 3, 3 * SIDE + 11, 7 * SIDE + 7, 11 * SIDE + 3, 11 * SIDE + 11];

/// Stops when it is dropped.
struct Search {
    stop: Arc<AtomicBool>,
    _task: Task<()>,
}

impl Drop for Search {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

pub struct GomokuPage {
    game: Gomoku,
    /// The player has the white stones.
    is_second: bool,
    level: usize,
    search: Option<Search>,
    /// Behind the last move of the computer.
    thought: Option<Thought>,
    thought_shown: bool,
    cursor: usize,
    /// Only once the keyboard is used.
    cursor_shown: bool,
    grid: Grid,
    focus: FocusHandle,
}

impl GomokuPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            game: Gomoku::default(),
            is_second: false,
            level: 1,
            search: None,
            thought: None,
            thought_shown: false,
            cursor: CELLS / 2,
            cursor_shown: false,
            grid: Grid::default(),
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.focus.focus(window, cx);
    }

    fn start(&mut self, is_second: bool, cx: &mut Context<Self>) {
        self.is_second = is_second;
        self.game = Gomoku::default();
        self.touched(cx);
    }

    fn is_my_turn(&self) -> bool {
        self.game.moves().len() % 2 == usize::from(self.is_second)
    }

    /// The board changed: an older search is no longer of use, and the computer may have to move.
    fn touched(&mut self, cx: &mut Context<Self>) {
        self.search = None;
        self.thought = None;
        if !self.is_my_turn() && !self.game.is_over() {
            let (game, level, stop) = (self.game.clone(), self.level, Arc::new(AtomicBool::new(false)));
            let flag = stop.clone();
            let work = cx.background_spawn(async move { gomoku::think(&game, level, super::fresh_seed(), &flag) });
            let task = cx.spawn(async move |this, cx| {
                let thought = work.await;
                let _ = this.update(cx, |this, cx| {
                    this.search = None;
                    if let Some(thought) = &thought {
                        this.game.play(thought.at);
                    }
                    this.thought = thought;
                    cx.notify();
                });
            });
            self.search = Some(Search { stop, _task: task });
        }
        cx.notify();
    }

    fn play(&mut self, at: usize, cx: &mut Context<Self>) {
        if self.is_my_turn() && self.game.play(at) {
            self.touched(cx);
        }
    }

    fn can_undo(&self) -> bool {
        self.game.moves().len() > usize::from(self.is_second)
    }

    /// Back to before the player's last move.
    fn undo(&mut self, cx: &mut Context<Self>) {
        if self.can_undo() {
            self.game.undo();
            if !self.is_my_turn() {
                self.game.undo();
            }
            self.touched(cx);
        }
    }

    fn on_key(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if e.keystroke.modifiers.modified() {
            return;
        }
        match e.keystroke.key.as_str() {
            "enter" | "space" => self.play(self.cursor, cx),
            "u" | "backspace" => self.undo(cx),
            "n" => self.start(self.is_second, cx),
            key => match moved(self.cursor, key, SIDE) {
                Some(to) => self.cursor = to,
                None => return,
            },
        }
        self.cursor_shown = true;
        cx.stop_propagation();
        cx.notify();
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, p: &Palette, window: &mut Window) {
        self.grid = Grid::fit(bounds, SIDE, SIDE, LARGEST_CELL);
        let (grid, cell) = (self.grid, self.grid.cell);
        let center = |at: usize| grid.place(at).center();
        let board = Bounds::from_corners(grid.place(0).origin, grid.place(CELLS - 1).bottom_right());
        window.paint_quad(fill(board, tint(p.surface, roles::color(Mark::Best, p.dark), 0.35)).corner_radii(px(6.)));
        let length = px(cell * (SIDE - 1) as f32);
        for i in 0..SIDE {
            window.paint_quad(fill(Bounds::new(center(i * SIDE), size(length, px(1.))), p.muted));
            window.paint_quad(fill(Bounds::new(center(i), size(px(1.), length)), p.muted));
        }
        STARS.iter().for_each(|at| window.paint_quad(disc(center(*at), (cell * 0.16).max(3.), p.muted)));
        if let Some(thought) = self.thought.as_ref().filter(|_| self.thought_shown) {
            thought.considered.iter().filter(|at| **at != thought.at).for_each(|at| window.paint_quad(disc(center(*at), cell * 0.32, roles::color(Mark::Range, p.dark))));
        }
        let ink = [roles::color(Mark::Black, false), roles::on(Mark::Black, false)];
        for (i, at) in self.game.moves().iter().enumerate() {
            let place = Bounds::centered_at(center(*at), size(px(cell * 0.86), px(cell * 0.86)));
            window.paint_quad(quad(place, px(cell * 0.43), ink[i % 2], px(1.), p.muted, BorderStyle::default()));
            if self.game.line().contains(at) {
                window.paint_quad(ring(place, cell * 0.43, (cell * 0.1).max(2.), roles::color(Mark::Done, p.dark)));
            }
            if i + 1 == self.game.moves().len() {
                window.paint_quad(disc(center(*at), cell * 0.24, roles::color(Mark::Active, i % 2 == 0)));
            }
        }
        if self.cursor_shown {
            window.paint_quad(ring(grid.place(self.cursor), 3., 2., p.text));
        }
    }

    fn message(&self) -> (Tone, String) {
        if !self.game.line().is_empty() {
            // Whoever would be next has lost.
            return if self.is_my_turn() { (Tone::Problem, "电脑连成了五个，再来一局吧".into()) } else { (Tone::Done, "你赢了！".into()) };
        }
        if self.game.is_over() {
            return (Tone::Done, "棋盘下满了，平局".into());
        }
        if self.search.is_some() {
            return (Tone::Step, "电脑在想……".into());
        }
        match self.thought.as_ref().filter(|t| self.thought_shown && t.positions > 0) {
            Some(t) => (Tone::Step, format!("电脑看了 {} 步、{} 个局面，剪掉 {} 个分支；圆点是比较过的走法", t.depth, t.positions, t.pruned)),
            None => (Tone::Step, "轮到你了，先连成五个的赢。键盘：方向键移动，空格落子，U 悔棋，N 新的一局".into()),
        }
    }
}

impl Render for GomokuPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let this = cx.entity();
        let sides = segments([(false, "我先下（黑）".into()), (true, "电脑先下".into())], self.is_second, &p, {
            let this = this.clone();
            move |second, _, cx| this.update(cx, |this, cx| this.start(second, cx))
        });
        let levels = LEVELS.iter().enumerate().map(|(i, (name, _))| (i, SharedString::from(*name))).collect();
        // Holds from the next move of the computer on.
        let level = choice("level", "难度", levels, self.level, &p, move |level, _, cx| {
            this.update(cx, |this, cx| {
                this.level = level;
                cx.notify();
            })
        });
        let controls = toolbar(&p)
            .child(sides)
            .child(level)
            .child(text_button("thought", if self.thought_shown { "隐藏思考" } else { "显示思考" }, &p).on_click(cx.listener(|this, _, _, cx| {
                this.thought_shown = !this.thought_shown;
                cx.notify();
            })))
            .child(icon_button("undo", "icons/undo.svg", "悔棋（U）", &p).when(!self.can_undo(), |b| b.opacity(0.4)).on_click(cx.listener(|this, _, _, cx| this.undo(cx))))
            .child(primary_button("new", "新的一局", &p).on_click(cx.listener(|this, _, _, cx| this.start(this.is_second, cx))));
        let (tone, text) = self.message();
        let stone = match self.game.moves().iter().position(|at| *at == self.cursor) {
            Some(i) if i % 2 == 0 => "黑子",
            Some(_) => "白子",
            None => "空",
        };
        let last = self.game.moves().last().map(|at| format!("，最后一步在第 {} 行第 {} 列", at / SIDE + 1, at % SIDE + 1)).unwrap_or_default();
        let about = format!("五子棋，第 {} 行第 {} 列，{stone}{last}", self.cursor / SIDE + 1, self.cursor % SIDE + 1);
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
                    this.play(at, cx);
                }
            }),
        );
        div().size_full().flex().flex_col().child(controls).child(board).child(note(tone, text, format!("第 {} 手", self.game.moves().len()), &p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` has a macro of the same name.
    use std::prelude::v1::test;

    #[gpui_kit::test]
    fn the_computer_answers_and_moves_are_taken_back(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        let page = cx.new(GomokuPage::new);
        page.update(cx, |page, cx| {
            page.play(CELLS / 2, cx);
            page.play(0, cx);
            assert_eq!(page.game.moves().len(), 1, "it is not the player's turn");
        });
        cx.run_until_parked();
        page.update(cx, |page, cx| {
            assert!(page.game.moves().len() == 2 && page.search.is_none() && page.thought.is_some());
            page.undo(cx);
            assert!(page.game.moves().is_empty() && !page.can_undo());
            page.start(true, cx);
        });
        cx.run_until_parked();
        let stop = page.update(cx, |page, cx| {
            assert!(page.game.moves().len() == 1 && page.is_my_turn() && !page.can_undo());
            page.play(0, cx);
            let stop = page.search.as_ref().unwrap().stop.clone();
            page.undo(cx);
            stop
        });
        assert!(stop.load(Ordering::Relaxed), "the search ends with its move");
        cx.run_until_parked();
        page.update(cx, |page, _| assert_eq!(page.game.moves().len(), 1));
    }
}
