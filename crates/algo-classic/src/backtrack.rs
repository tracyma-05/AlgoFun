//! Backtracking and recursion.

use algo_steps::input::{number, numbers};
use crate::method::{Input, Method, Outcome};
use algo_steps::trace::{Cell, MAX_STEPS, Mark, Panel, Recorder};
use algo_steps::{Role, cells};

const SUDOKU: &str = "530070000 600195000 098000060 800060003 400803001 700020006 060000280 000419005 000080079";

pub const METHODS: &[Method] = &[
    Method {
        id: "backtrack.queens",
        inputs: &[Input { label: "棋盘大小", value: "8", hint: "4–10" }, Input { label: "求几个解", value: "1", hint: "1–100" }],
        legend: &[(Role::Active, "正在尝试"), (Role::Done, "已放的皇后"), (Role::Fail, "冲突的皇后"), (Role::Path, "一个解")],
        run: queens,
    },
    Method {
        id: "backtrack.sudoku",
        inputs: &[Input { label: "题目", value: SUDOKU, hint: "81 个数字，0 或 . 表示空格，可以用空格分行" }],
        legend: &[(Role::Active, "正在填"), (Role::Range, "题目给出的数"), (Role::Fail, "退回"), (Role::Done, "完成")],
        run: sudoku,
    },
    Method {
        id: "backtrack.permutations",
        inputs: &[Input { label: "元素", value: "1 2 3 4", hint: "1–5 个不同的整数" }],
        legend: &[(Role::Done, "已固定"), (Role::Active, "正在交换"), (Role::Other, "交换的另一方"), (Role::Path, "新的排列")],
        run: permutations,
    },
    Method {
        id: "backtrack.knight",
        inputs: &[
            Input { label: "棋盘大小", value: "8", hint: "5–12" },
            Input { label: "起始行", value: "0", hint: "从 0 开始" },
            Input { label: "起始列", value: "0", hint: "从 0 开始" },
        ],
        legend: &[(Role::Active, "马的位置"), (Role::Other, "可以走的格子"), (Role::Best, "出路最少的格子"), (Role::Done, "走过"), (Role::Fail, "退回")],
        run: knight,
    },
    Method {
        id: "backtrack.hanoi",
        inputs: &[Input { label: "盘子数", value: "5", hint: "1–8" }],
        legend: &[(Role::Active, "刚移动的盘子"), (Role::Done, "已到目标柱")],
        run: hanoi,
    },
];

fn cut_off() -> String {
    format!("步骤太多，只记录了前 {MAX_STEPS} 步")
}

struct Queens {
    r: Recorder,
    n: usize,
    /// The column of the queen in each row so far.
    placed: Vec<usize>,
    wanted: usize,
    found: usize,
}

impl Queens {
    fn show(&mut self, note: &'static str, values: &[Cell], extra: &[Mark]) {
        let mut marks: Vec<Mark> = self.placed.iter().enumerate().map(|(row, column)| Mark::at(0, Role::Done, row * self.n + column)).collect();
        marks.extend_from_slice(extra);
        self.r.step(note, values, &marks);
    }

    /// Whether the search is over.
    fn place(&mut self) -> bool {
        let row = self.placed.len();
        if row == self.n {
            self.found += 1;
            let marks: Vec<Mark> = self.placed.iter().enumerate().map(|(row, column)| Mark::at(0, Role::Path, row * self.n + column)).collect();
            self.r.step("第 {} 个解", cells![self.found], &marks);
            return self.found == self.wanted;
        }
        for column in 0..self.n {
            if self.r.is_full() {
                return true;
            }
            self.r.count_compare();
            let cell = row * self.n + column;
            let clash = self.placed.iter().enumerate().find(|(r, c)| **c == column || row - r == column.abs_diff(**c)).map(|(r, c)| r * self.n + c);
            if let Some(other) = clash {
                self.show("({}, {}) 会被 ({}, {}) 攻击", cells![row, column, other / self.n, other % self.n], &[Mark::at(0, Role::Fail, other), Mark::at(0, Role::Active, cell)]);
                continue;
            }
            self.r.set(0, cell, '♛');
            self.show("在 ({}, {}) 放皇后", cells![row, column], &[Mark::at(0, Role::Active, cell)]);
            self.placed.push(column);
            if self.place() {
                return true;
            }
            self.placed.pop();
            self.r.set(0, cell, Cell::Empty);
            self.show("走不下去或已求出解，拿走 ({}, {})", cells![row, column], &[Mark::at(0, Role::Active, cell)]);
        }
        false
    }
}

