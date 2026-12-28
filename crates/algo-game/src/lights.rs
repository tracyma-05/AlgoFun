//! Lights out: pressing a lamp switches it and its neighbours, and all of them have to be dark in the end.
//!
//! Pressing twice changes nothing and the order does not matter, so a solution is a set of lamps: one equation per
//! lamp, with sums modulo 2.

use algo_steps::Rng;

pub const MIN_SIDE: usize = 3;
pub const MAX_SIDE: usize = 9;

/// One bit per lamp, row after row.
type Lamps = u128;

#[derive(Debug, Clone)]
pub struct Lights {
    pub side: usize,
    pub presses: usize,
    lit: Lamps,
    start: Lamps,
}

impl Lights {
    /// Starts from a dark board and presses lamps at random, so that there always is a solution.
    pub fn new(side: usize, seed: u64) -> Self {
        let side = side.clamp(MIN_SIDE, MAX_SIDE);
        let mut rng = Rng::new(seed);
        let mut lit = 0;
        while lit == 0 {
            lit = (0..side * side).filter(|_| rng.below(2) == 1).fold(0, |lit, at| lit ^ switched_by(side, at));
        }
        Self { side, presses: 0, lit, start: lit }
    }

    pub fn lamps(&self) -> usize {
        self.side * self.side
    }

    pub fn is_lit(&self, at: usize) -> bool {
        self.lit >> at & 1 == 1
    }

    pub fn is_done(&self) -> bool {
        self.lit == 0
    }

    pub fn press(&mut self, at: usize) {
        if at < self.lamps() && !self.is_done() {
            self.lit ^= switched_by(self.side, at);
            self.presses += 1;
        }
    }

    pub fn restart(&mut self) {
        (self.lit, self.presses) = (self.start, 0);
    }

    /// The fewest lamps that have to be pressed from here.
    pub fn solution(&self) -> Vec<usize> {
        fewest_presses(self.side, self.lit).unwrap_or_default()
    }
}

fn switched_by(side: usize, at: usize) -> Lamps {
    let (row, column) = (at / side, at % side);
    let mut lamps = 1 << at;
    if row > 0 {
        lamps |= 1 << (at - side);
    }
    if row + 1 < side {
        lamps |= 1 << (at + side);
    }
    if column > 0 {
        lamps |= 1 << (at - 1);
    }
    if column + 1 < side {
        lamps |= 1 << (at + 1);
    }
    lamps
}

/// Gaussian elimination modulo 2. `None` when these lamps cannot all be switched off.
fn fewest_presses(side: usize, lit: Lamps) -> Option<Vec<usize>> {
    let n = side * side;
    // Lamp i is switched by exactly the presses that press i would switch. The bit after the last press is the sum.
    let sum = 1 << n;
    let mut equations: Vec<Lamps> = (0..n).map(|i| switched_by(side, i) | if lit >> i & 1 == 1 { sum } else { 0 }).collect();
    let mut pivots = Vec::with_capacity(n);
    let mut free = Vec::new();
    for press in 0..n {
        let used = pivots.len();
        let Some(found) = (used..n).find(|i| equations[*i] >> press & 1 == 1) else {
            free.push(press);
            continue;
        };
        equations.swap(used, found);
        let pivot = equations[used];
        for (i, equation) in equations.iter_mut().enumerate() {
            if i != used && *equation >> press & 1 == 1 {
                *equation ^= pivot;
            }
        }
        pivots.push(press);
    }
    if equations[pivots.len()..].contains(&sum) {
        return None;
    }
    // Every choice of the free presses gives a solution. There are at most 8 of them up to 9×9.
    let solutions = (0..1u32 << free.len()).map(|choice| {
        let chosen = free.iter().enumerate().filter(|(i, _)| choice >> i & 1 == 1).fold(0, |bits: Lamps, (_, press)| bits | 1 << press);
        pivots.iter().zip(&equations).fold(chosen, |bits, (press, equation)| {
            let is_pressed = (equation & sum != 0) ^ ((equation & chosen).count_ones() % 2 == 1);
            bits | Lamps::from(is_pressed) << press
        })
    });
    let best = solutions.min_by_key(|s| s.count_ones())?;
    Some((0..n).filter(|i| best >> i & 1 == 1).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_switches_the_lamp_and_its_neighbours() {
        assert_eq!(switched_by(3, 4), 0b010_111_010);
        assert_eq!(switched_by(3, 0), 0b000_001_011);
        assert_eq!(switched_by(3, 5), 0b100_110_100);
    }

    #[test]
    fn every_game_can_be_solved_as_shown() {
        for side in MIN_SIDE..=MAX_SIDE {
            for seed in 0..30 {
                let mut game = Lights::new(side, seed);
                let solution = game.solution();
                assert!(!game.is_done() && !solution.is_empty());
                for (done, at) in solution.iter().enumerate() {
                    assert_eq!(game.solution().len(), solution.len() - done);
                    game.press(*at);
                }
                assert!(game.is_done() && game.solution().is_empty());
                game.press(0);
                assert_eq!(game.presses, solution.len(), "nothing changes after the end");
                game.restart();
                assert_eq!((game.solution(), game.presses), (solution, 0));
            }
        }
    }

    #[test]
    fn no_shorter_solution_exists() {
        for lit in 1..1 << 9 {
            let shortest = (0u32..1 << 9).filter(|set| (0..9).filter(|i| set >> i & 1 == 1).fold(0, |all, i| all ^ switched_by(3, i)) == lit).map(u32::count_ones).min();
            assert_eq!(fewest_presses(3, lit).map(|s| s.len() as u32), shortest);
        }
    }

    #[test]
    fn a_single_lamp_in_the_corner_of_five_by_five_cannot_be_switched_off() {
        assert_eq!(fewest_presses(5, 1), None);
        // Two free presses: a quarter of all positions can be solved, in four ways each.
        let mut rng = Rng::new(1);
        let solvable = (0..4000).filter(|_| fewest_presses(5, Lamps::from(rng.next() & ((1 << 25) - 1))).is_some()).count();
        assert!((850..1150).contains(&solvable), "{solvable}");
    }
}
