//! The calendar puzzle: cover everything but today's date with the pieces.
//!
//! The board is 8×8 with a bit for each cell, row after row; some cells do not exist.

use rayon::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub const SIDE: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Month, day and weekday stay free; 10 pieces.
    WithWeek,
    /// Month and day stay free; 8 pieces.
    WithoutWeek,
}

/// `month` and `day` count from 1, `weekday` from 0 for Sunday.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Date {
    pub month: usize,
    pub day: usize,
    pub weekday: usize,
}

const WEEKDAYS: [(usize, usize); 7] = [(6, 3), (6, 4), (6, 5), (6, 6), (7, 4), (7, 5), (7, 6)];

type Rows = &'static [&'static str];

const WITH_WEEK: &[Rows] = &[
    &["###", "#..", "#.."],
    &["###", "#.#"],
    &[".##", ".#.", "##."],
    &["###", ".#.", ".#."],
    &["..##", "###."],
    &["####", "#..."],
    &["##.", "###"],
    &[".##", "##."],
    &["#", "#", "#", "#"],
    &["###", "#.."],
];
const WITHOUT_WEEK: &[Rows] = &[&["###", "#..", "#.."], &["###", "#.#"], &[".##", ".#.", "##."], &["####", ".#.."], &["..##", "###."], &["####", "#..."], &["##.", "###"], &["###", "###"]];

/// The cells of a piece as (row, column), in order; the smallest row and column are 0.
pub type Form = Vec<(usize, usize)>;

impl Kind {
    fn rows(self) -> &'static [Rows] {
        match self {
            Kind::WithWeek => WITH_WEEK,
            Kind::WithoutWeek => WITHOUT_WEEK,
        }
    }

    pub fn pieces(self) -> usize {
        self.rows().len()
    }

    pub fn form(self, piece: usize) -> Form {
        let rows = self.rows()[piece];
        rows.iter().enumerate().flat_map(|(r, row)| row.bytes().enumerate().filter(|(_, c)| *c == b'#').map(move |(c, _)| (r, c))).collect()
    }

    /// What is written on a cell; `None` where the board has no cell.
    pub fn label(self, row: usize, column: usize) -> Option<String> {
        let weekday = WEEKDAYS.iter().position(|w| *w == (row, column)).filter(|_| self == Kind::WithWeek);
        let day = row.saturating_sub(2) * 7 + column + 1;
        if row < 2 && column < 6 {
            Some(format!("{}月", row * 6 + column + 1))
        } else if (2..=6).contains(&row) && column < 7 && day <= 31 {
            Some(day.to_string())
        } else {
            weekday.map(|w| format!("周{}", ["日", "一", "二", "三", "四", "五", "六"][w]))
        }
    }

    fn board(self) -> u64 {
        (0..SIDE * SIDE).filter(|i| self.label(i / SIDE, i % SIDE).is_some()).fold(0, |bits, i| bits | 1 << i)
    }

    /// The cells of the date, which stay free.
    pub fn marks(self, date: Date) -> u64 {
        let month = bit((date.month - 1) / 6, (date.month - 1) % 6);
        let day = bit((date.day - 1) / 7 + 2, (date.day - 1) % 7);
        let (row, column) = WEEKDAYS[date.weekday % 7];
        month | day | if self == Kind::WithWeek { bit(row, column) } else { 0 }
    }
}

fn bit(row: usize, column: usize) -> u64 {
    1 << (row * SIDE + column)
}

pub fn rotated(form: &Form) -> Form {
    let most = form.iter().map(|c| c.0).max().unwrap_or(0);
    sorted(form.iter().map(|(r, c)| (*c, most - r)).collect())
}

pub fn flipped(form: &Form) -> Form {
    let most = form.iter().map(|c| c.1).max().unwrap_or(0);
    sorted(form.iter().map(|(r, c)| (*r, most - c)).collect())
}

fn sorted(mut form: Form) -> Form {
    form.sort_unstable();
    form
}

fn all_forms(form: &Form) -> Vec<Form> {
    let mut forms = Vec::new();
    for start in [form.clone(), flipped(form)] {
        let mut form = start;
        for _ in 0..4 {
            if !forms.contains(&form) {
                forms.push(form.clone());
            }
            form = rotated(&form);
        }
    }
    forms
}