fn heads(n: usize) -> Vec<String> {
    (0..n).map(|i| i.to_string()).collect()
}

fn queens(inputs: &[&str]) -> Outcome {
    let n = number(inputs[0], "棋盘大小", 4..=10)? as usize;
    let wanted = number(inputs[1], "求几个解", 1..=100)? as usize;
    let mut q = Queens { r: Recorder::new(vec![Panel::grid("棋盘", n, n).heads(heads(n), heads(n))]), n, placed: Vec::new(), wanted, found: 0 };
    q.place();
    let tries = q.r.compares();
    let note = if q.r.is_full() { format!("；{}", cut_off()) } else if q.found < wanted { "，这是全部的解".to_string() } else { String::new() };
    Ok((q.r, format!("找到 {} 个解，尝试了 {tries} 个位置{note}", q.found)))
}

struct Sudoku {
    r: Recorder,
    given: Vec<Mark>,
}

impl Sudoku {
    fn show(&mut self, note: &'static str, values: &[Cell], mark: Mark) {
        let mut marks = self.given.clone();
        marks.push(mark);
        self.r.step(note, values, &marks);
    }

    fn fits(&self, cell: usize, digit: i32) -> bool {
        let (row, column) = (cell / 9, cell % 9);
        let corner = row / 3 * 27 + column / 3 * 3;
        (0..9).all(|i| [row * 9 + i, i * 9 + column, corner + i / 3 * 9 + i % 3].into_iter().all(|c| c == cell || self.r.num(0, c) != digit))
    }

    fn solve(&mut self) -> bool {
        let Some(cell) = (0..81).find(|c| self.r.get(0, *c) == Cell::Empty) else { return true };
        for digit in 1..=9 {
            self.r.count_compare();
            if !self.fits(cell, digit) {
                continue;
            }
            self.r.set(0, cell, digit);
            self.show("第 {} 行第 {} 列填 {}", cells![cell / 9 + 1, cell % 9 + 1, digit], Mark::at(0, Role::Active, cell));
            if self.r.is_full() || self.solve() {
                return true;
            }
            self.r.set(0, cell, Cell::Empty);
            self.show("第 {} 行第 {} 列的 {} 走不通，退回", cells![cell / 9 + 1, cell % 9 + 1, digit], Mark::at(0, Role::Fail, cell));
        }
        false
    }
}

fn sudoku(inputs: &[&str]) -> Outcome {
    let digits: Vec<i32> = inputs[0]
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| if c == '.' { Ok(0) } else { c.to_digit(10).map(|d| d as i32).ok_or(format!("题目：“{c}”不是数字")) })
        .collect::<Result<_, _>>()?;
    if digits.len() != 81 {
        return Err(format!("题目：需要 81 个数字，现在是 {} 个", digits.len()));
    }
    let heads = || (1..=9).map(|i| i.to_string());
    let mut panel = Panel::grid("数独", 9, 9).heads(heads(), heads()).blocks(3);
    let mut given = Vec::new();
    for (i, digit) in digits.iter().enumerate().filter(|(_, d)| **d > 0) {
        panel.cells[i] = Cell::Num(*digit);
        given.push(Mark::at(0, Role::Range, i));
    }
    let mut s = Sudoku { r: Recorder::new(vec![panel]), given };
    if let Some(i) = (0..81).find(|i| digits[*i] > 0 && !s.fits(*i, digits[*i])) {
        return Err(format!("题目：第 {} 行第 {} 列的 {} 与别的数冲突", i / 9 + 1, i % 9 + 1, digits[i]));
    }
    let blanks = 81 - s.given.len();
    let solved = s.solve();
    let tries = s.r.compares();
    if s.r.is_full() {
        return Ok((s.r, cut_off()));
    }
    if !solved {
        return Ok((s.r, format!("无解，共尝试 {tries} 次")));
    }
    s.r.step("解完了", &[], &[Mark::span(0, Role::Done, 0, 81)]);
    Ok((s.r, format!("填好 {blanks} 个空格，共尝试 {tries} 次")))
}

