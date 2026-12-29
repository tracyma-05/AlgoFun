//! Sudoku to play, with the mouse or the keyboard.

use super::grid::{Grid, moved, pad, ring};
use super::paint::{Align, Pen};
use super::roles;
use super::stage::{Tone, note, stage, toolbar};
use super::{cells::tint, choice, icon_button, primary_button, text_button};
use crate::theme::Palette;
use algo_game::sudoku::{DEFAULT_LEVEL, Hint, LEVELS, Sudoku};
use algo_steps::Role as Mark;
use gpui_kit::prelude::*;
use gpui_kit::*;

const LARGEST_CELL: f32 = 100.;
const LARGEST_BOARD: f32 = 540.;

pub struct SudokuPage {
    game: Sudoku,
    level: usize,
    cursor: usize,
    /// Digits are written small.
    noting: bool,
    hint: Option<Hint>,
    grid: Grid,
    focus: FocusHandle,
}

impl SudokuPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let game = Sudoku::new(DEFAULT_LEVEL, super::fresh_seed());
        Self { cursor: game.cells() / 2, game, level: DEFAULT_LEVEL, noting: false, hint: None, grid: Grid::default(), focus: cx.focus_handle().tab_index(0).tab_stop(true) }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.focus.focus(window, cx);
    }

    fn act(&mut self, act: impl FnOnce(&mut Sudoku), cx: &mut Context<Self>) {
        act(&mut self.game);
        self.hint = None;
        cx.notify();
    }

    fn start(&mut self, level: usize, cx: &mut Context<Self>) {
        self.level = level;
        self.act(|game| *game = Sudoku::new(level, super::fresh_seed()), cx);
        self.cursor = self.cursor.min(self.game.cells() - 1);
    }

    /// The same digit again takes it away.
    fn write(&mut self, digit: u8, cx: &mut Context<Self>) {
        let (at, noting) = (self.cursor, self.noting);
        self.act(
            |game| match digit {
                _ if noting && digit > 0 => game.toggle_note(at, digit),
                _ if game.digit(at) == digit => game.set(at, 0),
                _ => game.set(at, digit),
            },
            cx,
        );
    }

    fn give_hint(&mut self, cx: &mut Context<Self>) {
        self.hint = self.game.hint();
        if let Some(hint) = &self.hint {
            self.cursor = hint.at;
            if let Some(digit) = hint.digit {
                self.game.set(hint.at, digit);
            }
        }
        cx.notify();
    }

    fn on_key(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if e.keystroke.modifiers.modified() {
            return;
        }
        let key = e.keystroke.key.as_str();
        match key {
            "backspace" | "delete" => self.write(0, cx),
            "m" => self.noting = !self.noting,
            "h" => self.give_hint(cx),
            "u" => self.act(Sudoku::undo, cx),
            "n" => self.start(self.level, cx),
            _ => {
                if let Some(to) = moved(self.cursor, key, self.game.side()) {
                    self.cursor = to;
                } else if let Ok(digit) = key.parse::<u8>()
                    && digit as usize <= self.game.side()
                {
                    self.write(digit, cx);
                } else {
                    return;
                }
            }
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, p: &Palette, window: &mut Window, cx: &mut App) {
        let (side, block) = (self.game.side(), self.game.block());
        self.grid = Grid::fit(bounds, side, side, LARGEST_CELL.min(LARGEST_BOARD / side as f32));
        let cell = self.grid.cell;
        let mut pen = Pen { window, cx };
        let fail = roles::color(Mark::Fail, p.dark);
        let chosen = self.game.digit(self.cursor);
        for at in 0..self.game.cells() {
            let (place, digit) = (self.grid.place(at), self.game.digit(at));
            let clashes = self.game.clashes(at);
            let is_near = at / side == self.cursor / side || at % side == self.cursor % side;
            let ground = match () {
                _ if clashes => tint(p.surface, fail, 0.2),
                _ if digit > 0 && digit == chosen => tint(p.surface, p.accent, 0.25),
                _ if is_near => p.surface_alt,
                _ => p.surface,
            };
            pen.window.paint_quad(quad(place, px(0.), ground, px(0.5), p.border_strong, BorderStyle::default()));
            if digit > 0 {
                let color = if self.game.is_given(at) { p.text } else if clashes { fail } else { roles::color(Mark::Low, p.dark) };
                pen.text(&digit.to_string(), cell * 0.55, color, place.center(), Align::Center, cell);
                continue;
            }
            for noted in (1..=side as u8).filter(|d| self.game.has_note(at, *d)) {
                let i = noted as usize - 1;
                let center = place.origin + point(px(cell * (i % block * 2 + 1) as f32 / (2 * block) as f32), px(cell * (i / block * 2 + 1) as f32 / (2 * block) as f32));
                pen.text(&noted.to_string(), cell * 0.24, p.muted, center, Align::Center, cell);
            }
        }
        let wide = px(cell * block as f32);
        for corner in (0..side).map(|b| (b / block * side + b % block) * block) {
            let place = Bounds::new(self.grid.place(corner).origin, size(wide, wide));
            pen.window.paint_quad(ring(place, 0., 1.5, p.text));
        }
        let color = if self.hint.is_some() { roles::color(Mark::Active, p.dark) } else { p.accent };
        pen.window.paint_quad(ring(self.grid.place(self.cursor), 2., 3., color));
    }

    fn here(&self) -> String {
        let at = self.cursor;
        match self.game.digit(at) {
            0 if self.game.notes(at) == 0 => "空格".to_string(),
            0 => format!("笔记 {}", (1..=self.game.side() as u8).filter(|d| self.game.has_note(at, *d)).map(|d| d.to_string()).collect::<Vec<_>>().join("、")),
            digit if self.game.is_given(at) => format!("{digit}，题目给出"),
            digit if self.game.clashes(at) => format!("{digit}，有冲突"),
            digit => digit.to_string(),
        }
    }
}

