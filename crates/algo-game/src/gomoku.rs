//! Five in a row on 15×15, without restrictions for the first player, and a computer player: minimax with alpha-beta
//! pruning.

use algo_steps::Rng;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};

pub const SIDE: usize = 15;
pub const CELLS: usize = SIDE * SIDE;
const FIVE: usize = 5;

/// How many moves the computer looks ahead. With 0 it only completes and stops rows of four, and otherwise plays any
/// of the moves worth trying.
pub const LEVELS: [(&str, usize); 4] = [("入门", 0), ("初级", 1), ("中级", 3), ("高级", 6)];
pub const DEFAULT_LEVEL: usize = 0;

const DIRECTIONS: [(isize, isize); 4] = [(0, 1), (1, 0), (1, 1), (1, -1)];

fn along(at: usize, (rows, columns): (isize, isize), by: isize) -> Option<usize> {
    let (row, column) = ((at / SIDE) as isize + rows * by, (at % SIDE) as isize + columns * by);
    let on_board = 0..SIDE as isize;
    (on_board.contains(&row) && on_board.contains(&column)).then(|| row as usize * SIDE + column as usize)
}

/// The moves of a game. Black, the first player, has the even ones.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Gomoku {
    moves: Vec<usize>,
    line: Vec<usize>,
}

impl Gomoku {
    /// `None` if one of the moves is not allowed.
    pub fn from_moves(moves: &[usize]) -> Option<Self> {
        let mut game = Self::default();
        moves.iter().all(|at| game.play(*at)).then_some(game)
    }

    pub fn moves(&self) -> &[usize] {
        &self.moves
    }

    /// Five stones or more in a row, once somebody has them.
    pub fn line(&self) -> &[usize] {
        &self.line
    }

    pub fn is_over(&self) -> bool {
        !self.line.is_empty() || self.moves.len() == CELLS
    }

    /// Whether the move was allowed.
    pub fn play(&mut self, at: usize) -> bool {
        if at >= CELLS || self.is_over() || self.moves.contains(&at) {
            return false;
        }
        self.moves.push(at);
        let own: Vec<usize> = self.moves.iter().rev().step_by(2).copied().collect();
        let reach = |direction, sign: isize| (1..).map_while(move |i| along(at, direction, i * sign)).take_while(|cell| own.contains(cell)).collect::<Vec<_>>();
        self.line = DIRECTIONS
            .iter()
            .map(|direction| {
                let mut line = reach(*direction, -1);
                line.reverse();
                line.push(at);
                line.extend(reach(*direction, 1));
                line
            })
            .find(|line| line.len() >= FIVE)
            .unwrap_or_default();
        true
    }

    pub fn undo(&mut self) {
        self.moves.pop();
        self.line.clear();
    }
}

/// What the computer found, and how much work it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thought {
    pub at: usize,
    /// The moves that were compared, the most promising first.
    pub considered: Vec<usize>,
    /// How many moves ahead were looked at completely.
    pub depth: usize,
    pub positions: u64,
    /// Moves that need not be looked at, because the opponent would not let it come so far.
    pub pruned: u64,
}

/// The best move for whose turn it is. `None` when the game is over or it was cancelled.
pub fn think(game: &Gomoku, level: usize, seed: u64, cancel: &AtomicBool) -> Option<Thought> {
    if game.is_over() {
        return None;
    }
    let only = |at: usize| Some(Thought { at, considered: vec![at], depth: 0, positions: 0, pruned: 0 });
    let center = CELLS / 2;
    match game.moves() {
        [] => return only(center),
        // Beside the first stone, not always on the same side: otherwise every game would be the same.
        [first] => {
            let near: Vec<usize> = DIRECTIONS.iter().flat_map(|d| [along(*first, *d, 1), along(*first, *d, -1)]).flatten().collect();
            return only(near[Rng::new(seed).below(near.len())]);
        }
        _ => {}
    }
    let mut search = Search::new(game.moves(), cancel);
    let mut moves = search.moves();
    let mut thought = Thought { at: *moves.first()?, considered: moves.clone(), depth: 0, positions: 0, pruned: 0 };
    let wanted = LEVELS[level.min(LEVELS.len() - 1)].1;
    if wanted == 0 {
        thought.at = moves[Rng::new(seed).below(moves.len())];
        thought.considered = moves;
        return Some(thought);
    }
    for depth in 1..=wanted {
        // The best move of the last round goes first: the better the first one, the more is pruned.
        let Some((best, score)) = search.best_of(&moves, depth) else { break };
        moves[..=best].rotate_right(1);
        (thought.at, thought.depth) = (moves[0], depth);
        if score.abs() >= SURE || moves.len() == 1 {
            break;
        }
    }
    if cancel.load(Ordering::Relaxed) {
        return None;
    }
    (thought.positions, thought.pruned) = (search.positions, search.pruned);
    Some(thought)
}