struct Permutations {
    r: Recorder,
    n: usize,
    per_row: usize,
    found: usize,
}

impl Permutations {
    fn fix(&mut self, at: usize) {
        let n = self.n;
        if at == n {
            let start = self.found / self.per_row * (self.per_row * (n + 1) - 1) + self.found % self.per_row * (n + 1);
            for i in 0..n {
                let value = self.r.get(0, i);
                self.r.set(1, start + i, value);
            }
            self.found += 1;
            self.r.step("得到第 {} 个排列", cells![self.found], &[Mark::span(0, Role::Done, 0, n), Mark::span(1, Role::Path, start, start + n)]);
            return;
        }
        for i in at..n {
            let marks = [Mark::span(0, Role::Done, 0, at), Mark::at(0, Role::Other, i), Mark::at(0, Role::Active, at)];
            self.r.swap(0, at, i);
            self.r.step("固定第 {} 个：用 {}", cells![at + 1, self.r.num(0, at)], &marks);
            self.fix(at + 1);
            if at != i {
                self.r.swap(0, at, i);
                self.r.step("换回 [{}] 和 [{}]", cells![at, i], &marks);
            }
        }
    }
}

fn permutations(inputs: &[&str]) -> Outcome {
    let values = numbers(inputs[0], "元素", 1..=5, -99..=99)?;
    let n = values.len();
    if (1..n).any(|i| values[..i].contains(&values[i])) {
        return Err("元素：不能重复".to_string());
    }
    let total: usize = (1..=n).product();
    let per_row = [1, 2, 3, 6, 10][n - 1];
    let mut p = Permutations {
        r: Recorder::new(vec![
            Panel::array("元素", values.iter().map(|v| Cell::Num(*v)).collect(), n),
            Panel::grid("已得到的排列", total.div_ceil(per_row), per_row * (n + 1) - 1),
        ]),
        n,
        per_row,
        found: 0,
    };
    p.fix(0);
    Ok((p.r, format!("{n} 个元素共有 {total} 种排列")))
}

const JUMPS: [(isize, isize); 8] = [(1, 2), (2, 1), (2, -1), (1, -2), (-1, -2), (-2, -1), (-2, 1), (-1, 2)];

struct Knight {
    r: Recorder,
    n: usize,
    done: Vec<usize>,
}

impl Knight {
    fn free_from(&self, cell: usize) -> Vec<usize> {
        let (row, column) = (cell / self.n, cell % self.n);
        JUMPS
            .iter()
            .filter_map(|(dr, dc)| {
                let (r, c) = (row.checked_add_signed(*dr)?, column.checked_add_signed(*dc)?);
                (r < self.n && c < self.n).then_some(r * self.n + c)
            })
            .filter(|c| self.r.get(0, *c) == Cell::Empty)
            .collect()
    }

    fn show(&mut self, note: &'static str, values: &[Cell], extra: &[Mark]) {
        let mut marks: Vec<Mark> = self.done.iter().map(|c| Mark::at(0, Role::Done, *c)).collect();
        marks.extend_from_slice(extra);
        self.r.step(note, values, &marks);
    }

