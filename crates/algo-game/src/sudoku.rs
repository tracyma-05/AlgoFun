//! Sudoku to play, on 9×9 and for the first steps on 4×4: puzzles with exactly one solution, notes, and hints that say
//! why.

use algo_steps::Rng;

const MAX_SIDE: usize = 9;
const MAX_CELLS: usize = MAX_SIDE * MAX_SIDE;

pub struct Level {
    pub name: &'static str,
    /// Of the board: 4 or 9.
    pub side: usize,
    /// How many digits are given. Fewer may be impossible to reach without a second solution; then some more stay.
    pub given: usize,
}

pub const LEVELS: [Level; 5] = [
    Level { name: "小白", side: 4, given: 8 },
    Level { name: "入门", side: 9, given: 60 },
    Level { name: "简单", side: 9, given: 42 },
    Level { name: "中等", side: 9, given: 34 },
    Level { name: "困难", side: 9, given: 26 },
];
pub const DEFAULT_LEVEL: usize = 1;
const MAX_UNDO: usize = 500;

/// 0 is an empty cell. A small board only uses the first ones.
type Digits = [u8; MAX_CELLS];

#[derive(Clone, Copy, PartialEq)]
struct Sheet {
    digits: Digits,
    /// Bit `d` for a note of digit `d`.
    notes: [u16; MAX_CELLS],
}

pub struct Sudoku {
    shape: Shape,
    sheet: Sheet,
    given: [bool; MAX_CELLS],
    solution: Digits,
    history: Vec<Sheet>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hint {
    pub at: usize,
    /// `None` when the digit that is there is wrong.
    pub digit: Option<u8>,
    pub why: String,
}

impl Sudoku {
    pub fn new(level: usize, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let level = &LEVELS[level.min(LEVELS.len() - 1)];
        let shape = Shape { side: level.side };
        let mut filling = Filling::new(shape, &[0; MAX_CELLS]);
        filling.search(1, Some(&mut rng));
        let solution = filling.first.unwrap_or([0; MAX_CELLS]);
        let mut digits = solution;
        let mut order: Vec<usize> = (0..shape.cells()).collect();
        rng.shuffle(&mut order);
        let mut left = shape.cells();
        for at in order {
            if left == level.given {
                break;
            }
            let digit = std::mem::take(&mut digits[at]);
            if has_one_solution(shape, &digits) {
                left -= 1;
            } else {
                digits[at] = digit;
            }
        }
        Self { shape, sheet: Sheet { digits, notes: [0; MAX_CELLS] }, given: digits.map(|d| d > 0), solution, history: Vec::new() }
    }

    /// Rows, columns and digits.
    pub fn side(&self) -> usize {
        self.shape.side
    }

    /// Rows and columns of a block.
    pub fn block(&self) -> usize {
        self.shape.block()
    }

    pub fn cells(&self) -> usize {
        self.shape.cells()
    }

    pub fn digit(&self, at: usize) -> u8 {
        self.sheet.digits[at]
    }

    pub fn is_given(&self, at: usize) -> bool {
        self.given[at]
    }

    pub fn has_note(&self, at: usize, digit: u8) -> bool {
        self.sheet.notes[at] >> digit & 1 == 1
    }

    /// Bit `d` for a note of digit `d`.
    pub fn notes(&self, at: usize) -> u16 {
        self.sheet.notes[at]
    }

    pub fn blanks(&self) -> usize {
        self.sheet.digits[..self.cells()].iter().filter(|d| **d == 0).count()
    }

    /// How often a digit is on the board.
    pub fn count(&self, digit: u8) -> usize {
        self.sheet.digits.iter().filter(|d| **d == digit).count()
    }

    pub fn is_solved(&self) -> bool {
        self.sheet.digits == self.solution
    }

    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    /// Whether the same digit is in the same row, column or block.
    pub fn clashes(&self, at: usize) -> bool {
        let digit = self.digit(at);
        digit > 0 && (0..self.cells()).any(|other| self.digit(other) == digit && self.shape.see_each_other(at, other))
    }