/// All places for five in a row, and those that each cell is part of.
struct Places {
    all: Vec<[usize; FIVE]>,
    of: Vec<Vec<usize>>,
}

static PLACES: LazyLock<Places> = LazyLock::new(|| {
    let mut places = Places { all: Vec::new(), of: vec![Vec::new(); CELLS] };
    for at in 0..CELLS {
        for direction in DIRECTIONS {
            if along(at, direction, FIVE as isize - 1).is_some() {
                let cells = std::array::from_fn(|i| along(at, direction, i as isize).unwrap_or(at));
                cells.iter().for_each(|cell| places.of[*cell].push(places.all.len()));
                places.all.push(cells);
            }
        }
    }
    places
});

const WON: i32 = 10_000_000;
/// From here on, a score is a win or a loss that nobody can avoid.
const SURE: i32 = WON - 1000;
/// Enough for the hardest level most of the time; ends a search that would take too long, at the depth it has.
const MAX_POSITIONS: u64 = 400_000;
/// Only the most promising moves are tried.
const WIDTH: usize = 12;
/// The worth of a place for five by the stones in it, if all are of one player. An open row is part of more places
/// than a blocked one and so is worth more.
const WORTH: [i32; FIVE + 1] = [0, 1, 12, 130, 1500, 0];
/// What a further stone is good for, in a row of one's own and in one of the opponent.
const ATTACK: [i32; FIVE] = [1, 10, 90, 1000, 100_000];
const DEFENCE: [i32; FIVE] = [0, 7, 60, 700, 20_000];

struct Search<'a> {
    /// The player on each cell.
    stones: [Option<u8>; CELLS],
    /// Stones of both players in each place for five.
    counts: Vec<[u8; 2]>,
    worth: [i32; 2],
    /// Places with four stones where the fifth can still be set.
    fours: [u32; 2],
    turn: u8,
    positions: u64,
    pruned: u64,
    cancel: &'a AtomicBool,
}

impl<'a> Search<'a> {
    fn new(moves: &[usize], cancel: &'a AtomicBool) -> Self {
        let mut it = Self { stones: [None; CELLS], counts: vec![[0; 2]; PLACES.all.len()], worth: [0; 2], fours: [0; 2], turn: 0, positions: 0, pruned: 0, cancel };
        moves.iter().for_each(|at| it.put(*at));
        it
    }

    fn put(&mut self, at: usize) {
        self.stones[at] = Some(self.turn);
        self.count(at, self.turn as usize, 1);
        self.turn ^= 1;
    }

    fn take(&mut self, at: usize) {
        self.turn ^= 1;
        self.stones[at] = None;
        self.count(at, self.turn as usize, -1);
    }

    fn count(&mut self, at: usize, player: usize, by: i8) {
        for place in &PLACES.of[at] {
            let counts = &mut self.counts[*place];
            for (sign, last) in [(-1, false), (1, true)] {
                for one in 0..2 {
                    if counts[1 - one] == 0 {
                        self.worth[one] += sign * WORTH[counts[one] as usize];
                        if counts[one] == 4 {
                            self.fours[one] = self.fours[one].wrapping_add_signed(sign);
                        }
                    }
                }
                if !last {
                    counts[player] = counts[player].wrapping_add_signed(by);
                }
            }
        }
    }

    /// Where the player can complete a row of four.
    fn fifths(&self, player: usize) -> Vec<usize> {
        let mut cells: Vec<usize> = Vec::new();
        for (place, counts) in PLACES.all.iter().zip(&self.counts) {
            if counts[player] == 4
                && counts[1 - player] == 0
                && let Some(free) = place.iter().find(|cell| self.stones[**cell].is_none())
                && !cells.contains(free)
            {
                cells.push(*free);
            }
        }
        cells
    }

