//! Panels of cells and how they change. A step keeps only what changed, so long runs stay small and can be played
//! backwards.

use crate::{Legend, Role};
use std::fmt;
use std::sync::Arc;

/// Later steps are folded into the last one. Algorithms that may run much longer stop at [`Recorder::is_full`].
pub const MAX_STEPS: usize = 150_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Cell {
    #[default]
    Empty,
    Num(i32),
    Char(char),
    Infinity,
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Cell::Empty => Ok(()),
            Cell::Num(n) => write!(f, "{n}"),
            Cell::Char(c) => write!(f, "{c}"),
            Cell::Infinity => f.write_str("∞"),
        }
    }
}

impl From<i32> for Cell {
    fn from(n: i32) -> Self {
        Cell::Num(n)
    }
}

impl From<usize> for Cell {
    fn from(n: usize) -> Self {
        Cell::Num(i32::try_from(n).unwrap_or(i32::MAX))
    }
}

impl From<char> for Cell {
    fn from(c: char) -> Self {
        Cell::Char(c)
    }
}

/// The values of a note: `cells![i, 'a', 3]`.
#[macro_export]
macro_rules! cells {
    ($($value:expr),* $(,)?) => { &[$($crate::trace::Cell::from($value)),*] };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Bars,
    Grid,
}

#[derive(Debug, Clone)]
pub struct Panel {
    pub title: &'static str,
    pub look: Look,
    pub columns: usize,
    /// At the start, before the first step.
    pub cells: Vec<Cell>,
    pub column_heads: Vec<String>,
    pub row_heads: Vec<String>,
    /// Every this many rows and columns a stronger line separates the cells; 0 for none.
    pub block: usize,
}

impl Panel {
    pub fn bars(title: &'static str, values: impl IntoIterator<Item = i32>) -> Self {
        let cells: Vec<Cell> = values.into_iter().map(Cell::Num).collect();
        Self { title, look: Look::Bars, columns: cells.len(), cells, column_heads: Vec::new(), row_heads: Vec::new(), block: 0 }
    }

    pub fn grid(title: &'static str, rows: usize, columns: usize) -> Self {
        Self { title, look: Look::Grid, columns, cells: vec![Cell::Empty; rows * columns], column_heads: Vec::new(), row_heads: Vec::new(), block: 0 }
    }

    /// An array in rows of at most `columns` cells, with the indexes at the edges.
    pub fn array(title: &'static str, cells: Vec<Cell>, columns: usize) -> Self {
        let columns = columns.min(cells.len()).max(1);
        let rows = cells.len().div_ceil(columns);
        let mut panel = Self::grid(title, rows, columns);
        panel.cells[..cells.len()].copy_from_slice(&cells);
        panel.column_heads = (0..columns).map(|i| i.to_string()).collect();
        if rows > 1 {
            panel.row_heads = (0..rows).map(|r| format!("+{}", r * columns)).collect();
        }
        panel
    }

    pub fn filled(mut self, cell: Cell) -> Self {
        self.cells.fill(cell);
        self
    }

    pub fn heads(mut self, rows: impl IntoIterator<Item = String>, columns: impl IntoIterator<Item = String>) -> Self {
        self.row_heads = rows.into_iter().collect();
        self.column_heads = columns.into_iter().collect();
        self
    }

    pub fn blocks(mut self, side: usize) -> Self {
        self.block = side;
        self
    }

    pub fn rows(&self) -> usize {
        self.cells.len().div_ceil(self.columns.max(1))
    }
}

/// Highlights the cells `from..to` of a panel. Later marks lie over earlier ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mark {
    pub panel: u8,
    pub role: Role,
    pub from: u32,
    pub to: u32,
}

impl Mark {
    pub fn span(panel: u8, role: Role, from: usize, to: usize) -> Self {
        Self { panel, role, from: from as u32, to: to as u32 }
    }

