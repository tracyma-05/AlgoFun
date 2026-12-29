//! Go against the computer, which thinks and counts in the background.

use super::grid::{Grid, moved, ring};
use super::search::Search;
use super::stage::{Tone, note, stage, toolbar};
use super::{choice, icon_button, primary_button, roles, segments, stones, text_button};
use crate::theme::Palette;
use algo_game::go::{self, Count, DEFAULT_LEVEL, Go, KOMI, LEVELS, SIDES, Thought};
use algo_steps::Role as Mark;
use gpui_kit::prelude::*;
use gpui_kit::*;

const LARGEST_CELL: f32 = 60.;

pub struct GoPage {
    game: Go,
    /// The player has the white stones.
    is_second: bool,
    level: usize,
    search: Option<Search>,
    /// Behind the last move of the computer.
    thought: Option<Thought>,
    thought_shown: bool,
    /// Only after the end.
    count: Option<Count>,
    /// Why the last move was not allowed.
    problem: Option<&'static str>,
    cursor: usize,
    /// Only once the keyboard is used.
    cursor_shown: bool,
    grid: Grid,
    focus: FocusHandle,
}

impl GoPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let game = Go::new(SIDES[0]);
        Self {
            cursor: game.cells() / 2,
            game,
            is_second: false,
            level: DEFAULT_LEVEL,
            search: None,
            thought: None,
            thought_shown: false,
            count: None,
            problem: None,
            cursor_shown: false,
            grid: Grid::default(),
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.focus.focus(window, cx);
    }

    fn start(&mut self, side: usize, is_second: bool, cx: &mut Context<Self>) {
        self.is_second = is_second;
        self.game = Go::new(side);
        self.cursor = self.cursor.min(self.game.cells() - 1);
        self.touched(cx);
    }

    fn is_my_turn(&self) -> bool {
        self.game.turn() == usize::from(self.is_second)
    }

    /// The board changed: an older search is no longer of use. The computer may have to move, or to count.
    fn touched(&mut self, cx: &mut Context<Self>) {
        (self.search, self.thought, self.count, self.problem) = (None, None, None, None);
        let game = self.game.clone();
        if game.is_over() {
            let work = move |stop: &_| go::judge(&game, stop);
            self.search = Some(Search::start(cx, work, |this, count, _| (this.search, this.count) = (None, count)));
        } else if !self.is_my_turn() {
            let level = self.level;
            let work = move |stop: &_| go::think(&game, level, super::fresh_seed(), stop);
            self.search = Some(Search::start(cx, work, |this, thought: Option<Thought>, cx| {
                let Some(thought) = thought else { return this.search = None };
                let _ = this.game.play(thought.at);
                this.touched(cx);
                this.thought = Some(thought);
            }));
        }
        cx.notify();
    }

    /// `None` passes.
    fn play(&mut self, at: Option<usize>, cx: &mut Context<Self>) {
        if self.is_my_turn() && !self.game.is_over() {
            match self.game.play(at) {
                Ok(()) => self.touched(cx),
                Err(why) => self.problem = Some(why),
            }
            cx.notify();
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
            "enter" | "space" => self.play(Some(self.cursor), cx),
            "p" => self.play(None, cx),
            "u" | "backspace" => self.undo(cx),
            "n" => self.start(self.game.side(), self.is_second, cx),
            key => match moved(self.cursor, key, self.game.side()) {
                Some(to) => self.cursor = to,
                None => return,
            },
        }
        self.cursor_shown = true;
        cx.stop_propagation();
        cx.notify();
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, p: &Palette, window: &mut Window) {
        let side = self.game.side();
        self.grid = Grid::fit(bounds, side, side, LARGEST_CELL);
        let grid = self.grid;
        stones::board(&grid, side, &stars(side), p, window);
        if let Some(thought) = self.thought.as_ref().filter(|_| self.thought_shown) {
            thought.considered.iter().filter(|at| self.game.stone(**at).is_none()).for_each(|at| stones::thought(&grid, *at, p, window));
        }
        let dead = self.count.as_ref().map_or(&[][..], |count| &count.dead);
        for at in 0..self.game.cells() {
            if let Some(player) = self.game.stone(at) {
                stones::stone(&grid, at, player, dead.contains(&at), p, window);
            }
            let owner = self.count.as_ref().and_then(|count| count.owners[at]);
            if let Some(owner) = owner.filter(|_| self.game.stone(at).is_none() || dead.contains(&at)) {
                let ink = [roles::color(Mark::Black, false), roles::on(Mark::Black, false)][owner];
                let place = Bounds::centered_at(grid.place(at).center(), size(px(grid.cell * 0.32), px(grid.cell * 0.32)));
                window.paint_quad(quad(place, px(1.), ink, px(1.), p.muted, BorderStyle::default()));
            }
        }
        if let Some(Some(at)) = self.game.moves().last() {
            stones::last(&grid, *at, 1 - self.game.turn(), window);
        }
        if self.cursor_shown {
            window.paint_quad(ring(grid.place(self.cursor), 3., 2., p.text));
        }
    }

    fn message(&self) -> (Tone, String) {
        if let Some(why) = self.problem {
            return (Tone::Problem, why.into());
        }
        if let Some(count) = &self.count {
            let (lead, [black, white]) = (count.lead(), count.cells);
            let has_won = usize::from(lead < 0.) == usize::from(self.is_second);
            let result = format!("黑 {black} 子，白 {white} 子，黑贴 {} 子：{}胜 {} 子", KOMI / 2., if lead > 0. { "黑" } else { "白" }, lead.abs() / 2.);
            return (if has_won { Tone::Done } else { Tone::Problem }, format!("{result}，{}", if has_won { "你赢了！" } else { "电脑赢了" }));
        }
        if self.search.is_some() {
            return (Tone::Step, if self.game.is_over() { "正在数子……" } else { "电脑在想……" }.into());
        }
        if self.game.moves().last() == Some(&None) {
            return (Tone::Step, "电脑停一手：它认为没有要下的地方了。你也停一手就数子".into());
        }
        match self.thought.as_ref().filter(|t| self.thought_shown && t.games > 0) {
            Some(t) => (Tone::Step, format!("电脑随机试下了 {} 局，这一手赢了 {:.0}%；圆点是试得最多的走法", t.games, t.won * 100.)),
            None => (Tone::Step, "轮到你了，围住的地盘大的赢。键盘：方向键移动，空格落子，P 停一手，U 悔棋，N 新的一局".into()),
        }
    }
}