    fn change(&mut self, to: Sheet) {
        if to == self.sheet {
            return;
        }
        if self.history.len() == MAX_UNDO {
            self.history.remove(0);
        }
        self.history.push(self.sheet);
        self.sheet = to;
    }

    /// 0 empties the cell. The digit also disappears from the notes of the cells that see it.
    pub fn set(&mut self, at: usize, digit: u8) {
        if at >= self.cells() || self.given[at] || digit as usize > self.side() || self.is_solved() {
            return;
        }
        let mut to = self.sheet;
        to.digits[at] = digit;
        to.notes[at] = 0;
        if digit > 0 {
            for other in (0..self.cells()).filter(|other| self.shape.see_each_other(at, *other)) {
                to.notes[other] &= !(1 << digit);
            }
        }
        self.change(to);
    }

    pub fn toggle_note(&mut self, at: usize, digit: u8) {
        if at < self.cells() && self.digit(at) == 0 && (1..=self.side()).contains(&(digit as usize)) {
            let mut to = self.sheet;
            to.notes[at] ^= 1 << digit;
            self.change(to);
        }
    }

    pub fn undo(&mut self) {
        if let Some(before) = self.history.pop() {
            self.sheet = before;
        }
    }

    /// Back to the puzzle; can be undone.
    pub fn clear(&mut self) {
        let mut digits = self.sheet.digits;
        for (digit, _) in digits.iter_mut().zip(self.given).filter(|(_, given)| !given) {
            *digit = 0;
        }
        self.change(Sheet { digits, notes: [0; MAX_CELLS] });
    }

    pub fn solve(&mut self) {
        self.change(Sheet { digits: self.solution, notes: [0; MAX_CELLS] });
    }

    /// The next step as a person would find it.
    pub fn hint(&self) -> Option<Hint> {
        let side = self.side();
        let place = |at: usize| format!("第 {} 行第 {} 列", at / side + 1, at % side + 1);
        if let Some(at) = (0..self.cells()).find(|at| self.digit(*at) > 0 && self.digit(*at) != self.solution[*at]) {
            return Some(Hint { at, digit: None, why: format!("{}填错了，先改掉它", place(at)) });
        }
        let filling = Filling::new(self.shape, &self.sheet.digits);
        let open = || (0..self.cells()).filter(|at| self.digit(*at) == 0);
        for (unit, cells) in self.shape.units() {
            for digit in 1..=side as u8 {
                let mut fitting = cells.iter().copied().filter(|at| self.digit(*at) == 0 && filling.candidates(*at) >> digit & 1 == 1);
                if let (Some(at), None) = (fitting.next(), fitting.next()) {
                    return Some(Hint { at, digit: Some(digit), why: format!("{}填 {digit}：{unit}里只有这一格能放 {digit}", place(at)) });
                }
            }
        }
        if let Some(at) = open().find(|at| filling.candidates(*at).count_ones() == 1) {
            let digit = self.solution[at];
            return Some(Hint { at, digit: Some(digit), why: format!("{}填 {digit}：其他数字在同行、同列或同宫里都有了", place(at)) });
        }
        let at = open().min_by_key(|at| filling.candidates(*at).count_ones())?;
        let (digit, choices) = (self.solution[at], filling.candidates(at).count_ones());
        Some(Hint { at, digit: Some(digit), why: format!("{}填 {digit}：这一格有 {choices} 种可能，逐个试下去只有 {digit} 走得通", place(at)) })
    }
}

/// Which cells belong together on a board of 4×4 or 9×9.
#[derive(Debug, Clone, Copy)]
struct Shape {
    side: usize,
}

impl Shape {
    fn cells(self) -> usize {
        self.side * self.side
    }

    fn block(self) -> usize {
        if self.side == 4 { 2 } else { 3 }
    }

    fn block_of(self, at: usize) -> usize {
        let (row, column) = (at / self.side, at % self.side);
        row / self.block() * self.block() + column / self.block()
    }

