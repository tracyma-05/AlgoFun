//! The calendar puzzle: pieces go from the tray to the board with the mouse or the keyboard.

use super::cells::tint;
use super::paint::{Align, Lines, Pen, Stroke};
use super::roles;
use super::stage::{Tone, note, stage, toolbar};
use super::{choice, icon_button, primary_button, segments, text_button};
use crate::theme::Palette;
use algo_game::calendar::{self, Date, Form, Kind, Placed, Puzzle, SIDE};
use algo_steps::Role as Mark;
use chrono::Datelike;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

const MARGIN: f32 = 20.;
const LARGEST_CELL: f32 = 64.;
const LONGEST_PIECE: usize = 4;
/// Hardly anyone looks through more.
const MAX_SOLUTIONS: usize = 2000;
const COLORS: [Mark; 10] = [Mark::Range, Mark::Active, Mark::Done, Mark::Pivot, Mark::Best, Mark::Other, Mark::High, Mark::Low, Mark::Fail, Mark::Plain];
const WEEKDAYS: [&str; 7] = ["日", "一", "二", "三", "四", "五", "六"];

/// A piece in the hand.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Held {
    piece: usize,
    /// The cell of the piece that is held.
    grip: (usize, usize),
    /// With the button down; it is let go where the button comes up.
    dragged: bool,
}

/// Dropping it stops the search.
struct Search {
    stop: Arc<AtomicBool>,
    _task: Task<()>,
}

