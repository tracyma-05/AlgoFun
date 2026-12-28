//! Bulls and cows: the player guesses, or the computer does.

use super::grid::pad;
use super::paint::{Align, Pen};
use super::roles;
use super::stage::{Tone, note, stage, toolbar};
use super::{cells::tint, icon_button, primary_button, segments, text_button};
use crate::theme::Palette;
use algo_game::guess::{Answer, Code, Guessing, LENGTH, MAX_TURNS, State, count};
use algo_steps::Role as Mark;
use gpui_kit::prelude::*;
use gpui_kit::*;

const MARGIN: f32 = 16.;
const WIDTH: f32 = 560.;
const LARGEST_ROW: f32 = 48.;

pub struct GuessPage {
    game: Guessing,
    computer_guesses: bool,
    /// The digits of the next guess so far.
    typed: String,
    problem: Option<String>,
    focus: FocusHandle,
}

impl GuessPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self { game: Guessing::new(false, super::fresh_seed()), computer_guesses: false, typed: String::new(), problem: None, focus: cx.focus_handle().tab_index(0).tab_stop(true) }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.focus.focus(window, cx);
    }

    fn start(&mut self, computer_guesses: bool, cx: &mut Context<Self>) {
        self.computer_guesses = computer_guesses;
        self.game = Guessing::new(computer_guesses, super::fresh_seed());
        self.typed.clear();
        self.problem = None;
        cx.notify();
    }

    fn can_type(&self) -> bool {
        !self.computer_guesses && self.game.state() == State::Playing
    }

    fn write(&mut self, digit: char, cx: &mut Context<Self>) {
        self.problem = None;
        if self.can_type() && self.typed.len() < LENGTH && !self.typed.contains(digit) {
            self.typed.push(digit);
        }
        cx.notify();
    }

    fn erase(&mut self, cx: &mut Context<Self>) {
        self.problem = None;
        self.typed.pop();
        cx.notify();
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        if !self.can_type() {
            return;
        }
        match Code::parse(&self.typed) {
            Ok(code) => {
                self.game.guess(code);
                self.typed.clear();
                self.problem = None;
            }
            Err(why) => self.problem = Some(why),
        }
        cx.notify();
    }

    fn advise(&mut self, cx: &mut Context<Self>) {
        if self.can_type() {
            self.typed = self.game.best_guess().to_string();
            self.problem = None;
            cx.notify();
        }
    }

    fn answer(&mut self, answer: Answer, cx: &mut Context<Self>) {
        self.game.answer(answer);
        cx.notify();
    }

    fn undo(&mut self, cx: &mut Context<Self>) {
        self.game.undo();
        cx.notify();
    }

    fn on_key(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if e.keystroke.modifiers.modified() {
            return;
        }
        match e.keystroke.key.as_str() {
            "enter" => self.submit(cx),
            "backspace" if self.computer_guesses => self.undo(cx),
            "backspace" => self.erase(cx),
            "h" => self.advise(cx),
            "n" => self.start(self.computer_guesses, cx),
            key => match key.chars().next() {
                Some(digit) if key.len() == 1 && digit.is_ascii_digit() => self.write(digit, cx),
                _ => return,
            },
        }
        cx.stop_propagation();
    }

    /// One line per guess: its digits, the answer, and how much is left.
    fn paint(&self, bounds: Bounds<Pixels>, p: &Palette, window: &mut Window, cx: &mut App) {
        let [room, height] = [bounds.size.width, bounds.size.height].map(|s| f32::from(s) - 2. * MARGIN);
        let (width, row) = (room.min(WIDTH), (height / MAX_TURNS as f32).clamp(1., LARGEST_ROW));
        let origin = bounds.center() - point(px(width / 2.), px(row * MAX_TURNS as f32 / 2.));
        let (digit, text) = (row * 0.84, row * 0.36);
        let bar_left = 28. + LENGTH as f32 * row + row * 2.;
        let bar_width = (width - bar_left - row * 2.2).max(1.);
        let mut pen = Pen { window, cx };
        let next = self.game.next().map_or_else(|| self.typed.clone(), |code| code.to_string());
        for i in 0..MAX_TURNS {
            let turn = self.game.turns().get(i);
            let is_next = i == self.game.turns().len() && self.game.state() == State::Playing;
            let middle = origin.y + px(row * (i as f32 + 0.5));
            let at = |x: f32| point(origin.x + px(x), middle);
            pen.text(&(i + 1).to_string(), text, p.muted, at(20.), Align::Right, 20.);
            let shown = turn.map_or_else(|| if is_next { next.clone() } else { String::new() }, |t| t.guess.to_string());
            for place in 0..LENGTH {
                let cell = Bounds::centered_at(at(28. + row * (place as f32 + 0.5)), size(px(digit), px(digit)));
                let (ground, border) = match () {
                    _ if turn.is_some() => (tint(p.surface, p.text, 0.12), transparent_black()),
                    _ if is_next => (p.surface, p.accent),
                    _ => (p.surface, p.border),
                };
                pen.window.paint_quad(quad(cell, px(row * 0.12), ground, px(1.5), border, BorderStyle::default()));
                if let Some(c) = shown.get(place..=place) {
                    pen.text(c, row * 0.48, p.text, cell.center(), Align::Center, digit);
                }
            }
            let Some(turn) = turn else { continue };
            let color = if turn.answer.is_all() { roles::color(Mark::Path, p.dark) } else { p.text };
            pen.text(&turn.answer.to_string(), text * 1.15, color, at(28. + row * (LENGTH as f32 + 0.3)), Align::Left, row * 1.6);
            let share = (turn.left as f32).ln_1p() / (count() as f32).ln_1p();
            let bar = |width: f32| Bounds::new(at(bar_left) - point(px(0.), px(4.)), size(px(width), px(8.)));
            pen.window.paint_quad(fill(bar(bar_width), p.surface_alt).corner_radii(px(4.)));
            pen.window.paint_quad(fill(bar((bar_width * share).max(4.)), roles::color(Mark::Range, p.dark)).corner_radii(px(4.)));
            pen.text(&format!("剩 {} 种", turn.left), text, p.muted, at(width), Align::Right, row * 2.);
        }
    }

    fn message(&self) -> (Tone, String) {
        let turns = self.game.turns().len();
        let found = self.game.turns().last().map(|t| t.guess.to_string()).unwrap_or_default();
        match (self.game.state(), &self.problem) {
            (State::Won, _) if self.computer_guesses => (Tone::Done, format!("电脑用 {turns} 次猜到了 {found}")),
            (State::Won, _) => (Tone::Done, format!("猜对了，用了 {turns} 次")),
            (State::Lost, _) => (Tone::Problem, format!("{MAX_TURNS} 次用完了，答案是 {}", self.game.secret().map(|c| c.to_string()).unwrap_or_default())),
            (_, Some(why)) => (Tone::Problem, why.clone()),
            _ if self.computer_guesses => {
                let next = self.game.next().map(|c| c.to_string()).unwrap_or_default();
                (Tone::Step, format!("心里想四个不同的数字。电脑猜 {next}：数字和位置都对是 A，只有数字对是 B。没有你的回答，就是前面有一次答错了，可以撤销"))
            }
            _ => (Tone::Step, "猜四个不同的数字：数字和位置都对是 A，只有数字对是 B。键盘：数字输入，回车猜，H 建议，N 新的一局".to_string()),
        }
    }
}