    fn see_each_other(self, a: usize, b: usize) -> bool {
        a != b && (a / self.side == b / self.side || a % self.side == b % self.side || self.block_of(a) == self.block_of(b))
    }

    /// Blocks, rows and columns with their names.
    fn units(self) -> impl Iterator<Item = (String, Vec<usize>)> {
        let unit = move |name: &str, i: usize, of: fn(Self, usize) -> usize| (format!("第 {} {name}", i + 1), (0..self.cells()).filter(|at| of(self, *at) == i).collect());
        let blocks = (0..self.side).map(move |i| unit("宫", i, Self::block_of));
        let rows = (0..self.side).map(move |i| unit("行", i, |shape, at| at / shape.side));
        let columns = (0..self.side).map(move |i| unit("列", i, |shape, at| at % shape.side));
        blocks.chain(rows).chain(columns)
    }
}

fn has_one_solution(shape: Shape, digits: &Digits) -> bool {
    let mut filling = Filling::new(shape, digits);
    filling.search(2, None);
    filling.found == 1
}

/// Backtracking that always goes on with the cell that has the fewest candidates.
struct Filling {
    shape: Shape,
    digits: Digits,
    /// The digits that are in each row, column and block.
    rows: [u16; MAX_SIDE],
    columns: [u16; MAX_SIDE],
    blocks: [u16; MAX_SIDE],
    found: usize,
    first: Option<Digits>,
}

impl Filling {
    fn new(shape: Shape, digits: &Digits) -> Self {
        let mut it = Self { shape, digits: [0; MAX_CELLS], rows: [0; MAX_SIDE], columns: [0; MAX_SIDE], blocks: [0; MAX_SIDE], found: 0, first: None };
        for (at, digit) in digits.iter().enumerate().filter(|(_, d)| **d > 0) {
            it.digits[at] = *digit;
            it.switch(at, *digit);
        }
        it
    }

    fn candidates(&self, at: usize) -> u16 {
        let side = self.shape.side;
        let all = (1 << (side + 1)) - 2;
        !(self.rows[at / side] | self.columns[at % side] | self.blocks[self.shape.block_of(at)]) & all
    }

    /// Puts the digit in, or takes it out again.
    fn switch(&mut self, at: usize, digit: u8) {
        let bit = 1 << digit;
        self.rows[at / self.shape.side] ^= bit;
        self.columns[at % self.shape.side] ^= bit;
        self.blocks[self.shape.block_of(at)] ^= bit;
    }