    fn walk(&mut self, cell: usize) -> bool {
        self.done.push(cell);
        self.r.set(0, cell, self.done.len());
        let count = self.done.len();
        if count == self.n * self.n {
            self.show("第 {} 步，走完了", cells![count], &[Mark::at(0, Role::Active, cell)]);
            return true;
        }
        // Warnsdorff's rule: the square with the fewest ways on first. Without it this can take years.
        let mut next: Vec<(usize, usize)> = self.free_from(cell).into_iter().map(|c| (self.free_from(c).len(), c)).collect();
        next.sort_unstable();
        self.r.count_compare();
        let mut marks: Vec<Mark> = next.iter().enumerate().map(|(i, (_, c))| Mark::at(0, if i == 0 { Role::Best } else { Role::Other }, *c)).collect();
        marks.push(Mark::at(0, Role::Active, cell));
        let ways = next.first().map_or(0, |(ways, _)| *ways);
        self.show("第 {} 步在 ({}, {})，下一格最少还有 {} 条出路", cells![count, cell / self.n, cell % self.n, ways], &marks);
        for (_, c) in next {
            if self.r.is_full() || self.walk(c) {
                return true;
            }
        }
        self.done.pop();
        self.r.set(0, cell, Cell::Empty);
        self.show("({}, {}) 走不通，退回", cells![cell / self.n, cell % self.n], &[Mark::at(0, Role::Fail, cell)]);
        false
    }
}

fn knight(inputs: &[&str]) -> Outcome {
    let n = number(inputs[0], "棋盘大小", 5..=12)?;
    let row = number(inputs[1], "起始行", 0..=n - 1)?;
    let column = number(inputs[2], "起始列", 0..=n - 1)?;
    if n % 2 == 1 && (row + column) % 2 == 1 {
        return Err("奇数大小的棋盘要从行列之和为偶数的格子出发，否则无解".to_string());
    }
    let n = n as usize;
    let mut k = Knight { r: Recorder::new(vec![Panel::grid("棋盘（数字是第几步）", n, n).heads(heads(n), heads(n))]), n, done: Vec::new() };
    let solved = k.walk(row as usize * n + column as usize);
    let result = if k.r.is_full() { cut_off() } else if solved { format!("走遍了 {} 个格子", n * n) } else { "从这里出发没有解".to_string() };
    Ok((k.r, result))
}

struct Hanoi {
    r: Recorder,
    n: usize,
    /// The disks on each peg, the largest first.
    pegs: [Vec<usize>; 3],
    moves: usize,
}

impl Hanoi {
    fn width(&self) -> usize {
        2 * self.n - 1
    }

    fn columns(&self) -> usize {
        3 * self.width() + 2
    }

    /// The cells of a disk that lies `height` above the ground.
    fn cells_of(&self, peg: usize, height: usize, disk: usize) -> (usize, usize) {
        let row = (self.n - 1 - height) * self.columns();
        let center = peg * (self.width() + 1) + self.n - 1;
        (row + center + 1 - disk, row + center + disk)
    }

    fn paint(&mut self, peg: usize, height: usize, disk: usize, cell: Cell) -> (usize, usize) {
        let (from, to) = self.cells_of(peg, height, disk);
        for i in from..to {
            self.r.set(0, i, cell);
        }
        (from, to)
    }

    fn shift(&mut self, count: usize, from: usize, to: usize, spare: usize) {
        if count == 0 {
            return;
        }
        self.shift(count - 1, from, spare, to);
        if let Some(disk) = self.pegs[from].pop() {
            self.paint(from, self.pegs[from].len(), disk, Cell::Empty);
            let (start, end) = self.paint(to, self.pegs[to].len(), disk, Cell::from(disk));
            self.pegs[to].push(disk);
            self.moves += 1;
            let settled = self.pegs[2].iter().enumerate().take_while(|(i, d)| **d == self.n - i).map(|(i, d)| self.cells_of(2, i, *d));
            let mut marks: Vec<Mark> = settled.map(|(a, b)| Mark::span(0, Role::Done, a, b)).collect();
            marks.push(Mark::span(0, Role::Active, start, end));
            let name = |peg: usize| (b'A' + peg as u8) as char;
            self.r.step("第 {} 次：盘子 {} 从 {} 到 {}", cells![self.moves, disk, name(from), name(to)], &marks);
        }
        self.shift(count - 1, spare, to, from);
    }
}

