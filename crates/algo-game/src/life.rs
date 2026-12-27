//! Conway's game of life on a field whose edges are joined.

use algo_steps::Rng;

pub struct Life {
    pub rows: usize,
    pub columns: usize,
    alive: Vec<bool>,
    /// The next generation is written here, then the two are swapped.
    next: Vec<bool>,
    pub generation: u64,
}

pub struct Pattern {
    pub label: &'static str,
    /// `#` is alive.
    pub rows: &'static [&'static str],
}

pub const PATTERNS: &[Pattern] = &[
    Pattern { label: "滑翔机", rows: &[".#.", "..#", "###"] },
    Pattern { label: "轻量级飞船", rows: &[".#..#", "#....", "#...#", "####."] },
    Pattern {
        label: "脉冲星",
        rows: &[
            "..###...###..",
            ".............",
            "#....#.#....#",
            "#....#.#....#",
            "#....#.#....#",
            "..###...###..",
            ".............",
            "..###...###..",
            "#....#.#....#",
            "#....#.#....#",
            "#....#.#....#",
            ".............",
            "..###...###..",
        ],
    },
    Pattern { label: "R 五连块", rows: &[".##", "##.", ".#."] },
    Pattern { label: "橡子", rows: &[".#.....", "...#...", "##..###"] },
    Pattern {
        label: "高斯帕滑翔机枪",
        rows: &[
            "........................#...........",
            "......................#.#...........",
            "............##......##............##",
            "...........#...#....##............##",
            "##........#.....#...##..............",
            "##........#...#.##....#.#...........",
            "..........#.....#.......#...........",
            "...........#...#....................",
            "............##......................",
        ],
    },
];

impl Life {
    pub fn new(rows: usize, columns: usize) -> Self {
        let (rows, columns) = (rows.max(3), columns.max(3));
        Self { rows, columns, alive: vec![false; rows * columns], next: vec![false; rows * columns], generation: 0 }
    }

    pub fn cells(&self) -> &[bool] {
        &self.alive
    }

    pub fn count(&self) -> usize {
        self.alive.iter().filter(|c| **c).count()
    }

    pub fn set(&mut self, row: usize, column: usize, alive: bool) {
        if row < self.rows && column < self.columns {
            self.alive[row * self.columns + column] = alive;
        }
    }

    pub fn clear(&mut self) {
        self.alive.fill(false);
        self.generation = 0;
    }

    pub fn scatter(&mut self, share: f64, seed: u64) {
        let mut rng = Rng::new(seed);
        self.alive.iter_mut().for_each(|c| *c = rng.unit() < share);
        self.generation = 0;
    }

    /// Clears the field and puts the pattern in its middle.
    pub fn place(&mut self, pattern: &Pattern) {
        self.clear();
        let width = pattern.rows.first().map_or(0, |r| r.len());
        let (top, left) = (self.rows.saturating_sub(pattern.rows.len()) / 2, self.columns.saturating_sub(width) / 2);
        for (r, row) in pattern.rows.iter().enumerate() {
            row.bytes().enumerate().filter(|(_, c)| *c == b'#').for_each(|(c, _)| self.set(top + r, left + c, true));
        }
    }

    pub fn step(&mut self) {
        let (rows, columns) = (self.rows, self.columns);
        for row in 0..rows {
            let lines = [(row + rows - 1) % rows, row, (row + 1) % rows].map(|r| &self.alive[r * columns..(r + 1) * columns]);
            let out = &mut self.next[row * columns..(row + 1) * columns];
            let sum = |column: usize| lines.iter().filter(|l| l[column]).count();
            let (mut before, mut here) = (sum(columns - 1), sum(0));
            for column in 0..columns {
                let after = sum(if column + 1 == columns { 0 } else { column + 1 });
                let alive = lines[1][column];
                let near = before + here + after - usize::from(alive);
                out[column] = near == 3 || (alive && near == 2);
                (before, here) = (here, after);
            }
        }
        std::mem::swap(&mut self.alive, &mut self.next);
        self.generation += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn places(life: &Life) -> Vec<usize> {
        (0..life.alive.len()).filter(|i| life.alive[*i]).collect()
    }

    #[test]
    fn a_glider_moves_and_comes_back_around_the_edge() {
        let mut life = Life::new(12, 12);
        life.place(&PATTERNS[0]);
        let start = places(&life);
        (0..4).for_each(|_| life.step());
        assert_eq!(places(&life), start.iter().map(|i| i + 13).collect::<Vec<_>>());
        (4..48).for_each(|_| life.step());
        assert_eq!((places(&life), life.generation), (start, 48));
    }

    #[test]
    fn a_pulsar_repeats_and_a_gun_grows() {
        let mut life = Life::new(30, 30);
        life.place(&PATTERNS[2]);
        let start = places(&life);
        (0..3).for_each(|_| life.step());
        assert_eq!(places(&life), start);
        let mut gun = Life::new(80, 120);
        gun.place(&PATTERNS[5]);
        assert_eq!(gun.count(), 36);
        (0..60).for_each(|_| gun.step());
        assert_eq!(gun.count(), 36 + 2 * 5);
    }

    #[test]
    fn patterns_are_rectangles() {
        for pattern in PATTERNS {
            assert!(pattern.rows.iter().all(|r| r.len() == pattern.rows[0].len()), "{}", pattern.label);
        }
    }
}
