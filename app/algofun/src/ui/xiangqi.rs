//! Chinese chess against the computer, which thinks in the background.

use super::grid::{Grid, disc, moved_on, ring};
use super::paint::{Align, Lines, Pen, Stroke};
use super::roles;
use super::search::Search;
use super::stage::{Tone, note, stage, toolbar};
use super::{cells::tint, choice, icon_button, primary_button, segments, text_button};
use crate::theme::Palette;
use algo_game::xiangqi::{self, BLACK, CELLS, COLUMNS, DEFAULT_LEVEL, LEVELS, Move, Piece, RED, ROWS, Thought, Xiangqi};
use algo_steps::Role as Mark;
use gpui_kit::prelude::*;
use gpui_kit::*;

const LARGEST_CELL: f32 = 66.;

pub struct XiangqiPage {
    game: Xiangqi,
    /// The player has the black pieces, which are then at the bottom.
    is_second: bool,
    level: usize,
    search: Option<Search>,
    /// Behind the last move of the computer.
    thought: Option<Thought>,
    thought_shown: bool,
    /// The piece that moves next.
    chosen: Option<usize>,
    cursor: usize,
    /// Only once the keyboard is used.
    cursor_shown: bool,
    grid: Grid,
    focus: FocusHandle,
}

impl XiangqiPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            game: Xiangqi::default(),
            is_second: false,
            level: DEFAULT_LEVEL,
            search: None,
            thought: None,
            thought_shown: false,
            chosen: None,
            cursor: CELLS - 1 - COLUMNS / 2,
            cursor_shown: false,
            grid: Grid::default(),
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.focus.focus(window, cx);
    }

    fn start(&mut self, is_second: bool, cx: &mut Context<Self>) {
        if is_second != self.is_second {
            self.cursor = CELLS - 1 - self.cursor;
        }
        self.is_second = is_second;
        self.game = Xiangqi::default();
        self.touched(cx);
    }

    fn me(&self) -> usize {
        if self.is_second { BLACK } else { RED }
    }

    fn is_my_turn(&self) -> bool {
        self.game.turn() == self.me()
    }

    /// Between a cell of the game and its place on the screen: the player's pieces are at the bottom.
    fn turned(&self, at: usize) -> usize {
        if self.is_second { CELLS - 1 - at } else { at }
    }

    /// The board changed: an older search is no longer of use, and the computer may have to move.
    fn touched(&mut self, cx: &mut Context<Self>) {
        (self.search, self.thought, self.chosen) = (None, None, None);
        if !self.is_my_turn() && self.game.outcome().is_none() {
            let (game, level) = (self.game.clone(), self.level);
            let work = move |stop: &_| xiangqi::think(&game, level, super::fresh_seed(), stop);
            self.search = Some(Search::start(cx, work, |this, thought: Option<Thought>, _| {
                this.search = None;
                if let Some(thought) = &thought {
                    this.game.play(thought.it);
                }
                this.thought = thought;
            }));
        }
        cx.notify();
    }

    /// Chooses an own piece, or moves the chosen one.
    fn press(&mut self, at: usize, cx: &mut Context<Self>) {
        if !self.is_my_turn() || self.game.outcome().is_some() {
            return;
        }
        if self.game.piece(at).is_some_and(|p| p.side() == self.me()) {
            self.chosen = Some(at).filter(|at| self.chosen != Some(*at));
        } else if let Some(from) = self.chosen
            && self.game.play(Move { from, to: at })
        {
            self.touched(cx);
        }
        cx.notify();
    }

    fn can_undo(&self) -> bool {
        self.game.count() > usize::from(self.is_second)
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
            "enter" | "space" => self.press(self.cursor, cx),
            "u" | "backspace" => self.undo(cx),
            "n" => self.start(self.is_second, cx),
            key => match moved_on(self.turned(self.cursor), key, ROWS, COLUMNS) {
                Some(to) => self.cursor = self.turned(to),
                None => return,
            },
        }
        self.cursor_shown = true;
        cx.stop_propagation();
        cx.notify();
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, p: &Palette, window: &mut Window, cx: &mut App) {
        self.grid = Grid::fit(bounds, ROWS, COLUMNS, LARGEST_CELL);
        let (grid, cell) = (self.grid, self.grid.cell);
        paint_board(&grid, p, window, cx);
        let place = |at: usize| grid.place(self.turned(at));
        let around = |at: usize| Bounds::centered_at(place(at).center(), size(px(cell * 0.94), px(cell * 0.94)));
        if let Some(Move { from, to }) = self.game.last() {
            [from, to].into_iter().for_each(|at| window.paint_quad(ring(around(at), 4., 2., roles::color(Mark::Active, p.dark))));
        }
        let mut pen = Pen { window, cx };
        for at in 0..CELLS {
            if let Some(piece) = self.game.piece(at) {
                paint_piece(piece, place(at).center(), cell, &mut pen);
            }
        }
        let accent = roles::color(Mark::Done, p.dark);
        if let Some(chosen) = self.chosen {
            window.paint_quad(ring(around(chosen), cell * 0.47, 3., accent));
            for it in self.game.legal().iter().filter(|it| it.from == chosen) {
                window.paint_quad(match self.game.piece(it.to) {
                    Some(_) => ring(around(it.to), cell * 0.47, 3., roles::color(Mark::Fail, p.dark)),
                    None => disc(place(it.to).center(), cell * 0.26, accent),
                });
            }
        }
        if self.cursor_shown {
            window.paint_quad(ring(place(self.cursor), 3., 2., p.text));
        }
    }

    fn message(&self) -> (Tone, String) {
        if let Some(outcome) = self.game.outcome() {
            return match outcome.winner {
                Some(winner) if winner == self.me() => (Tone::Done, format!("{}，你赢了！", outcome.why)),
                Some(_) => (Tone::Problem, format!("{}，电脑赢了，再来一局吧", outcome.why)),
                None => (Tone::Done, format!("{}，和棋", outcome.why)),
            };
        }
        if self.search.is_some() {
            return (Tone::Step, "电脑在想……".into());
        }
        if self.game.is_check() {
            return (Tone::Problem, "将军！先保护好你的将帅".into());
        }
        match self.thought.as_ref().filter(|_| self.thought_shown) {
            Some(t) => (Tone::Step, format!("电脑看了 {} 步、{} 个局面，剪掉 {} 个分支", t.depth, t.positions, t.pruned)),
            None => (Tone::Step, "轮到你了，点棋子，再点要去的地方。键盘：方向键移动，空格选子和落子，U 悔棋，N 新的一局".into()),
        }
    }
}