/// The cells that a form covers with its corner at a place, unless it reaches over the 8×8 cells.
pub fn covered(form: &Form, row: isize, column: isize) -> Option<u64> {
    form.iter().try_fold(0, |bits, (r, c)| {
        let (r, c) = (row.checked_add_unsigned(*r)?, column.checked_add_unsigned(*c)?);
        ((0..SIDE as isize).contains(&r) && (0..SIDE as isize).contains(&c)).then(|| bits | bit(r as usize, c as usize))
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed {
    pub piece: usize,
    pub cells: u64,
}

#[derive(Debug, Clone)]
pub struct Puzzle {
    pub kind: Kind,
    pub date: Date,
    /// In the order they were placed.
    placed: Vec<Placed>,
}

impl Puzzle {
    pub fn new(kind: Kind, date: Date) -> Self {
        Self { kind, date, placed: Vec::new() }
    }

    pub fn placed(&self) -> &[Placed] {
        &self.placed
    }

    /// Cells that still have to be covered.
    pub fn free(&self) -> u64 {
        self.kind.board() & !self.kind.marks(self.date) & !self.placed.iter().fold(0, |bits, p| bits | p.cells)
    }

    pub fn is_solved(&self) -> bool {
        self.free() == 0
    }

    pub fn is_placed(&self, piece: usize) -> bool {
        self.placed.iter().any(|p| p.piece == piece)
    }

    pub fn fits(&self, piece: usize, cells: u64) -> bool {
        !self.is_placed(piece) && cells & !self.free() == 0
    }

    pub fn place(&mut self, piece: usize, cells: u64) -> bool {
        let fits = self.fits(piece, cells);
        if fits {
            self.placed.push(Placed { piece, cells });
        }
        fits
    }

    pub fn piece_at(&self, row: usize, column: usize) -> Option<usize> {
        self.placed.iter().find(|p| p.cells & bit(row, column) != 0).map(|p| p.piece)
    }

    pub fn remove(&mut self, piece: usize) {
        self.placed.retain(|p| p.piece != piece);
    }

    pub fn undo(&mut self) -> Option<Placed> {
        self.placed.pop()
    }

    pub fn clear(&mut self) {
        self.placed.clear();
    }

    /// Replaces what is on the board.
    pub fn show(&mut self, placed: &[Placed]) {
        self.placed = placed.to_vec();
    }
}

/// For each piece and each cell the ways to place it so that this cell is its first.
type Ways = Vec<Vec<Vec<u64>>>;

struct Solver<'a> {
    ways: Ways,
    limit: usize,
    found: AtomicUsize,
    cancel: &'a AtomicBool,
}

impl Solver<'_> {
    fn is_over(&self) -> bool {
        self.cancel.load(Ordering::Relaxed) || self.found.load(Ordering::Relaxed) >= self.limit
    }

    fn search(&self, free: u64, placed: &mut Vec<Placed>, used: u32, out: &mut Vec<Vec<Placed>>) {
        if free == 0 {
            if self.found.fetch_add(1, Ordering::Relaxed) < self.limit {
                out.push(placed.clone());
            }
            return;
        }
        if self.is_over() {
            return;
        }
        let first = free.trailing_zeros() as usize;
        for (piece, ways) in self.ways.iter().enumerate().filter(|(p, _)| used >> p & 1 == 0) {
            for cells in ways[first].iter().filter(|c| **c & !free == 0) {
                placed.push(Placed { piece, cells: *cells });
                self.search(free & !cells, placed, used | 1 << piece, out);
                placed.pop();
            }
        }
    }
}

/// Solutions that keep what is already on the board, at most `limit`. Takes a while: call it in the background.
pub fn solve(puzzle: &Puzzle, limit: usize, cancel: &AtomicBool) -> Vec<Vec<Placed>> {
    let ways = (0..puzzle.kind.pieces())
        .map(|piece| {
            let mut ways = vec![Vec::new(); SIDE * SIDE];
            for form in all_forms(&puzzle.kind.form(piece)) {
                for i in 0..SIDE * SIDE {
                    if let Some(cells) = covered(&form, (i / SIDE) as isize, (i % SIDE) as isize) {
                        ways[cells.trailing_zeros() as usize].push(cells);
                    }
                }
            }
            ways
        })
        .collect();
    let solver = Solver { ways, limit, found: AtomicUsize::new(0), cancel };
    let used = puzzle.placed.iter().fold(0, |bits, p| bits | 1 << p.piece);
    let free = puzzle.free();
    if free == 0 {
        return vec![puzzle.placed.clone()];
    }
    let first = free.trailing_zeros() as usize;
    let starts: Vec<Placed> = solver
        .ways
        .iter()
        .enumerate()
        .filter(|(p, _)| used >> p & 1 == 0)
        .flat_map(|(piece, ways)| ways[first].iter().filter(|c| **c & !free == 0).map(move |cells| Placed { piece, cells: *cells }))
        .collect();
    let parts = starts.into_par_iter().map(|start| {
        let mut placed = puzzle.placed.clone();
        placed.push(start);
        let mut out = Vec::new();
        solver.search(free & !start.cells, &mut placed, used | 1 << start.piece, &mut out);
        out
    });
    parts.collect::<Vec<_>>().into_iter().flatten().take(limit).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATE: Date = Date { month: 12, day: 27, weekday: 0 };

    #[test]
    fn the_pieces_cover_the_board_but_for_the_date() {
        for (kind, marks) in [(Kind::WithWeek, 3), (Kind::WithoutWeek, 2)] {
            let cells: usize = (0..kind.pieces()).map(|p| kind.form(p).len()).sum();
            assert_eq!(kind.board().count_ones() as usize, cells + marks);
            for month in 1..=12 {
                for day in 1..=31 {
                    let date = Date { month, day, weekday: day % 7 };
                    assert_eq!((kind.marks(date).count_ones(), kind.marks(date) & !kind.board()), (marks as u32, 0));
                }
            }
        }
        assert_eq!((Kind::WithWeek.label(6, 2), Kind::WithWeek.label(7, 6), Kind::WithoutWeek.label(7, 6)), (Some("31".into()), Some("周六".into()), None));
    }

    #[test]
    fn solutions_are_complete_and_different() {
        let go = AtomicBool::new(false);
        for kind in [Kind::WithWeek, Kind::WithoutWeek] {
            let puzzle = Puzzle::new(kind, DATE);
            let solutions = solve(&puzzle, 50, &go);
            assert!(!solutions.is_empty());
            let mut seen: Vec<Vec<u64>> = Vec::new();
            for solution in &solutions {
                let mut copy = puzzle.clone();
                assert!(solution.iter().all(|p| copy.place(p.piece, p.cells)) && copy.is_solved());
                seen.push(solution.iter().map(|p| p.cells).collect());
            }
            seen.sort();
            seen.dedup();
            assert_eq!(seen.len(), solutions.len());
            assert!(solve(&puzzle, 50, &AtomicBool::new(true)).is_empty());
        }
    }

    #[test]
    fn solving_keeps_what_is_on_the_board() {
        let go = AtomicBool::new(false);
        let mut puzzle = Puzzle::new(Kind::WithoutWeek, DATE);
        let first = solve(&puzzle, 1, &go).remove(0);
        assert!(puzzle.place(first[3].piece, first[3].cells) && !puzzle.place(first[3].piece, first[4].cells));
        let solutions = solve(&puzzle, 20, &go);
        assert!(!solutions.is_empty() && solutions.iter().all(|s| s[0] == first[3]));
        assert_eq!(puzzle.undo(), Some(first[3]));
        // A lone corner cannot be covered by anything.
        let bar = covered(&Kind::WithWeek.form(8), 0, 1);
        assert!(bar.is_some());
    }

    #[test]
    fn turning_four_times_and_flipping_twice_changes_nothing() {
        for piece in 0..10 {
            let form = Kind::WithWeek.form(piece);
            assert_eq!((0..4).fold(form.clone(), |f, _| rotated(&f)), form);
            assert_eq!(flipped(&flipped(&form)), form);
        }
        assert_eq!(all_forms(&Kind::WithWeek.form(8)).len(), 2);
        assert_eq!(covered(&Kind::WithWeek.form(8), 5, 0), None);
        assert_eq!(covered(&Kind::WithWeek.form(8), -1, 0), None);
    }
}