fn hanoi(inputs: &[&str]) -> Outcome {
    let n = number(inputs[0], "盘子数", 1..=8)? as usize;
    let mut h = Hanoi { r: Recorder::new(Vec::new()), n, pegs: [(1..=n).rev().collect(), Vec::new(), Vec::new()], moves: 0 };
    let columns = h.columns();
    let mut names = vec![String::new(); columns];
    for (peg, name) in ["A", "B", "C"].into_iter().enumerate() {
        names[peg * (h.width() + 1) + n - 1] = name.to_string();
    }
    let mut panel = Panel::grid("三根柱子", n, columns).heads([], names);
    for (height, disk) in h.pegs[0].iter().enumerate() {
        let (from, to) = h.cells_of(0, height, *disk);
        panel.cells[from..to].fill(Cell::from(*disk));
    }
    h.r = Recorder::new(vec![panel]);
    h.shift(n, 0, 2, 1);
    Ok((h.r, format!("{n} 个盘子移动了 {} 次（2ⁿ − 1）", h.moves)))
}

#[cfg(test)]
mod tests {
    use super::SUDOKU;
    use crate::method::tests::{end, run};
    use algo_steps::trace::Cell;

    #[test]
    fn queens_are_counted_correctly() {
        for (n, count) in [(4, 2), (5, 10), (6, 4), (7, 40), (8, 92)] {
            let result = run("backtrack.queens", &[&n.to_string(), "100"]).result;
            assert!(result.starts_with(&format!("找到 {count} 个解")) && result.ends_with("全部的解"), "{result}");
        }
        assert!(run("backtrack.queens", &["10", "1"]).result.starts_with("找到 1 个解"));
    }

    #[test]
    fn a_sudoku_is_solved_and_a_wrong_one_refused() {
        let cells = end(&run("backtrack.sudoku", &[SUDOKU]), 0);
        for i in 0..9 {
            let mut row: Vec<String> = cells[i * 9..i * 9 + 9].iter().map(Cell::to_string).collect();
            row.sort();
            assert_eq!(row.concat(), "123456789");
        }
        let twice = format!("55{}", "0".repeat(79));
        assert!(crate::method::find("backtrack.sudoku").unwrap().run(&[&twice]).is_err());
    }

    #[test]
    fn a_hard_sudoku_stops_at_the_limit() {
        // Made to be slow for a search that fills the first free cell.
        let hard = "000000000000003085001020000000507000004000100090000000500000073002010000000040009";
        assert!(run("backtrack.sudoku", &[hard]).result.starts_with("步骤太多"));
    }

    #[test]
    fn the_knight_visits_every_square() {
        for (n, row, column) in [(5, 0, 0), (6, 3, 2), (8, 0, 0), (8, 7, 3), (12, 5, 5)] {
            let trace = run("backtrack.knight", &[&n.to_string(), &row.to_string(), &column.to_string()]);
            assert_eq!(trace.result, format!("走遍了 {} 个格子", n * n));
            let mut cells = end(&trace, 0);
            cells.sort_by_key(|c| if let Cell::Num(i) = c { *i } else { 0 });
            assert_eq!(cells, (1..=n * n).map(Cell::Num).collect::<Vec<_>>());
        }
        assert!(crate::method::find("backtrack.knight").unwrap().run(&["5", "0", "1"]).is_err());
    }

    #[test]
    fn every_disk_arrives() {
        let trace = run("backtrack.hanoi", &["4"]);
        assert_eq!((trace.result.contains("15 次"), trace.len()), (true, 16));
        let cells = end(&trace, 0);
        assert!(cells.iter().enumerate().all(|(i, c)| *c == Cell::Empty || i % 23 >= 16), "{cells:?}");
    }

    #[test]
    fn permutations_are_all_different() {
        let trace = run("backtrack.permutations", &["1 2 3 4"]);
        let cells = end(&trace, 1);
        let mut found: Vec<String> = cells.chunks(29).flat_map(|row| row.chunks(5).map(|p| p.iter().map(Cell::to_string).collect())).collect();
        found.sort();
        found.dedup();
        assert_eq!((found.len(), found[0].as_str()), (24, "1234"));
    }
}