fn paint_board(grid: &Grid, p: &Palette, window: &mut Window, cx: &mut App) {
    let cell = grid.cell;
    let ground = Bounds::from_corners(grid.place(0).origin, grid.place(CELLS - 1).bottom_right());
    window.paint_quad(fill(ground, tint(p.surface, roles::color(Mark::Best, p.dark), 0.35)).corner_radii(px(6.)));
    let center = |row: usize, column: usize| grid.place(row * COLUMNS + column).center();
    let stroke = Stroke { color: p.muted, width: 1., dashed: false };
    let mut lines = Lines::default();
    for row in 0..ROWS {
        lines.add(stroke, &[center(row, 0), center(row, COLUMNS - 1)]);
    }
    // Only the outer lines cross the river.
    for column in 0..COLUMNS {
        if column % (COLUMNS - 1) == 0 {
            lines.add(stroke, &[center(0, column), center(ROWS - 1, column)]);
        } else {
            lines.add(stroke, &[center(0, column), center(ROWS / 2 - 1, column)]);
            lines.add(stroke, &[center(ROWS / 2, column), center(ROWS - 1, column)]);
        }
    }
    for top in [0, ROWS - 3] {
        lines.add(stroke, &[center(top, 3), center(top + 2, 5)]);
        lines.add(stroke, &[center(top, 5), center(top + 2, 3)]);
    }
    lines.paint(window);
    let mut pen = Pen { window, cx };
    for (text, column) in [("楚 河", 2), ("汉 界", 6)] {
        let river = center(ROWS / 2 - 1, column) + point(px(0.), px(cell / 2.));
        pen.text(text, cell * 0.42, p.muted, river, Align::Center, cell * 3.);
    }
}