    /// The moves worth trying, the most promising first. With a row of four on the board there is no choice.
    fn moves(&self) -> Vec<usize> {
        let (me, other) = (self.turn as usize, 1 - self.turn as usize);
        for player in [me, other] {
            if self.fours[player] > 0 {
                return self.fifths(player);
            }
        }
        let promise = |at: usize| -> i32 {
            let of_place = |place: &usize| match self.counts[*place] {
                counts if counts[other] == 0 => ATTACK[counts[me] as usize],
                counts if counts[me] == 0 => DEFENCE[counts[other] as usize],
                _ => 0,
            };
            PLACES.of[at].iter().map(of_place).sum()
        };
        let mut moves: Vec<(i32, usize)> = (0..CELLS).filter(|at| self.stones[*at].is_none()).map(|at| (-promise(at), at)).collect();
        if moves.len() > WIDTH {
            moves.select_nth_unstable(WIDTH);
            moves.truncate(WIDTH);
        }
        moves.sort_unstable();
        moves.into_iter().map(|(_, at)| at).collect()
    }

    fn is_stopped(&self) -> bool {
        self.positions >= MAX_POSITIONS || self.cancel.load(Ordering::Relaxed)
    }

    /// Which of the moves is best, and its score. `None` if there was no time to compare them all.
    fn best_of(&mut self, moves: &[usize], depth: usize) -> Option<(usize, i32)> {
        let mut best = (0, -WON);
        for (i, at) in moves.iter().enumerate() {
            let score = self.after(*at, depth, -WON, -best.1, 0);
            if self.is_stopped() {
                return None;
            }
            if score > best.1 {
                best = (i, score);
            }
        }
        Some(best)
    }

    /// The score of a move for the one who makes it. `alpha` and `beta` are those of the opponent.
    fn after(&mut self, at: usize, depth: usize, alpha: i32, beta: i32, ply: i32) -> i32 {
        let wins = self.fours[self.turn as usize] > 0 && self.fifths(self.turn as usize).contains(&at);
        if wins {
            self.positions += 1;
            return WON - ply;
        }
        self.put(at);
        let score = -self.score(depth - 1, alpha, beta, ply + 1);
        self.take(at);
        score
    }