    /// Stops at `limit` solutions. With a generator, digits are tried in random order.
    fn search(&mut self, limit: usize, mut rng: Option<&mut Rng>) {
        let mut next: Option<(usize, u16)> = None;
        for at in (0..self.shape.cells()).filter(|at| self.digits[*at] == 0) {
            let candidates = self.candidates(at);
            if next.is_none_or(|(_, fewest)| candidates.count_ones() < fewest.count_ones()) {
                next = Some((at, candidates));
                if candidates.count_ones() <= 1 {
                    break;
                }
            }
        }
        let Some((at, candidates)) = next else {
            self.found += 1;
            self.first.get_or_insert(self.digits);
            return;
        };
        let mut order: [u8; MAX_SIDE] = std::array::from_fn(|i| i as u8 + 1);
        if let Some(rng) = rng.as_deref_mut() {
            rng.shuffle(&mut order);
        }
        for digit in order.into_iter().filter(|d| candidates >> d & 1 == 1) {
            self.digits[at] = digit;
            self.switch(at, digit);
            self.search(limit, rng.as_deref_mut());
            self.switch(at, digit);
            self.digits[at] = 0;
            if self.found >= limit {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puzzles_have_one_solution_and_the_wanted_size() {
        for (level, Level { side, given: wanted, .. }) in LEVELS.iter().enumerate() {
            for seed in 0..15 {
                let game = Sudoku::new(level, seed);
                let given = game.cells() - game.blanks();
                assert_eq!(game.cells(), side * side);
                assert!(has_one_solution(game.shape, &game.sheet.digits));
                assert!((*wanted..wanted + 4).contains(&given), "{given} given");
                assert!((0..game.cells()).all(|at| !game.clashes(at)));
            }
        }
    }

    #[test]
    fn hints_lead_to_the_solution() {
        for (level, seed) in [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5)] {
            let mut game = Sudoku::new(level, seed);
            while let Some(hint) = game.hint() {
                let digit = hint.digit.expect("nothing is wrong");
                assert_eq!((game.digit(hint.at), digit), (0, game.solution[hint.at]), "{}", hint.why);
                game.set(hint.at, digit);
            }
            assert!(game.is_solved());
            let done = game.sheet.digits;
            game.set((0..game.cells()).find(|at| !game.is_given(*at)).unwrap(), 0);
            assert_eq!(game.sheet.digits, done, "nothing changes after the end");
        }
    }

    #[test]
    fn beginners_never_have_to_try() {
        for (level, seed) in (0..2).flat_map(|level| (0..60).map(move |seed| (level, seed))) {
            let mut game = Sudoku::new(level, seed);
            while let Some(hint) = game.hint() {
                assert!(!hint.why.contains("种可能"), "{seed}: {}", hint.why);
                game.set(hint.at, hint.digit.unwrap());
            }
        }
    }

    #[test]
    fn a_wrong_digit_is_pointed_out() {
        let mut game = Sudoku::new(1, 7);
        let at = (0..game.cells()).find(|at| !game.is_given(*at)).unwrap();
        let wrong = game.solution[at] % 9 + 1;
        game.set(at, wrong);
        assert!(game.hint().is_some_and(|h| h.at == at && h.digit.is_none()));
        let twin = (0..game.cells()).find(|other| game.shape.see_each_other(at, *other) && !game.is_given(*other)).unwrap();
        game.set(twin, wrong);
        assert!(game.clashes(at) && game.clashes(twin));
    }

    #[test]
    fn notes_follow_the_digits_and_everything_can_be_undone() {
        let mut game = Sudoku::new(3, 5);
        let at = (0..game.cells()).find(|at| !game.is_given(*at)).unwrap();
        let twin = (0..game.cells()).find(|other| game.shape.see_each_other(at, *other) && !game.is_given(*other)).unwrap();
        game.toggle_note(at, 4);
        game.toggle_note(twin, 4);
        game.toggle_note(twin, 6);
        game.set(at, 4);
        assert!(!game.has_note(at, 4) && !game.has_note(twin, 4) && game.has_note(twin, 6));
        game.undo();
        assert!(game.digit(at) == 0 && game.has_note(at, 4) && game.has_note(twin, 4));
        game.solve();
        assert!(game.is_solved());
        game.clear();
        assert_eq!(game.blanks(), game.given.iter().filter(|g| !**g).count());
        while game.can_undo() {
            game.undo();
        }
        assert!(game.sheet.notes == [0; MAX_CELLS]);
        let given = (0..game.cells()).find(|at| game.is_given(*at)).unwrap();
        game.set(given, 0);
        assert!(!game.can_undo(), "given digits stay");
    }

    #[test]
    fn the_small_board_takes_only_its_own_digits() {
        let mut game = Sudoku::new(0, 3);
        assert_eq!((game.side(), game.block(), game.cells(), game.blanks()), (4, 2, 16, 8));
        assert!(game.solution[..16].iter().all(|d| (1..=4).contains(d)) && game.solution[16..].iter().all(|d| *d == 0));
        let at = (0..game.cells()).find(|at| !game.is_given(*at)).unwrap();
        game.set(at, 5);
        game.toggle_note(at, 5);
        game.set(16, 1);
        assert!(!game.can_undo());
        game.solve();
        assert!(game.is_solved() && game.blanks() == 0);
    }

    #[test]
    fn the_history_is_limited() {
        let mut game = Sudoku::new(0, 1);
        let at = (0..game.cells()).find(|at| !game.is_given(*at)).unwrap();
        (0..MAX_UNDO + 20).for_each(|_| game.toggle_note(at, 1));
        assert_eq!(game.history.len(), MAX_UNDO);
    }
}