impl Render for GuessPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let this = cx.entity();
        let sides = segments([(false, "我来猜".into()), (true, "电脑猜".into())], self.computer_guesses, &p, move |computer, _, cx| this.update(cx, |this, cx| this.start(computer, cx)));
        let help = if self.computer_guesses {
            icon_button("undo", "icons/undo.svg", "撤销上一个回答（退格）", &p).when(self.game.turns().is_empty(), |b| b.opacity(0.4)).on_click(cx.listener(|this, _, _, cx| this.undo(cx)))
        } else {
            text_button("advise", "建议猜法", &p).on_click(cx.listener(|this, _, _, cx| this.advise(cx)))
        };
        let controls = toolbar(&p).child(sides).child(help).child(primary_button("new", "新的一局", &p).on_click(cx.listener(|this, _, _, cx| this.start(this.computer_guesses, cx))));
        let buttons = if self.computer_guesses {
            pad(&p).min_h(px(47.)).children(self.game.answers().into_iter().enumerate().map(|(i, answer)| {
                text_button(("answer", i), answer.to_string(), &p).on_click(cx.listener(move |this, _, _, cx| this.answer(answer, cx)))
            }))
        } else {
            pad(&p)
                .children(('0'..='9').map(|digit| {
                    let is_used = self.typed.contains(digit);
                    text_button(("digit", digit as usize), digit.to_string(), &p).when(is_used, |b| b.opacity(0.4)).on_click(cx.listener(move |this, _, _, cx| this.write(digit, cx)))
                }))
                .child(text_button("erase", "删除", &p).on_click(cx.listener(|this, _, _, cx| this.erase(cx))))
                .child(primary_button("guess", "猜", &p).on_click(cx.listener(|this, _, _, cx| this.submit(cx))))
        };
        let (tone, text) = self.message();
        let turns: String = self.game.turns().iter().map(|t| format!("，{} 是 {}", t.guess, t.answer)).collect();
        let about = format!("猜数字{turns}，正在输入 {}", if self.typed.is_empty() { "空" } else { &self.typed });
        let this = cx.weak_entity();
        let board = stage(&self.focus, about, &p, move |bounds, window, cx| {
            let _ = this.update(cx, |this, cx| this.paint(bounds, &p, window, cx));
        });
        let board = board.on_key_down(cx.listener(Self::on_key)).on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| this.focus.focus(window, cx)));
        div().size_full().flex().flex_col().child(controls).child(board).child(buttons).child(note(tone, text, format!("还有 {} 种可能", self.game.left()), &p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` has a macro of the same name.
    use std::prelude::v1::test;

    #[gpui_kit::test]
    fn both_sides_guess(cx: &mut TestAppContext) {
        let page = cx.new(GuessPage::new);
        page.update(cx, |page, cx| {
            "11".chars().for_each(|c| page.write(c, cx));
            assert_eq!(page.typed, "1");
            page.submit(cx);
            assert!(page.problem.is_some() && page.game.turns().is_empty());
            while page.game.state() == State::Playing {
                page.advise(cx);
                page.submit(cx);
            }
            assert_eq!(page.message().0, Tone::Done);
            page.start(true, cx);
            while let Some(answer) = page.game.answers().last().copied() {
                page.answer(answer, cx);
            }
            assert_eq!(page.message().0, Tone::Done);
        });
    }
}