fn stars(side: usize) -> Vec<usize> {
    let lines: &[usize] = match side {
        9 => &[2, 6],
        13 => &[3, 9],
        _ => &[3, 9, 15],
    };
    let mut stars: Vec<usize> = lines.iter().flat_map(|row| lines.iter().map(move |column| row * side + column)).collect();
    if lines.len() == 2 {
        stars.push(side * side / 2);
    }
    stars
}

impl Render for GoPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let this = cx.entity();
        let side = self.game.side();
        let sizes = segments(SIDES.map(|side| (side, format!("{side} 路").into())), side, &p, {
            let this = this.clone();
            move |side, _, cx| this.update(cx, |this, cx| this.start(side, this.is_second, cx))
        });
        let sides = segments([(false, "我先下（黑）".into()), (true, "电脑先下".into())], self.is_second, &p, {
            let this = this.clone();
            move |second, _, cx| this.update(cx, |this, cx| this.start(this.game.side(), second, cx))
        });
        let levels = LEVELS.iter().enumerate().map(|(i, (name, _))| (i, SharedString::from(*name))).collect();
        // Holds from the next move of the computer on.
        let level = choice("level", "难度", levels, self.level, &p, move |level, _, cx| {
            this.update(cx, |this, cx| {
                this.level = level;
                cx.notify();
            })
        });
        let can_pass = self.is_my_turn() && !self.game.is_over();
        let controls = toolbar(&p)
            .child(sizes)
            .child(sides)
            .child(level)
            .child(text_button("pass", "停一手", &p).when(!can_pass, |b| b.opacity(0.4)).on_click(cx.listener(|this, _, _, cx| this.play(None, cx))))
            .child(text_button("thought", if self.thought_shown { "隐藏思考" } else { "显示思考" }, &p).on_click(cx.listener(|this, _, _, cx| {
                this.thought_shown = !this.thought_shown;
                cx.notify();
            })))
            .child(icon_button("undo", "icons/undo.svg", "悔棋（U）", &p).when(!self.can_undo(), |b| b.opacity(0.4)).on_click(cx.listener(|this, _, _, cx| this.undo(cx))))
            .child(primary_button("new", "新的一局", &p).on_click(cx.listener(|this, _, _, cx| this.start(this.game.side(), this.is_second, cx))));
        let (tone, text) = self.message();
        let name = |at: usize| format!("第 {} 行第 {} 列", at / side + 1, at % side + 1);
        let stone = self.game.stone(self.cursor).map_or("空", |player| ["黑子", "白子"][player]);
        let last = match self.game.moves().last() {
            Some(Some(at)) => format!("，最后一步在{}", name(*at)),
            Some(None) => "，最后一步是停一手".into(),
            None => String::new(),
        };
        let about = format!("围棋，{}，{stone}{last}", name(self.cursor));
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
                    this.play(Some(at), cx);
                }
            }),
        );
        let [black, white] = self.game.taken();
        let aside = format!("提子 黑 {black} 白 {white} · 第 {} 手", self.game.moves().len());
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
    fn the_computer_answers_and_the_end_is_counted(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        let page = cx.new(GoPage::new);
        page.update(cx, |page, cx| {
            page.play(Some(40), cx);
            page.play(Some(0), cx);
            assert_eq!(page.game.moves().len(), 1, "it is not the player's turn");
        });
        cx.run_until_parked();
        page.update(cx, |page, cx| {
            assert!(page.game.moves().len() == 2 && page.search.is_none() && page.thought.is_some());
            page.play(Some(40), cx);
            assert!(page.problem.is_some() && page.game.moves().len() == 2);
            page.undo(cx);
            assert!(page.game.moves().is_empty() && !page.can_undo() && page.problem.is_none());
            page.game = Go::from_moves(9, &[Some(40), None]).unwrap();
            page.play(None, cx);
            assert!(page.game.is_over());
        });
        cx.run_until_parked();
        page.update(cx, |page, cx| {
            assert_eq!(page.count.as_ref().map(|c| c.cells), Some([81, 0]));
            assert_eq!(page.message(), (Tone::Done, "黑 81 子，白 0 子，黑贴 3.75 子：黑胜 36.75 子，你赢了！".into()));
            page.start(19, true, cx);
        });
        cx.run_until_parked();
        let stop = page.update(cx, |page, cx| {
            assert!(page.game.moves().len() == 1 && page.is_my_turn() && page.count.is_none());
            page.play(Some(0), cx);
            let stop = page.search.as_ref().unwrap().flag();
            page.undo(cx);
            stop
        });
        assert!(stop.load(Ordering::Relaxed), "the search ends with its move");
    }

    #[test]
    fn stars_are_on_the_board() {
        assert_eq!(SIDES.map(|side| stars(side).len()), [5, 5, 9]);
        assert!(SIDES.iter().all(|side| stars(*side).contains(&(side * side / 2))));
    }
}