    pub fn at(panel: u8, role: Role, at: usize) -> Self {
        Self::span(panel, role, at, at + 1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Change {
    panel: u8,
    at: u32,
    old: Cell,
    new: Cell,
}

const NOTE_VALUES: usize = 4;

#[derive(Debug, Clone, Copy)]
struct Step {
    /// `{}` stands for the next value. Put together only when it is shown.
    note: &'static str,
    values: [Cell; NOTE_VALUES],
    changes_end: u32,
    marks_end: u32,
    compares: u32,
    writes: u32,
}

#[derive(Debug, Clone)]
pub struct Trace {
    pub panels: Vec<Panel>,
    pub legend: Legend,
    /// What came out, in a sentence.
    pub result: String,
    steps: Vec<Step>,
    changes: Vec<Change>,
    marks: Vec<Mark>,
}

impl Trace {
    /// At least 1: the first step is the start.
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    pub fn marks(&self, step: usize) -> &[Mark] {
        let from = step.checked_sub(1).map_or(0, |i| self.steps[i].marks_end as usize);
        &self.marks[from..self.steps[step].marks_end as usize]
    }

    fn changes(&self, step: usize) -> &[Change] {
        let from = step.checked_sub(1).map_or(0, |i| self.steps[i].changes_end as usize);
        &self.changes[from..self.steps[step].changes_end as usize]
    }

    pub fn note(&self, step: usize) -> String {
        let step = &self.steps[step];
        let mut values = step.values.iter();
        let mut parts = step.note.split("{}");
        let mut text = parts.next().unwrap_or_default().to_string();
        for part in parts {
            if let Some(value) = values.next() {
                text += &value.to_string();
            }
            text += part;
        }
        text
    }

    /// Comparisons and writes up to a step.
    pub fn counts(&self, step: usize) -> (u32, u32) {
        (self.steps[step].compares, self.steps[step].writes)
    }
}

/// Runs along with an algorithm and keeps what it does.
pub struct Recorder {
    trace: Trace,
    now: Vec<Vec<Cell>>,
    compares: u32,
    writes: u32,
}

impl Recorder {
    pub fn new(panels: Vec<Panel>) -> Self {
        let now = panels.iter().map(|p| p.cells.clone()).collect();
        let trace = Trace { panels, legend: &[], result: String::new(), steps: Vec::new(), changes: Vec::new(), marks: Vec::new() };
        let mut recorder = Self { trace, now, compares: 0, writes: 0 };
        recorder.step("初始状态", &[], &[]);
        recorder
    }

    pub fn get(&self, panel: u8, at: usize) -> Cell {
        self.now[panel as usize][at]
    }

    /// 0 for anything that is not a number.
    pub fn num(&self, panel: u8, at: usize) -> i32 {
        match self.get(panel, at) {
            Cell::Num(n) => n,
            _ => 0,
        }
    }

    pub fn cells(&self, panel: u8) -> &[Cell] {
        &self.now[panel as usize]
    }

    /// Shows with the next step.
    pub fn set(&mut self, panel: u8, at: usize, new: impl Into<Cell>) {
        let new = new.into();
        let cell = &mut self.now[panel as usize][at];
        if *cell != new {
            self.trace.changes.push(Change { panel, at: at as u32, old: *cell, new });
            *cell = new;
        }
    }

    pub fn swap(&mut self, panel: u8, i: usize, j: usize) {
        let (a, b) = (self.get(panel, i), self.get(panel, j));
        self.set(panel, i, b);
        self.set(panel, j, a);
    }

    pub fn count_compare(&mut self) {
        self.compares += 1;
    }

    pub fn count_writes(&mut self, n: u32) {
        self.writes += n;
    }

    pub fn compares(&self) -> u32 {
        self.compares
    }

    pub fn is_full(&self) -> bool {
        self.trace.steps.len() >= MAX_STEPS
    }

    pub fn step(&mut self, note: &'static str, values: &[Cell], marks: &[Mark]) {
        let full = self.is_full();
        if full {
            let from = self.trace.steps.len().checked_sub(2).map_or(0, |i| self.trace.steps[i].marks_end as usize);
            self.trace.marks.truncate(from);
            self.trace.steps.pop();
        }
        self.trace.marks.extend_from_slice(marks);
        let mut shown = [Cell::Empty; NOTE_VALUES];
        debug_assert!(values.len() <= NOTE_VALUES, "{note}");
        shown.iter_mut().zip(values).for_each(|(to, from)| *to = *from);
        self.trace.steps.push(Step {
            note,
            values: shown,
            changes_end: self.trace.changes.len() as u32,
            marks_end: self.trace.marks.len() as u32,
            compares: self.compares,
            writes: self.writes,
        });
    }

    pub fn finish(mut self, legend: Legend, result: impl Into<String>) -> Trace {
        self.trace.legend = legend;
        self.trace.result = result.into();
        self.trace
    }
}

/// A trace at one of its steps.
pub struct Playback {
    trace: Arc<Trace>,
    at: usize,
    cells: Vec<Vec<Cell>>,
}

impl Playback {
    pub fn new(trace: Arc<Trace>) -> Self {
        let cells = trace.panels.iter().map(|p| p.cells.clone()).collect();
        let mut playback = Self { trace, at: 0, cells };
        playback.apply(0);
        playback
    }

    pub fn trace(&self) -> &Arc<Trace> {
        &self.trace
    }

    pub fn at(&self) -> usize {
        self.at
    }

    pub fn cells(&self, panel: usize) -> &[Cell] {
        &self.cells[panel]
    }

    fn apply(&mut self, step: usize) {
        for c in self.trace.changes(step) {
            self.cells[c.panel as usize][c.at as usize] = c.new;
        }
    }

    pub fn seek(&mut self, to: usize) {
        let to = to.min(self.trace.len() - 1);
        while self.at < to {
            self.at += 1;
            self.apply(self.at);
        }
        while self.at > to {
            for c in self.trace.changes(self.at).iter().rev() {
                self.cells[c.panel as usize][c.at as usize] = c.old;
            }
            self.at -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(playback: &Playback) -> Vec<Cell> {
        playback.cells(0).to_vec()
    }

    #[test]
    fn plays_forwards_and_backwards() {
        let mut r = Recorder::new(vec![Panel::bars("a", [3, 1, 2])]);
        r.swap(0, 0, 1);
        r.count_writes(2);
        r.step("交换 {} 和 {}", cells![0usize, 1usize], &[Mark::at(0, Role::Active, 0)]);
        r.set(0, 2, 9);
        r.set(0, 2, 7);
        r.step("写入", &[], &[]);
        let trace = Arc::new(r.finish(&[], "好了"));
        let mut p = Playback::new(trace.clone());
        let states: Vec<_> = (0..trace.len()).map(|i| { p.seek(i); values(&p) }).collect();
        assert_eq!(states[1], [1, 3, 2].map(Cell::Num));
        assert_eq!(states[2], [1, 3, 7].map(Cell::Num));
        for i in (0..trace.len()).rev() {
            p.seek(i);
            assert_eq!(values(&p), states[i]);
        }
        assert_eq!(trace.note(1), "交换 0 和 1");
        assert_eq!((trace.marks(0).len(), trace.marks(1).len(), trace.counts(2)), (0, 1, (0, 2)));
    }

    #[test]
    fn a_full_trace_still_ends_in_the_right_state() {
        let mut r = Recorder::new(vec![Panel::bars("a", [0])]);
        for i in 0..MAX_STEPS as i32 + 10 {
            r.set(0, 0, i);
            r.step("", &[], &[Mark::at(0, Role::Active, 0)]);
        }
        assert!(r.is_full());
        let trace = Arc::new(r.finish(&[], ""));
        assert_eq!((trace.len(), trace.marks(trace.len() - 1).len()), (MAX_STEPS, 1));
        let mut p = Playback::new(trace.clone());
        p.seek(usize::MAX);
        assert_eq!(values(&p), [Cell::Num(MAX_STEPS as i32 + 9)]);
        p.seek(0);
        assert_eq!(values(&p), [Cell::Num(0)]);
    }
}