    /// How good the position is for whose turn it is. Both players get at least `alpha` and at most `beta` elsewhere,
    /// so what lies outside need not be exact.
    fn score(&mut self, depth: usize, mut alpha: i32, beta: i32, ply: i32) -> i32 {
        self.positions += 1;
        if self.is_stopped() {
            return 0;
        }
        let (me, other) = (self.turn as usize, 1 - self.turn as usize);
        if self.fours[me] > 0 {
            return WON - ply;
        }
        let is_forced = self.fours[other] > 0;
        if depth == 0 && !is_forced {
            // The one to move is a little ahead.
            return self.worth[me] + self.worth[me] / 4 - self.worth[other];
        }
        let moves = self.moves();
        if is_forced && moves.len() > 1 {
            return ply + 1 - WON;
        }
        // An answer without a choice costs no depth; otherwise a four would push a loss out of sight.
        let depth = if is_forced { depth + 1 } else { depth };
        let mut best = if moves.is_empty() { 0 } else { -WON };
        for (i, at) in moves.iter().enumerate() {
            best = best.max(self.after(*at, depth, -beta, -alpha, ply));
            alpha = alpha.max(best);
            if alpha >= beta {
                self.pruned += (moves.len() - i - 1) as u64;
                break;
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static GO: AtomicBool = AtomicBool::new(false);

    fn at(row: usize, column: usize) -> usize {
        row * SIDE + column
    }

    fn game(moves: &[(usize, usize)]) -> Gomoku {
        Gomoku::from_moves(&moves.iter().map(|(r, c)| at(*r, *c)).collect::<Vec<_>>()).unwrap()
    }

    #[test]
    fn five_in_every_direction_win() {
        for (rows, columns) in DIRECTIONS {
            let mut game = Gomoku::default();
            for i in 0..5 {
                assert!(game.line().is_empty());
                assert!(game.play(along(at(7, 7), (rows, columns), i).unwrap()));
                if i < 4 {
                    // Never five in a row.
                    assert!(game.play(at(0, i as usize * 3)));
                }
            }
            assert_eq!(game.line().len(), 5);
            assert!(game.is_over() && !game.play(at(14, 14)));
            game.undo();
            assert!(!game.is_over());
        }
        assert!(Gomoku::from_moves(&[3, 3]).is_none() && Gomoku::from_moves(&[CELLS]).is_none());
    }

    #[test]
    fn rows_do_not_go_around_the_edge() {
        let game = game(&[(0, 12), (5, 0), (0, 13), (5, 2), (0, 14), (5, 4), (1, 0), (5, 6), (1, 1)]);
        assert!(game.line().is_empty());
    }

    #[test]
    fn every_level_completes_five_and_blocks_four() {
        for level in 0..LEVELS.len() {
            let four = [(7, 3), (3, 3), (7, 4), (3, 4), (7, 5), (3, 5), (7, 6), (3, 6)];
            let thought = think(&game(&four), level, 0, &GO).unwrap();
            assert!([at(7, 2), at(7, 7)].contains(&thought.at), "takes the win");
            // White has to block: black's four is closed at one end.
            let four = [(7, 0), (3, 3), (7, 1), (9, 9), (7, 2), (11, 4), (7, 3)];
            assert_eq!(think(&game(&four), level, 0, &GO).unwrap().at, at(7, 4));
        }
    }

    #[test]
    fn an_open_three_is_stopped() {
        for level in 2..LEVELS.len() {
            let three = game(&[(7, 6), (2, 2), (7, 7), (12, 11), (7, 8)]);
            let thought = think(&three, level, 0, &GO).unwrap();
            assert!([4, 5, 9, 10].map(|column| at(7, column)).contains(&thought.at), "{} {}", thought.at / SIDE, thought.at % SIDE);
            assert!(thought.positions > 0 && thought.considered.contains(&thought.at));
        }
    }

    #[test]
    fn looking_further_ahead_wins() {
        let play = |black: usize, white: usize, seed: u64| {
            let mut game = Gomoku::default();
            while !game.is_over() {
                let level = if game.moves().len() % 2 == 0 { black } else { white };
                assert!(game.play(think(&game, level, seed, &GO).unwrap().at));
            }
            game
        };
        for seed in 0..2 {
            assert_eq!(play(2, 1, seed).moves().len() % 2, 1, "black wins");
            let as_white = play(1, 2, seed);
            assert!(as_white.moves().len() % 2 == 0 || as_white.line().is_empty(), "white does not lose");
        }
        let won = (0..40).filter(|seed| play(1, 0, *seed).moves().len() % 2 == 1).count();
        println!("beginners win {won} of 40");
        assert!(won >= 36, "beginners can win: {won} of 40");
    }

    #[test]
    fn pruning_does_not_change_the_result() {
        fn plain(s: &mut Search, depth: usize, ply: i32) -> i32 {
            let (me, other) = (s.turn as usize, 1 - s.turn as usize);
            if s.fours[me] > 0 {
                return WON - ply;
            }
            let is_forced = s.fours[other] > 0;
            if depth == 0 && !is_forced {
                return s.worth[me] + s.worth[me] / 4 - s.worth[other];
            }
            let moves = s.moves();
            if is_forced && moves.len() > 1 {
                return ply + 1 - WON;
            }
            let depth = if is_forced { depth + 1 } else { depth };
            let score = |at: usize, s: &mut Search| {
                s.put(at);
                let score = -plain(s, depth - 1, ply + 1);
                s.take(at);
                score
            };
            moves.into_iter().map(|at| score(at, s)).max().unwrap_or(0)
        }
        let moves = game(&[(7, 7), (6, 7), (8, 8), (6, 6), (6, 8), (9, 9), (7, 9)]);
        let mut search = Search::new(moves.moves(), &GO);
        let expected = plain(&mut search, 3, 0);
        assert_eq!(search.score(3, -WON, WON, 0), expected);
        assert!(search.pruned > 0);
        let fresh = Search::new(moves.moves(), &GO);
        assert!(search.worth == fresh.worth && search.counts == fresh.counts && search.fours == fresh.fours, "everything is put back");
    }

    #[test]
    fn a_cancelled_search_has_no_result() {
        let game = game(&[(7, 7), (7, 8), (8, 8)]);
        assert_eq!(think(&game, 3, 0, &AtomicBool::new(true)), None);
    }

    #[test]
    #[ignore = "measures"]
    fn speed() {
        let mut game = Gomoku::default();
        let mut slowest = std::time::Duration::ZERO;
        while !game.is_over() {
            let start = std::time::Instant::now();
            let thought = think(&game, 3, 1, &GO).unwrap();
            slowest = slowest.max(start.elapsed());
            println!("{} {:?} depth {} positions {} pruned {}", game.moves().len(), start.elapsed(), thought.depth, thought.positions, thought.pruned);
            game.play(thought.at);
        }
        println!("slowest {slowest:?}");
    }
}