impl Drop for Search {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Where board and tray are.
#[derive(Debug, Clone, Copy, Default)]
struct Places {
    board: Point<Pixels>,
    cell: f32,
    tray: Point<Pixels>,
    tray_columns: usize,
    /// Of the pieces in the tray.
    small: f32,
}

pub struct CalendarPage {
    puzzle: Puzzle,
    forms: Vec<Form>,
    held: Option<Held>,
    mouse: Option<Point<Pixels>>,
    /// Where the keyboard would put the held piece.
    cursor: (usize, usize),
    by_keyboard: bool,
    search: Option<Search>,
    solutions: Vec<Vec<Placed>>,
    shown: usize,
    message: Option<(Tone, String)>,
    places: Places,
    focus: FocusHandle,
}

fn today() -> Date {
    let now = chrono::Local::now();
    Date { month: now.month() as usize, day: now.day() as usize, weekday: now.weekday().num_days_from_sunday() as usize }
}

/// The weekday of a date in this year.
fn weekday_of(month: usize, day: usize) -> Option<usize> {
    let date = chrono::NaiveDate::from_ymd_opt(chrono::Local::now().year(), month as u32, day as u32)?;
    Some(date.weekday().num_days_from_sunday() as usize)
}

fn days_in(month: usize) -> usize {
    match month {
        2 => 29,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn form_of(cells: u64) -> Form {
    let all: Vec<(usize, usize)> = (0..SIDE * SIDE).filter(|i| cells >> i & 1 == 1).map(|i| (i / SIDE, i % SIDE)).collect();
    let (top, left) = (all.iter().map(|c| c.0).min().unwrap_or(0), all.iter().map(|c| c.1).min().unwrap_or(0));
    all.into_iter().map(|(r, c)| (r - top, c - left)).collect()
}

impl CalendarPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let puzzle = Puzzle::new(Kind::WithWeek, today());
        Self {
            forms: forms(puzzle.kind),
            puzzle,
            held: None,
            mouse: None,
            cursor: (0, 0),
            by_keyboard: false,
            search: None,
            solutions: Vec::new(),
            shown: 0,
            message: None,
            places: Places::default(),
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.focus.focus(window, cx);
    }

    /// Something about the puzzle changed: what was found before no longer belongs to it.
    fn touched(&mut self, cx: &mut Context<Self>) {
        self.search = None;
        self.solutions.clear();
        self.message = self.puzzle.is_solved().then(|| (Tone::Done, "拼好了！".to_string()));
        cx.notify();
    }

    fn restart(&mut self, kind: Kind, date: Date, cx: &mut Context<Self>) {
        self.forms = if kind == self.puzzle.kind { std::mem::take(&mut self.forms) } else { forms(kind) };
        self.puzzle = Puzzle::new(kind, date);
        self.held = None;
        self.touched(cx);
    }

    fn set_date(&mut self, month: usize, day: usize, cx: &mut Context<Self>) {
        let day = day.min(days_in(month));
        let weekday = weekday_of(month, day).unwrap_or(self.puzzle.date.weekday);
        self.restart(self.puzzle.kind, Date { month, day, weekday }, cx);
    }

    fn solve(&mut self, cx: &mut Context<Self>) {
        let (puzzle, stop) = (self.puzzle.clone(), Arc::new(AtomicBool::new(false)));
        let flag = stop.clone();
        let work = cx.background_spawn(async move { calendar::solve(&puzzle, MAX_SOLUTIONS, &flag) });
        self.message = Some((Tone::Step, "正在找所有的解……".into()));
        self.held = None;
        let task = cx.spawn(async move |this, cx| {
            let solutions = work.await;
            let _ = this.update(cx, |this, cx| {
                this.search = None;
                this.message = None;
                if solutions.is_empty() {
                    this.message = Some((Tone::Problem, "从现在的摆法出发没有解，拿走几块再试".into()));
                } else {
                    this.solutions = solutions;
                    this.show_solution(0, cx);
                }
                cx.notify();
            });
        });
        self.search = Some(Search { stop, _task: task });
        cx.notify();
    }

    fn show_solution(&mut self, i: usize, cx: &mut Context<Self>) {
        let n = self.solutions.len();
        self.shown = i % n;
        self.puzzle.show(&self.solutions[self.shown]);
        let more = if n == MAX_SOLUTIONS { " 或更多" } else { "" };
        self.message = Some((Tone::Done, format!("第 {} 个解，共 {n}{more} 个", self.shown + 1)));
        cx.notify();
    }

    fn undo(&mut self, cx: &mut Context<Self>) {
        if self.puzzle.undo().is_some() {
            self.touched(cx);
        }
    }

    fn hold(&mut self, piece: usize, grip: (usize, usize), dragged: bool, cx: &mut Context<Self>) {
        self.held = Some(Held { piece, grip, dragged });
        cx.notify();
    }

    /// The next piece that is not on the board.
    fn hold_next(&mut self, forward: bool, cx: &mut Context<Self>) {
        let n = self.forms.len();
        let from = self.held.map_or(if forward { n - 1 } else { 0 }, |h| h.piece);
        let order = (1..=n).map(|i| if forward { (from + i) % n } else { (from + n - i) % n });
        if let Some(piece) = order.into_iter().find(|piece| !self.puzzle.is_placed(*piece)) {
            self.hold(piece, self.forms[piece][0], false, cx);
        }
    }

    fn turn(&mut self, with: fn(&Form) -> Form, cx: &mut Context<Self>) {
        let Some(held) = &mut self.held else { return };
        let form = &mut self.forms[held.piece];
        *form = with(form);
        held.grip = form[0];
        cx.notify();
    }

    fn cell_at(&self, at: Point<Pixels>) -> Option<(usize, usize)> {
        let from = at - self.places.board;
        let [column, row] = [from.x, from.y].map(|d| (f32::from(d) / self.places.cell.max(1.)).floor());
        ((0. ..SIDE as f32).contains(&column) && (0. ..SIDE as f32).contains(&row)).then_some((row as usize, column as usize))
    }

    /// The left top of a piece in the tray.
    fn tray_place(&self, piece: usize) -> Point<Pixels> {
        let step = self.places.small * (LONGEST_PIECE as f32 + 0.4);
        self.places.tray + point(px((piece % self.places.tray_columns.max(1)) as f32 * step), px((piece / self.places.tray_columns.max(1)) as f32 * step))
    }

    fn tray_piece_at(&self, at: Point<Pixels>) -> Option<(usize, (usize, usize))> {
        (0..self.forms.len()).filter(|piece| !self.puzzle.is_placed(*piece)).find_map(|piece| {
            let from = at - self.tray_place(piece);
            let [column, row] = [from.x, from.y].map(|d| (f32::from(d) / self.places.small.max(1.)).floor());
            let is_near = (0. ..LONGEST_PIECE as f32).contains(&column) && (0. ..LONGEST_PIECE as f32).contains(&row);
            let cell = (row as usize, column as usize);
            // A click beside a thin piece is meant for it, too.
            is_near.then(|| (piece, if self.forms[piece].contains(&cell) { cell } else { self.forms[piece][0] }))
        })
    }

    /// The cells the held piece would cover, unless it would stick out of the 8×8 cells.
    fn aim(&self) -> Option<(usize, u64)> {
        let held = self.held?;
        let (row, column) = if self.by_keyboard { self.cursor } else { self.cell_at(self.mouse?)? };
        let corner = (row as isize - held.grip.0 as isize, column as isize - held.grip.1 as isize);
        Some((held.piece, calendar::covered(&self.forms[held.piece], corner.0, corner.1)?))
    }

    fn drop_held(&mut self, cx: &mut Context<Self>) {
        if let Some((piece, cells)) = self.aim()
            && self.puzzle.place(piece, cells)
        {
            self.held = None;
            self.touched(cx);
        }
    }

    fn on_down(&mut self, e: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        (self.mouse, self.by_keyboard) = (Some(e.position), false);
        if let Some((piece, grip)) = self.tray_piece_at(e.position) {
            return self.hold(piece, grip, true, cx);
        }
        let Some((row, column)) = self.cell_at(e.position) else {
            self.held = None;
            return cx.notify();
        };
        if self.held.is_some() {
            return self.drop_held(cx);
        }
        let on_board = self.puzzle.piece_at(row, column).and_then(|piece| self.puzzle.placed().iter().find(|p| p.piece == piece)).copied();
        if let Some(placed) = on_board {
            let form = form_of(placed.cells);
            let first = placed.cells.trailing_zeros() as usize;
            let corner = (first / SIDE, first % SIDE - form[0].1);
            self.forms[placed.piece] = form;
            self.puzzle.remove(placed.piece);
            self.touched(cx);
            self.hold(placed.piece, (row - corner.0, column - corner.1), true, cx);
        }
    }

    fn on_up(&mut self, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.held.is_some_and(|h| h.dragged) {
            self.drop_held(cx);
            // Still in the hand: the next click puts it down.
            if let Some(held) = &mut self.held {
                held.dragged = false;
            }
            cx.notify();
        }
    }

    fn on_key(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if e.keystroke.modifiers.control || e.keystroke.modifiers.alt {
            return;
        }
        let (row, column) = &mut self.cursor;
        let mut by_keyboard = true;
        match e.keystroke.key.as_str() {
            "left" => *column = column.saturating_sub(1),
            "right" => *column = (*column + 1).min(SIDE - 1),
            "up" => *row = row.saturating_sub(1),
            "down" => *row = (*row + 1).min(SIDE - 1),
            "n" | "]" => self.hold_next(true, cx),
            "p" | "[" => self.hold_next(false, cx),
            "enter" | "space" => self.drop_held(cx),
            "r" => {
                self.turn(calendar::rotated, cx);
                by_keyboard = self.by_keyboard;
            }
            "f" => {
                self.turn(calendar::flipped, cx);
                by_keyboard = self.by_keyboard;
            }
            "backspace" | "u" => self.undo(cx),
            "escape" if self.held.is_some() => self.held = None,
            _ => return,
        }
        self.by_keyboard = by_keyboard;
        cx.stop_propagation();
        cx.notify();
    }

    fn arrange(&mut self, bounds: Bounds<Pixels>) {
        let [w, h] = [bounds.size.width, bounds.size.height].map(|s| (f32::from(s) - 2. * MARGIN).max(1.));
        let beside = w > h * 1.05;
        let n = self.forms.len();
        let board = if beside { (w * 0.52).min(h) } else { w.min(h * 0.6) };
        let cell = (board / SIDE as f32).min(LARGEST_CELL);
        let board = cell * SIDE as f32;
        let (tray_w, tray_h) = if beside { (w - board - 2. * MARGIN, h) } else { (w, h - board - MARGIN) };
        let step = LONGEST_PIECE as f32 + 0.4;
        let fits = |columns: usize| (tray_w / (columns as f32 * step)).min(tray_h / (n.div_ceil(columns) as f32 * step)).min(cell * 0.72);
        let columns = (1..=n).max_by(|a, b| fits(*a).total_cmp(&fits(*b))).unwrap_or(1);
        let origin = bounds.origin + point(px(MARGIN), px(MARGIN));
        let small = fits(columns);
        let middle = |used: f32| if beside { origin.y + px(((h - used) / 2.).max(0.)) } else { origin.y };
        let top = middle(board);
        let tray_top = top.min(middle(n.div_ceil(columns) as f32 * step * small));
        let tray_used = columns as f32 * step * small;
        let centered = |used: f32| origin.x + px(((w - used) / 2.).max(0.));
        let left = centered(if beside { board + 2. * MARGIN + tray_used } else { board });
        let tray = if beside { point(left + px(board + 2. * MARGIN), tray_top) } else { point(centered(tray_used), top + px(board + MARGIN)) };
        self.places = Places { board: point(left, top), cell, tray, tray_columns: columns, small };
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, p: &Palette, window: &mut Window, cx: &mut App) {
        self.arrange(bounds);
        let mut pen = Pen { window, cx };
        let Places { board, cell, small, .. } = self.places;
        let at = |row: usize, column: usize| Bounds::new(board + point(px(column as f32 * cell), px(row as f32 * cell)), size(px(cell), px(cell)));
        let (kind, marks) = (self.puzzle.kind, self.puzzle.kind.marks(self.puzzle.date));
        let is_marked = |row: usize, column: usize| marks >> (row * SIDE + column) & 1 == 1;
        for row in 0..SIDE {
            for column in 0..SIDE {
                let Some(label) = kind.label(row, column) else { continue };
                let place = at(row, column);
                let (ground, ink) = match self.puzzle.piece_at(row, column) {
                    Some(piece) => (roles::color(COLORS[piece], p.dark), roles::on(COLORS[piece], p.dark)),
                    None if is_marked(row, column) => (tint(p.surface, p.accent, 0.22), p.text),
                    None => (p.surface_alt, p.text),
                };
                pen.window.paint_quad(fill(place.inset(px(0.5)), ground));
                if self.puzzle.piece_at(row, column).is_none() {
                    pen.text(&label, (cell * 0.32).min(17.), ink, place.center(), Align::Center, cell - 6.);
                }
                if is_marked(row, column) {
                    pen.window.paint_quad(quad(place.inset(px(2.)), px(4.), transparent_black(), px(2.), p.accent, BorderStyle::default()));
                }
            }
        }
        self.paint_seams(p, &mut pen);
        if let Some((piece, cells)) = self.aim() {
            let color = roles::color(if self.puzzle.fits(piece, cells) { Mark::Done } else { Mark::Fail }, p.dark);
            for i in (0..SIDE * SIDE).filter(|i| cells >> i & 1 == 1) {
                pen.window.paint_quad(quad(at(i / SIDE, i % SIDE).inset(px(1.)), px(3.), color.opacity(0.45), px(2.), color, BorderStyle::default()));
            }
        }
        let paint_piece = |piece: usize, corner: Point<Pixels>, cell: f32, opacity: f32, pen: &mut Pen| {
            for (row, column) in &self.forms[piece] {
                let place = Bounds::new(corner + point(px(*column as f32 * cell), px(*row as f32 * cell)), size(px(cell), px(cell)));
                pen.window.paint_quad(fill(place.inset(px(0.5)), roles::color(COLORS[piece], p.dark).opacity(opacity)).corner_radii(px(2.)));
            }
        };
        for piece in (0..self.forms.len()).filter(|piece| !self.puzzle.is_placed(*piece)) {
            let is_held = self.held.is_some_and(|h| h.piece == piece);
            let corner = self.tray_place(piece);
            if is_held {
                let side = px(small * (LONGEST_PIECE as f32 + 0.2));
                pen.window.paint_quad(quad(Bounds::new(corner - point(px(small * 0.1), px(small * 0.1)), size(side, side)), px(6.), p.accent_soft, px(1.5), p.accent, BorderStyle::default()));
            }
            paint_piece(piece, corner, small, 1., &mut pen);
        }
        if let (Some(held), Some(mouse), false) = (self.held.filter(|h| h.dragged), self.mouse, self.by_keyboard) {
            let corner = mouse - point(px((held.grip.1 as f32 + 0.5) * cell), px((held.grip.0 as f32 + 0.5) * cell));
            paint_piece(held.piece, corner, cell, 0.75, &mut pen);
        }
    }

    /// Lines where one piece ends and the next begins, so that colors are not all there is to tell them apart.
    fn paint_seams(&self, p: &Palette, pen: &mut Pen) {
        let Places { board, cell, .. } = self.places;
        let mut lines = Lines::default();
        let stroke = Stroke { color: p.surface, width: 3., dashed: false };
        let corner = |row: usize, column: usize| board + point(px(column as f32 * cell), px(row as f32 * cell));
        let owner = |row: usize, column: usize| (row < SIDE && column < SIDE).then(|| self.puzzle.piece_at(row, column)).flatten();
        for row in 0..SIDE {
            for column in 0..SIDE {
                let Some(piece) = owner(row, column) else { continue };
                if owner(row, column + 1).is_some_and(|other| other != piece) {
                    lines.add(stroke, &[corner(row, column + 1), corner(row + 1, column + 1)]);
                }
                if owner(row + 1, column).is_some_and(|other| other != piece) {
                    lines.add(stroke, &[corner(row + 1, column), corner(row + 1, column + 1)]);
                }
            }
        }
        lines.paint(pen.window);
    }
}

fn forms(kind: Kind) -> Vec<Form> {
    (0..kind.pieces()).map(|piece| kind.form(piece)).collect()
}

impl Render for CalendarPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let this = cx.entity();
        let Puzzle { kind, date, .. } = self.puzzle;
        let kinds = segments([(Kind::WithWeek, "月日星期".into()), (Kind::WithoutWeek, "月日".into())], kind, &p, {
            let this = this.clone();
            move |kind, _, cx| this.update(cx, |this, cx| this.restart(kind, this.puzzle.date, cx))
        });
        let month = choice("month", "月", (1..=12).map(|m| (m, m.to_string().into())).collect(), date.month, &p, {
            let this = this.clone();
            move |month, _, cx| this.update(cx, |this, cx| this.set_date(month, this.puzzle.date.day, cx))
        });
        let day = choice("day", "日", (1..=days_in(date.month)).map(|d| (d, d.to_string().into())).collect(), date.day, &p, {
            let this = this.clone();
            move |day, _, cx| this.update(cx, |this, cx| this.set_date(this.puzzle.date.month, day, cx))
        });
        let weekday = (kind == Kind::WithWeek).then(|| {
            let days = WEEKDAYS.iter().enumerate().map(|(i, name)| (i, SharedString::from(*name))).collect();
            choice("weekday", "星期", days, date.weekday, &p, move |weekday, _, cx| {
                this.update(cx, |this, cx| this.restart(this.puzzle.kind, Date { weekday, ..this.puzzle.date }, cx))
            })
        });
        let faded = |b: Stateful<Div>, off: bool| b.when(off, |b| b.opacity(0.4));
        let has_held = self.held.is_some();
        let several = self.solutions.len() > 1;
        let controls = toolbar(&p)
            .child(kinds)
            .child(month)
            .child(day)
            .children(weekday)
            .child(text_button("today", "今天", &p).on_click(cx.listener(|this, _, _, cx| this.restart(this.puzzle.kind, today(), cx))))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(faded(icon_button("rotate", "icons/rotate-cw.svg", "旋转拿着的一块（R）", &p), !has_held).on_click(cx.listener(|this, _, _, cx| this.turn(calendar::rotated, cx))))
                    .child(faded(icon_button("flip", "icons/flip-horizontal-2.svg", "翻转拿着的一块（F）", &p), !has_held).on_click(cx.listener(|this, _, _, cx| this.turn(calendar::flipped, cx))))
                    .child(faded(icon_button("undo", "icons/undo.svg", "撤销一步（退格）", &p), self.puzzle.placed().is_empty()).on_click(cx.listener(|this, _, _, cx| this.undo(cx)))),
            )
            .child(text_button("clear", "清空", &p).on_click(cx.listener(|this, _, _, cx| {
                this.puzzle.clear();
                this.held = None;
                this.touched(cx);
            })))
            .child(primary_button("solve", "求解", &p).on_click(cx.listener(|this, _, _, cx| this.solve(cx))))
            .when(several, |d| {
                let n = self.solutions.len();
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .child(icon_button("previous", "icons/chevron-left.svg", "上一个解", &p).on_click(cx.listener(move |this, _, _, cx| this.show_solution(this.shown + n - 1, cx))))
                        .child(icon_button("next", "icons/chevron-right.svg", "下一个解", &p).on_click(cx.listener(|this, _, _, cx| this.show_solution(this.shown + 1, cx)))),
                )
            });
        let left = self.forms.len() - self.puzzle.placed().len();
        let hint = "把拼块拖到棋盘上，露出选中的日期。R 旋转，F 翻转；键盘：N 换一块，方向键移动，空格放下，退格撤销";
        let (tone, text) = self.message.clone().unwrap_or((Tone::Step, hint.into()));
        let about = format!("日历拼图，{} 月 {} 日，还有 {left} 块没有放。N 换一块，R 旋转，F 翻转，方向键移动，空格放下", date.month, date.day);
        let this = cx.weak_entity();
        let board = stage(&self.focus, about, &p, move |bounds, window, cx| {
            let _ = this.update(cx, |this, cx| this.paint(bounds, &p, window, cx));
        });
        let board = board
            .on_key_down(cx.listener(Self::on_key))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_up))
            .on_mouse_down(MouseButton::Right, cx.listener(|this, _, _, cx| this.turn(calendar::rotated, cx)))
            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| {
                this.mouse = Some(e.position);
                if this.held.is_some() {
                    this.by_keyboard = false;
                    cx.notify();
                }
            }));
        div().size_full().flex().flex_col().child(controls).child(board).child(note(tone, text, format!("还剩 {left} 块"), &p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::test::TestWindowExt;
    // `gpui_kit::*` has a macro of the same name.
    use std::prelude::v1::test;

    #[test]
    fn a_piece_on_the_board_keeps_its_form() {
        for piece in 0..Kind::WithWeek.pieces() {
            let form = calendar::rotated(&Kind::WithWeek.form(piece));
            assert_eq!(form_of(calendar::covered(&form, 2, 3).unwrap()), form);
        }
        assert_eq!((days_in(2), days_in(4), weekday_of(2, 31)), (29, 30, None));
    }

    #[gpui_kit::test]
    fn pieces_go_to_the_board_and_back(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::theme::apply(&Default::default(), cx);
        });
        let window = cx.open_window(size(px(1000.), px(700.)), |_, cx| CalendarPage::new(cx));
        cx.update_window(window.into(), |_, window, cx| window.render_frame(cx)).unwrap();
        window
            .update(cx, |v, window, cx| {
                v.restart(Kind::WithWeek, Date { month: 12, day: 27, weekday: 0 }, cx);
                let center = |v: &CalendarPage, row: usize, column: usize| v.places.board + point(px((column as f32 + 0.5) * v.places.cell), px((row as f32 + 0.5) * v.places.cell));
                let down = |v: &mut CalendarPage, at, window: &mut Window, cx: &mut Context<CalendarPage>| v.on_down(&MouseDownEvent { position: at, ..Default::default() }, window, cx);
                let up = |v: &mut CalendarPage, window: &mut Window, cx: &mut Context<CalendarPage>| v.on_up(&MouseUpEvent::default(), window, cx);
                let first = v.tray_place(0) + point(px(3.), px(3.));
                down(v, first, window, cx);
                v.mouse = Some(center(v, 2, 1));
                up(v, window, cx);
                assert_eq!((v.puzzle.piece_at(2, 1), v.puzzle.piece_at(4, 1), v.held), (Some(0), Some(0), None));
                // Taken by its lower end and put down one to the right.
                let end = center(v, 4, 1);
                down(v, end, window, cx);
                assert!(!v.puzzle.is_placed(0));
                v.mouse = Some(center(v, 4, 2));
                up(v, window, cx);
                assert_eq!((v.puzzle.piece_at(2, 1), v.puzzle.piece_at(4, 2)), (None, Some(0)));
                v.undo(cx);
                v.solve(cx);
            })
            .unwrap();
        cx.run_until_parked();
        window
            .update(cx, |v, _, cx| {
                assert!(v.puzzle.is_solved() && v.solutions.len() == 724 && v.search.is_none());
                v.show_solution(v.shown + 723, cx);
                assert_eq!(v.shown, 723);
            })
            .unwrap();
        cx.update_window(window.into(), |_, window, cx| window.render_frame(cx)).unwrap();
    }
}