impl Render for SudokuPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let this = cx.entity();
        let levels = LEVELS.iter().enumerate().map(|(i, level)| (i, SharedString::from(level.name))).collect();
        let level = choice("level", "难度", levels, self.level, &p, move |level, _, cx| this.update(cx, |this, cx| this.start(level, cx)));
        let side = self.game.side();
        let controls = toolbar(&p)
            .child(level)
            .child(text_button("hint", "提示一步", &p).on_click(cx.listener(|this, _, _, cx| this.give_hint(cx))))
            .child(icon_button("undo", "icons/undo.svg", "撤销一步（U）", &p).when(!self.game.can_undo(), |b| b.opacity(0.4)).on_click(cx.listener(|this, _, _, cx| this.act(Sudoku::undo, cx))))
            .child(text_button("clear", "清空", &p).on_click(cx.listener(|this, _, _, cx| this.act(Sudoku::clear, cx))))
            .child(text_button("solve", "求解", &p).on_click(cx.listener(|this, _, _, cx| this.act(Sudoku::solve, cx))))
            .child(primary_button("new", "新的一局", &p).on_click(cx.listener(|this, _, _, cx| this.start(this.level, cx))));
        let digits = pad(&p)
            .children((1..=side as u8).map(|digit| {
                let is_done = self.game.count(digit) >= side;
                text_button(("digit", digit as usize), digit.to_string(), &p).when(is_done, |b| b.opacity(0.4)).on_click(cx.listener(move |this, _, _, cx| this.write(digit, cx)))
            }))
            .child(text_button("erase", "擦掉", &p).on_click(cx.listener(|this, _, _, cx| this.write(0, cx))))
            .child(
                text_button("noting", if self.noting { "笔记：开" } else { "笔记：关" }, &p)
                    .when(self.noting, |b| b.border_color(p.accent))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.noting = !this.noting;
                        cx.notify();
                    })),
            );
        let (tone, text) = match &self.hint {
            _ if self.game.is_solved() => (Tone::Done, "全部填对了".to_string()),
            Some(hint) if hint.digit.is_none() => (Tone::Problem, hint.why.clone()),
            Some(hint) => (Tone::Step, hint.why.clone()),
            None => (Tone::Step, format!("每行、每列、每宫都是 1–{side}。键盘：方向键移动，1–{side} 填写，退格擦掉，M 笔记，H 提示，U 撤销，N 新的一局")),
        };
        let about = format!("数独，第 {} 行第 {} 列，{}", self.cursor / side + 1, self.cursor % side + 1, self.here());
        let this = cx.weak_entity();
        let board = stage(&self.focus, about, &p, move |bounds, window, cx| {
            let _ = this.update(cx, |this, cx| this.paint(bounds, &p, window, cx));
        });
        let board = board.on_key_down(cx.listener(Self::on_key)).on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, e: &MouseDownEvent, window, cx| {
                this.focus.focus(window, cx);
                if let Some(at) = this.grid.at(e.position) {
                    this.cursor = at;
                    cx.notify();
                }
            }),
        );
        div().size_full().flex().flex_col().child(controls).child(board).child(digits).child(note(tone, text, format!("还剩 {} 格", self.game.blanks()), &p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` has a macro of the same name.
    use std::prelude::v1::test;

    #[gpui_kit::test]
    fn digits_and_notes_are_written_and_hints_finish_it(cx: &mut TestAppContext) {
        let page = cx.new(SudokuPage::new);
        page.update(cx, |page, cx| {
            page.cursor = (0..page.game.cells()).find(|at| !page.game.is_given(*at)).unwrap();
            let at = page.cursor;
            page.noting = true;
            page.write(3, cx);
            assert_eq!(page.here(), "笔记 3");
            page.noting = false;
            page.write(5, cx);
            assert_eq!(page.game.digit(at), 5);
            page.write(5, cx);
            assert_eq!(page.game.digit(at), 0);
            while !page.game.is_solved() {
                page.give_hint(cx);
                assert!(page.hint.as_ref().is_some_and(|h| h.at == page.cursor));
            }
            page.cursor = 80;
            page.start(0, cx);
            assert_eq!((page.game.side(), page.cursor), (4, 15), "the cursor stays on the small board");
        });
    }
}