/// Light in both looks, like the wooden ones: red and black are hard to tell apart on a dark ground.
fn paint_piece(piece: Piece, center: Point<Pixels>, cell: f32, pen: &mut Pen) {
    let ink = roles::color(if piece.side() == RED { Mark::Red } else { Mark::Black }, false);
    let around = |width: f32| Bounds::centered_at(center, size(px(cell * width), px(cell * width)));
    pen.window.paint_quad(quad(around(0.86), px(cell * 0.43), roles::on(Mark::Black, false), px(1.), ink, BorderStyle::default()));
    pen.window.paint_quad(ring(around(0.74), cell * 0.37, 1., ink));
    pen.text(piece.name(), cell * 0.48, ink, center, Align::Center, cell);
}

impl Render for XiangqiPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let this = cx.entity();
        let sides = segments([(false, "我先下（红）".into()), (true, "电脑先下".into())], self.is_second, &p, {
            let this = this.clone();
            move |second, _, cx| this.update(cx, |this, cx| this.start(second, cx))
        });
        let levels = LEVELS.iter().enumerate().map(|(i, level)| (i, SharedString::from(level.name))).collect();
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
        let name = |piece: Piece| format!("{}{}", if piece.side() == RED { "红" } else { "黑" }, piece.name());
        let shown = self.turned(self.cursor);
        let here = self.game.piece(self.cursor).map_or("空".to_string(), name);
        let can_go = self.chosen.is_some_and(|from| self.game.legal().contains(&Move { from, to: self.cursor }));
        let chosen = self.chosen.and_then(|at| self.game.piece(at)).map(|piece| format!("，选中了{}{}", name(piece), if can_go { "，可以走到这里" } else { "" })).unwrap_or_default();
        let last = self.game.last_name().map(|name| format!("，最后一步是{name}")).unwrap_or_default();
        let about = format!("象棋，第 {} 行第 {} 列，{here}{chosen}{last}", shown / COLUMNS + 1, shown % COLUMNS + 1);
        let this = cx.weak_entity();
        let board = stage(&self.focus, about, &p, move |bounds, window, cx| {
            let _ = this.update(cx, |this, cx| this.paint(bounds, &p, window, cx));
        });
        let board = board.on_key_down(cx.listener(Self::on_key)).on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, e: &MouseDownEvent, window, cx| {
                this.focus.focus(window, cx);
                this.cursor_shown = false;
                if let Some(at) = this.grid.at(e.position) {
                    this.cursor = this.turned(at);
                    this.press(this.cursor, cx);
                }
            }),
        );
        let last = self.game.last_name().map(|name| format!("{name} · ")).unwrap_or_default();
        let aside = format!("{last}第 {} 步", self.game.count());
        div().size_full().flex().flex_col().child(controls).child(board).child(note(tone, text, aside, &p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::Ordering;
    // `gpui_kit::*` has a macro of the same name.
    use std::prelude::v1::test;

    #[gpui_kit::test]
    fn pieces_are_chosen_and_moved_and_the_computer_answers(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        let page = cx.new(XiangqiPage::new);
        let (cannon, middle) = (7 * COLUMNS + 7, 7 * COLUMNS + 4);
        page.update(cx, |page, cx| {
            page.press(middle, cx);
            assert!(page.chosen.is_none() && page.game.count() == 0);
            page.press(cannon, cx);
            assert_eq!(page.chosen, Some(cannon));
            page.press(cannon, cx);
            assert_eq!(page.chosen, None, "pressed again, it is put back");
            page.press(cannon, cx);
            page.press(0, cx);
            assert_eq!(page.chosen, Some(cannon), "it cannot go there");
            page.press(middle, cx);
            assert_eq!((page.game.count(), page.game.last_name(), page.chosen), (1, Some("炮二平五"), None));
        });
        cx.run_until_parked();
        page.update(cx, |page, cx| {
            assert!(page.game.count() == 2 && page.search.is_none() && page.thought.is_some());
            page.undo(cx);
            assert!(page.game.count() == 0 && !page.can_undo());
            page.start(true, cx);
            assert_eq!(page.turned(0), CELLS - 1, "black sits at the bottom");
        });
        cx.run_until_parked();
        let stop = page.update(cx, |page, cx| {
            assert!(page.game.count() == 1 && page.is_my_turn() && !page.can_undo());
            let it = page.game.legal()[0];
            page.press(it.from, cx);
            page.press(it.to, cx);
            let stop = page.search.as_ref().unwrap().flag();
            page.undo(cx);
            stop
        });
        assert!(stop.load(Ordering::Relaxed), "the search ends with its move");
    }
}
