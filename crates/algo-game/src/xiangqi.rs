//! Chinese chess, and a computer player: minimax with alpha-beta pruning, a table of known positions, and a quiet search
//! that follows captures to their end.

use algo_steps::Rng;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};

pub const ROWS: usize = 10;
pub const COLUMNS: usize = 9;
pub const CELLS: usize = ROWS * COLUMNS;
/// Moves first and sits at the bottom, in the last rows.
pub const RED: usize = 0;
pub const BLACK: usize = 1;

pub struct Level {
    pub name: &'static str,
    /// How many moves the computer looks ahead.
    pub depth: usize,
    /// Follows captures beyond that, and so sees which pieces are protected.
    sees_exchanges: bool,
    /// Any move is good enough that is worse than the best one by no more than this. A pawn is worth 100.
    margin: i32,
}

pub const LEVELS: [Level; 4] = [
    Level { name: "入门", depth: 1, sees_exchanges: false, margin: 120 },
    Level { name: "初级", depth: 2, sees_exchanges: false, margin: 40 },
    Level { name: "中级", depth: 3, sees_exchanges: true, margin: 12 },
    Level { name: "高级", depth: 12, sees_exchanges: true, margin: 4 },
];
pub const DEFAULT_LEVEL: usize = 0;

/// Moves of both sides without a capture after which nobody wins.
const MAX_QUIET: usize = 120;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    King,
    Advisor,
    Elephant,
    Horse,
    Chariot,
    Cannon,
    Pawn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    pub kind: Kind,
    side: u8,
}

impl Piece {
    pub fn side(self) -> usize {
        self.side as usize
    }

    pub fn name(self) -> &'static str {
        let names = match self.kind {
            Kind::King => ["帅", "将"],
            Kind::Advisor => ["仕", "士"],
            Kind::Elephant => ["相", "象"],
            Kind::Horse => ["马", "马"],
            Kind::Chariot => ["车", "车"],
            Kind::Cannon => ["炮", "炮"],
            Kind::Pawn => ["兵", "卒"],
        };
        names[self.side()]
    }

    fn index(self) -> usize {
        self.kind as usize * 2 + self.side()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub from: usize,
    pub to: usize,
}

const STRAIGHT: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
const DIAGONAL: [(isize, isize); 4] = [(-1, -1), (-1, 1), (1, -1), (1, 1)];

fn step(at: usize, (rows, columns): (isize, isize)) -> Option<usize> {
    let (row, column) = ((at / COLUMNS) as isize + rows, (at % COLUMNS) as isize + columns);
    ((0..ROWS as isize).contains(&row) && (0..COLUMNS as isize).contains(&column)).then(|| row as usize * COLUMNS + column as usize)
}

fn line(at: usize, direction: (isize, isize)) -> impl Iterator<Item = usize> {
    std::iter::successors(step(at, direction), move |at| step(*at, direction))
}

/// Rows from the side's own end of the board, from 0 to 9.
fn rank(side: usize, at: usize) -> usize {
    if side == RED { ROWS - 1 - at / COLUMNS } else { at / COLUMNS }
}

fn is_in_palace(side: usize, at: usize) -> bool {
    rank(side, at) < 3 && (3..6).contains(&(at % COLUMNS))
}

fn has_crossed(side: usize, at: usize) -> bool {
    rank(side, at) >= ROWS / 2
}

fn forward(side: usize) -> isize {
    if side == RED { -1 } else { 1 }
}

struct Tables {
    /// What a piece is worth on each cell.
    worth: [[i32; CELLS]; 14],
    /// Random numbers. Those of all pieces together stand for a position.
    keys: [[u64; CELLS]; 14],
    turn: u64,
}

static TABLES: LazyLock<Tables> = LazyLock::new(|| {
    let mut rng = Rng::new(0x0C4E_55AB);
    let kinds = [Kind::King, Kind::Advisor, Kind::Elephant, Kind::Horse, Kind::Chariot, Kind::Cannon, Kind::Pawn];
    let worth = std::array::from_fn(|i| std::array::from_fn(|at| worth(kinds[i / 2], rank(i % 2, at), (at % COLUMNS).abs_diff(COLUMNS / 2))));
    Tables { worth, keys: std::array::from_fn(|_| std::array::from_fn(|_| rng.next())), turn: rng.next() }
});

/// `aside` is the distance from the middle column.
fn worth(kind: Kind, rank: usize, aside: usize) -> i32 {
    let far = aside as i32;
    match kind {
        Kind::King => -15 * rank as i32 - 5 * far,
        Kind::Advisor => 200 + if rank == 1 { 6 } else { 0 },
        Kind::Elephant => 200 + [12, 0, 4, 0, -10][aside],
        Kind::Horse => 390 + 7 * (4 - far) + [-25, -10, 5, 15, 20, 30, 35, 35, 25, 0][rank],
        Kind::Chariot => 900 + 4 * (4 - far) + [-20, 5, 5, 10, 15, 20, 20, 20, 25, 10][rank],
        Kind::Cannon => 450 + if aside == 0 { 25 } else { 0 } + [-5, 0, 5, 0, 5, 5, 5, 10, 10, 15][rank],
        Kind::Pawn if rank < 5 => 100 + if aside == 0 { 15 } else { 0 } + if rank == 4 { 8 } else { 0 },
        Kind::Pawn => 175 + 14 * (4 - far) + [0, 20, 30, 25, -70][rank - 5],
    }
}

/// The pieces, and whose turn it is.
#[derive(Clone)]
struct Board {
    cells: [Option<Piece>; CELLS],
    kings: [usize; 2],
    turn: usize,
    /// What red's pieces are worth more than black's.
    lead: i32,
    key: u64,
}

const START: &str = "rheakaehr/........./.c.....c./p.p.p.p.p/........./........./P.P.P.P.P/.C.....C./........./RHEAKAEHR";

impl Board {
    /// Rows from the top, red in capital letters: king, advisor, elephant, horse, chariot (r), cannon, pawn.
    fn parse(rows: &str, turn: usize) -> Self {
        let mut board = Self { cells: [None; CELLS], kings: [0; 2], turn, lead: 0, key: if turn == RED { 0 } else { TABLES.turn } };
        for (at, letter) in rows.chars().filter(|c| *c != '/').enumerate() {
            let kind = match letter.to_ascii_lowercase() {
                'k' => Kind::King,
                'a' => Kind::Advisor,
                'e' => Kind::Elephant,
                'h' => Kind::Horse,
                'r' => Kind::Chariot,
                'c' => Kind::Cannon,
                'p' => Kind::Pawn,
                _ => continue,
            };
            board.put(at, Piece { kind, side: if letter.is_ascii_uppercase() { 0 } else { 1 } });
        }
        board
    }

    fn put(&mut self, at: usize, piece: Piece) {
        self.cells[at] = Some(piece);
        self.count(at, piece, 1);
        if piece.kind == Kind::King {
            self.kings[piece.side()] = at;
        }
    }

    fn lift(&mut self, at: usize) -> Option<Piece> {
        let piece = self.cells[at].take()?;
        self.count(at, piece, -1);
        Some(piece)
    }

    fn count(&mut self, at: usize, piece: Piece, sign: i32) {
        let worth = TABLES.worth[piece.index()][at] * sign;
        self.lead += if piece.side() == RED { worth } else { -worth };
        self.key ^= TABLES.keys[piece.index()][at];
    }

    fn pass(&mut self) {
        self.turn ^= 1;
        self.key ^= TABLES.turn;
    }

    /// Returns the piece that was taken.
    fn make(&mut self, Move { from, to }: Move) -> Option<Piece> {
        let taken = self.lift(to);
        if let Some(piece) = self.lift(from) {
            self.put(to, piece);
        }
        self.pass();
        taken
    }

    fn take_back(&mut self, Move { from, to }: Move, taken: Option<Piece>) {
        self.pass();
        if let Some(piece) = self.lift(to) {
            self.put(from, piece);
        }
        if let Some(piece) = taken {
            self.put(to, piece);
        }
    }

    /// The moves of a piece by its own rules, also those that leave the king in check.
    fn reach(&self, from: usize, visit: &mut impl FnMut(usize)) {
        let Some(piece) = self.cells[from] else { return };
        let side = piece.side();
        let mut visit = |to: usize| {
            if self.cells[to].is_none_or(|p| p.side() != side) {
                visit(to);
            }
        };
        match piece.kind {
            Kind::King => STRAIGHT.iter().filter_map(|d| step(from, *d)).filter(|to| is_in_palace(side, *to)).for_each(visit),
            Kind::Advisor => DIAGONAL.iter().filter_map(|d| step(from, *d)).filter(|to| is_in_palace(side, *to)).for_each(visit),
            Kind::Elephant => {
                for (rows, columns) in DIAGONAL {
                    if let Some(to) = step(from, (rows * 2, columns * 2))
                        && !has_crossed(side, to)
                        && step(from, (rows, columns)).is_some_and(|eye| self.cells[eye].is_none())
                    {
                        visit(to);
                    }
                }
            }
            Kind::Horse => {
                for (rows, columns) in STRAIGHT {
                    if step(from, (rows, columns)).is_some_and(|leg| self.cells[leg].is_none()) {
                        for aside in [-1, 1] {
                            let jump = if rows == 0 { (aside, columns * 2) } else { (rows * 2, aside) };
                            step(from, jump).into_iter().for_each(&mut visit);
                        }
                    }
                }
            }
            Kind::Chariot => {
                for direction in STRAIGHT {
                    for to in line(from, direction) {
                        visit(to);
                        if self.cells[to].is_some() {
                            break;
                        }
                    }
                }
            }
            Kind::Cannon => {
                for direction in STRAIGHT {
                    let mut cells = line(from, direction);
                    cells.by_ref().take_while(|to| self.cells[*to].is_none()).for_each(&mut visit);
                    cells.find(|to| self.cells[*to].is_some()).into_iter().for_each(&mut visit);
                }
            }
            Kind::Pawn => {
                step(from, (forward(side), 0)).into_iter().for_each(&mut visit);
                if has_crossed(side, from) {
                    [-1, 1].into_iter().filter_map(|aside| step(from, (0, aside))).for_each(visit);
                }
            }
        }
    }

    /// Whether the king of a side could be taken, also by the other king when nothing is between them.
    fn is_in_check(&self, side: usize) -> bool {
        let king = self.kings[side];
        let is_enemy = |at: usize, kind: Kind| self.cells[at].is_some_and(|p| p.kind == kind && p.side() != side);
        for (rows, columns) in STRAIGHT {
            let mut pieces = line(king, (rows, columns)).filter(|at| self.cells[*at].is_some());
            let Some(first) = pieces.next() else { continue };
            if is_enemy(first, Kind::Chariot) || is_enemy(first, Kind::King) {
                return true;
            }
            // A pawn gives check from the side and from the front, not from behind.
            if is_enemy(first, Kind::Pawn) && step(king, (rows, columns)) == Some(first) && rows != -forward(side) {
                return true;
            }
            if pieces.next().is_some_and(|second| is_enemy(second, Kind::Cannon)) {
                return true;
            }
        }
        // The leg of a horse is next to the horse, so diagonally next to the king.
        DIAGONAL.iter().any(|(rows, columns)| {
            step(king, (*rows, *columns)).is_some_and(|leg| self.cells[leg].is_none())
                && [(rows * 2, *columns), (*rows, columns * 2)].into_iter().filter_map(|jump| step(king, jump)).any(|at| is_enemy(at, Kind::Horse))
        })
    }

    fn moves(&self) -> Vec<Move> {
        let mut moves = Vec::with_capacity(48);
        for from in (0..CELLS).filter(|at| self.cells[*at].is_some_and(|p| p.side() == self.turn)) {
            self.reach(from, &mut |to| moves.push(Move { from, to }));
        }
        moves
    }

    /// The moves after which the own king is safe.
    fn legal(&self) -> Vec<Move> {
        let mut board = self.clone();
        let mut moves = self.moves();
        moves.retain(|it| {
            let taken = board.make(*it);
            let is_safe = !board.is_in_check(self.turn);
            board.take_back(*it, taken);
            is_safe
        });
        moves
    }

    /// As it is written in books, like 炮二平五. Columns count from the right hand of the player.
    fn name(&self, Move { from, to }: Move) -> String {
        let Some(piece) = self.cells[from] else { return String::new() };
        let side = piece.side();
        let number = |n: usize| if side == RED { ["一", "二", "三", "四", "五", "六", "七", "八", "九"][n - 1].to_string() } else { n.to_string() };
        let column = |at: usize| if side == RED { COLUMNS - at % COLUMNS } else { at % COLUMNS + 1 };
        let mut twins: Vec<usize> = (0..ROWS).map(|row| row * COLUMNS + from % COLUMNS).filter(|at| self.cells[*at] == Some(piece)).collect();
        twins.sort_by_key(|at| std::cmp::Reverse(rank(side, *at)));
        let place = twins.iter().position(|at| *at == from).unwrap_or(0);
        // Advisors and elephants in one column are told apart by where they go.
        let who = match (twins.len(), place) {
            _ if matches!(piece.kind, Kind::Advisor | Kind::Elephant) => format!("{}{}", piece.name(), number(column(from))),
            (1, _) => format!("{}{}", piece.name(), number(column(from))),
            (2, _) => format!("{}{}", ["前", "后"][place], piece.name()),
            (3, _) => format!("{}{}", ["前", "中", "后"][place], piece.name()),
            _ => format!("{}{}", number(place + 1), piece.name()),
        };
        let (before, after) = (rank(side, from), rank(side, to));
        let is_straight = matches!(piece.kind, Kind::King | Kind::Chariot | Kind::Cannon | Kind::Pawn);
        let how = match after.cmp(&before) {
            std::cmp::Ordering::Equal => "平",
            std::cmp::Ordering::Greater => "进",
            std::cmp::Ordering::Less => "退",
        };
        let far = if is_straight && after != before { after.abs_diff(before) } else { column(to) };
        format!("{who}{how}{}", number(far))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    /// `None` when nobody wins.
    pub winner: Option<usize>,
    pub why: &'static str,
}

#[derive(Clone)]
struct Played {
    it: Move,
    name: String,
    taken: Option<Piece>,
    gives_check: bool,
    /// Of the position before the move.
    key: u64,
}

#[derive(Clone)]
pub struct Xiangqi {
    board: Board,
    played: Vec<Played>,
    legal: Vec<Move>,
    outcome: Option<Outcome>,
}

impl Default for Xiangqi {
    fn default() -> Self {
        Self::from_board(Board::parse(START, RED))
    }
}

impl Xiangqi {
    fn from_board(board: Board) -> Self {
        let legal = board.legal();
        Self { board, played: Vec::new(), legal, outcome: None }
    }

    /// `None` if one of the moves is not allowed.
    pub fn from_moves(moves: &[Move]) -> Option<Self> {
        let mut game = Self::default();
        moves.iter().all(|it| game.play(*it)).then_some(game)
    }

    pub fn piece(&self, at: usize) -> Option<Piece> {
        self.board.cells.get(at).copied().flatten()
    }

    pub fn turn(&self) -> usize {
        self.board.turn
    }

    pub fn count(&self) -> usize {
        self.played.len()
    }

    pub fn last(&self) -> Option<Move> {
        self.played.last().map(|p| p.it)
    }

    /// The last move as it is written in books.
    pub fn last_name(&self) -> Option<&str> {
        self.played.last().map(|p| p.name.as_str())
    }

    /// Every move that is allowed now.
    pub fn legal(&self) -> &[Move] {
        if self.outcome.is_some() { &[] } else { &self.legal }
    }

    pub fn is_check(&self) -> bool {
        self.board.is_in_check(self.board.turn)
    }

    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    /// Whether the move was allowed.
    pub fn play(&mut self, it: Move) -> bool {
        if !self.legal().contains(&it) {
            return false;
        }
        let (name, key) = (self.board.name(it), self.board.key);
        let taken = self.board.make(it);
        self.played.push(Played { it, name, taken, gives_check: self.is_check(), key });
        self.legal = self.board.legal();
        self.outcome = self.judge();
        true
    }

    pub fn undo(&mut self) {
        if let Some(Played { it, taken, .. }) = self.played.pop() {
            self.board.take_back(it, taken);
            self.legal = self.board.legal();
            self.outcome = None;
        }
    }

    /// The moves since the last capture. No earlier position can come back.
    fn quiet(&self) -> &[Played] {
        let from = self.played.iter().rposition(|p| p.taken.is_some()).map_or(0, |i| i + 1);
        &self.played[from..]
    }

    fn judge(&self) -> Option<Outcome> {
        let other = 1 - self.board.turn;
        if self.legal.is_empty() {
            return Some(Outcome { winner: Some(other), why: if self.is_check() { "将死" } else { "困毙，无子可动" } });
        }
        let quiet = self.quiet();
        if quiet.len() >= MAX_QUIET {
            return Some(Outcome { winner: None, why: "双方 60 回合没有吃子" });
        }
        let before: Vec<usize> = (0..quiet.len()).filter(|i| quiet[*i].key == self.board.key).collect();
        let [.., first, _] = before[..] else { return None };
        // Whoever made the last move is `other`; every second move is of the same side.
        let always_checks = |back: usize| quiet[first..].iter().rev().skip(back).step_by(2).all(|p| p.gives_check);
        Some(match (always_checks(0), always_checks(1)) {
            (true, false) => Outcome { winner: Some(self.board.turn), why: "长将判负" },
            (false, true) => Outcome { winner: Some(other), why: "长将判负" },
            _ => Outcome { winner: None, why: "同一局面出现三次" },
        })
    }
}

/// What the computer found, and how much work it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thought {
    pub it: Move,
    /// How many moves ahead were looked at completely.
    pub depth: usize,
    pub positions: u64,
    /// Moves that need not be looked at, because the opponent would not let it come so far.
    pub pruned: u64,
}

const WON: i32 = 1_000_000;
/// From here on, a score is a win or a loss that nobody can avoid.
const SURE: i32 = WON - 1000;
/// Ends a search that would take too long, at the depth it has.
const MAX_POSITIONS: u64 = 1_500_000;
/// Checks are followed beyond the depth, but not without end.
const MAX_PLY: usize = 40;

/// A good move for whose turn it is. `None` when the game is over or it was cancelled.
pub fn think(game: &Xiangqi, level: usize, seed: u64, cancel: &AtomicBool) -> Option<Thought> {
    let level = &LEVELS[level.min(LEVELS.len() - 1)];
    let mut rng = Rng::new(seed);
    let mut moves = game.legal().to_vec();
    rng.shuffle(&mut moves);
    let loses = |it: &Move| {
        let mut after = game.clone();
        after.play(*it);
        after.outcome.is_some_and(|o| o.winner == Some(after.board.turn))
    };
    // Giving check for ever loses by the rules, which the search does not know.
    let allowed: Vec<Move> = moves.iter().copied().filter(|it| !loses(it)).collect();
    if !allowed.is_empty() {
        moves = allowed;
    }
    let mut search = Search::new(game, level.sees_exchanges, cancel);
    let mut thought = Thought { it: *moves.first()?, depth: 0, positions: 0, pruned: 0 };
    for depth in 1..=level.depth {
        // The best move of the last round goes first: the better the first one, the more is pruned.
        let Some(scores) = search.compare(&moves, depth, level.margin) else { break };
        let best = *scores.iter().max()?;
        let good: Vec<Move> = moves.iter().zip(&scores).filter(|(_, score)| **score == best || (best.abs() < SURE && **score >= best - level.margin)).map(|(it, _)| *it).collect();
        thought.it = good[rng.below(good.len())];
        thought.depth = depth;
        let mut order: Vec<(i32, Move)> = scores.into_iter().map(|s| -s).zip(moves).collect();
        order.sort_by_key(|(score, _)| *score);
        moves = order.into_iter().map(|(_, it)| it).collect();
        if best.abs() >= SURE || moves.len() == 1 {
            break;
        }
    }
    if cancel.load(Ordering::Relaxed) {
        return None;
    }
    (thought.positions, thought.pruned) = (search.positions, search.pruned);
    Some(thought)
}

#[derive(Clone, Copy, PartialEq)]
enum Bound {
    Exact,
    AtLeast,
    AtMost,
}

/// What is known of a position from another way to it.
#[derive(Clone, Copy)]
struct Known {
    key: u64,
    score: i32,
    depth: u8,
    bound: Bound,
    best: Option<(u8, u8)>,
}

const TABLE: usize = 1 << 17;

struct Search<'a> {
    board: Board,
    sees_exchanges: bool,
    known: Vec<Option<Known>>,
    /// The positions that led here, as long as they could come back.
    path: Vec<u64>,
    /// How often a quiet move was so good that the rest was pruned.
    useful: Vec<u32>,
    positions: u64,
    pruned: u64,
    cancel: &'a AtomicBool,
}

impl<'a> Search<'a> {
    fn new(game: &Xiangqi, sees_exchanges: bool, cancel: &'a AtomicBool) -> Self {
        let path = game.quiet().iter().map(|p| p.key).collect();
        Self { board: game.board.clone(), sees_exchanges, known: vec![None; TABLE], path, useful: vec![0; CELLS * CELLS], positions: 0, pruned: 0, cancel }
    }

    fn is_stopped(&self) -> bool {
        self.positions >= MAX_POSITIONS || self.cancel.load(Ordering::Relaxed)
    }

    /// The scores of the moves. Those worse than the best by more than the margin are not exact, only low enough.
    fn compare(&mut self, moves: &[Move], depth: usize, margin: i32) -> Option<Vec<i32>> {
        let mut best = -WON;
        let mut scores = Vec::with_capacity(moves.len());
        for it in moves {
            let alpha = (best - margin - 1).max(-WON);
            let score = self.after(*it, depth, alpha, WON, 0);
            if self.is_stopped() {
                return None;
            }
            best = best.max(score);
            scores.push(score);
        }
        Some(scores)
    }

    /// The score of a legal move for the one who makes it.
    fn after(&mut self, it: Move, depth: usize, alpha: i32, beta: i32, ply: usize) -> i32 {
        self.path.push(self.board.key);
        let taken = self.board.make(it);
        let score = -self.score(depth - 1, -beta, -alpha, ply + 1);
        self.board.take_back(it, taken);
        self.path.pop();
        score
    }

    fn lead(&self) -> i32 {
        // The one to move is a little ahead.
        5 + if self.board.turn == RED { self.board.lead } else { -self.board.lead }
    }

    /// The most promising first: the best one of an earlier look, then captures, the most valuable piece by the least
    /// valuable one, then what was useful elsewhere.
    fn sort(&self, moves: &mut [Move], first: Option<(u8, u8)>) {
        let base = |at: usize| self.board.cells[at].map(|p| TABLES.worth[p.index()][at]);
        moves.sort_by_cached_key(|it| {
            if first == Some((it.from as u8, it.to as u8)) {
                return i64::MIN;
            }
            match base(it.to) {
                Some(taken) => -(1 << 40) - i64::from(taken) * 16 + i64::from(base(it.from).unwrap_or(0)),
                None => -i64::from(self.useful[it.from * CELLS + it.to]),
            }
        });
    }

    /// How good the position is for whose turn it is. Both players get at least `alpha` and at most `beta` elsewhere,
    /// so what lies outside need not be exact.
    fn score(&mut self, depth: usize, mut alpha: i32, beta: i32, ply: usize) -> i32 {
        self.positions += 1;
        if self.is_stopped() || self.path.contains(&self.board.key) {
            return 0;
        }
        let turn = self.board.turn;
        // A check costs no depth; otherwise a few of them would push a loss out of sight.
        let depth = if self.board.is_in_check(turn) && ply < MAX_PLY { depth + 1 } else { depth };
        if depth == 0 {
            return if self.sees_exchanges { self.calm(alpha, beta) } else { self.lead() };
        }
        let slot = (self.board.key % TABLE as u64) as usize;
        let known = self.known[slot].filter(|k| k.key == self.board.key);
        if let Some(k) = known.filter(|k| k.depth as usize >= depth && k.score.abs() < SURE) {
            let is_enough = match k.bound {
                Bound::Exact => true,
                Bound::AtLeast => k.score >= beta,
                Bound::AtMost => k.score <= alpha,
            };
            if is_enough {
                return k.score;
            }
        }
        let mut moves = self.board.moves();
        self.sort(&mut moves, known.and_then(|k| k.best));
        let (lowest, mut best, mut best_move) = (alpha, ply as i32 - WON, None);
        for (i, it) in moves.iter().enumerate() {
            let taken = self.board.make(*it);
            let is_legal = !self.board.is_in_check(turn);
            self.board.take_back(*it, taken);
            if !is_legal {
                continue;
            }
            let score = self.after(*it, depth, alpha, beta, ply);
            if self.is_stopped() {
                return 0;
            }
            if score > best || best_move.is_none() {
                (best, best_move) = (score.max(best), Some((it.from as u8, it.to as u8)));
            }
            alpha = alpha.max(best);
            if alpha >= beta {
                self.pruned += (moves.len() - i - 1) as u64;
                if taken.is_none() {
                    self.useful[it.from * CELLS + it.to] += (depth * depth) as u32;
                }
                break;
            }
        }
        let bound = if best >= beta { Bound::AtLeast } else if best > lowest { Bound::Exact } else { Bound::AtMost };
        self.known[slot] = Some(Known { key: self.board.key, score: best, depth: depth as u8, bound, best: best_move });
        best
    }

    /// Like `score`, but only captures are tried: a position in the middle of an exchange has no meaningful score.
    fn calm(&mut self, mut alpha: i32, beta: i32) -> i32 {
        let mut best = self.lead();
        if best >= beta {
            return best;
        }
        alpha = alpha.max(best);
        let turn = self.board.turn;
        let mut moves = self.board.moves();
        moves.retain(|it| self.board.cells[it.to].is_some());
        self.sort(&mut moves, None);
        for (i, it) in moves.iter().enumerate() {
            let taken = self.board.make(*it);
            self.positions += 1;
            let score = if self.board.is_in_check(turn) { None } else { Some(-self.calm(-beta, -alpha)) };
            self.board.take_back(*it, taken);
            if self.is_stopped() {
                return best;
            }
            best = best.max(score.unwrap_or(best));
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
        row * COLUMNS + column
    }

    fn go(from: (usize, usize), to: (usize, usize)) -> Move {
        Move { from: at(from.0, from.1), to: at(to.0, to.1) }
    }

    fn game(rows: &str, turn: usize) -> Xiangqi {
        assert_eq!(rows.split('/').map(str::len).collect::<Vec<_>>(), [COLUMNS; ROWS]);
        Xiangqi::from_board(Board::parse(rows, turn))
    }

    /// Where the piece can go.
    fn targets(game: &Xiangqi, from: (usize, usize)) -> Vec<(usize, usize)> {
        game.legal().iter().filter(|it| it.from == at(from.0, from.1)).map(|it| (it.to / COLUMNS, it.to % COLUMNS)).collect()
    }

    fn sorted(mut cells: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
        cells.sort_unstable();
        cells
    }

    /// The number of games of a length from the start, which is well known for the first moves.
    fn games(board: &mut Board, length: usize) -> usize {
        let moves = board.legal();
        if length == 1 {
            return moves.len();
        }
        let mut count = 0;
        for it in moves {
            let taken = board.make(it);
            count += games(board, length - 1);
            board.take_back(it, taken);
        }
        count
    }

    #[test]
    fn the_moves_from_the_start_are_as_many_as_known() {
        let mut board = Board::parse(START, RED);
        assert_eq!([1, 2, 3].map(|length| games(&mut board, length)), [44, 1920, 79_666]);
        let fresh = Board::parse(START, RED);
        assert!(board.cells == fresh.cells && board.key == fresh.key && board.lead == 0 && board.kings == fresh.kings, "everything is put back");
    }

    #[test]
    fn horses_and_elephants_are_blocked() {
        let it = game("....k..../........./........./........./....p..../........./..E.P..../..P....../..H.H..../...K.....", RED);
        assert_eq!(sorted(targets(&it, (8, 2))), [(7, 0), (7, 4), (9, 0), (9, 4)], "nothing past the pawn in front");
        assert_eq!(sorted(targets(&it, (6, 2))), [(8, 0)], "one eye is taken, the river is not crossed and one cell is occupied");
    }

    #[test]
    fn cannons_need_a_screen_and_pawns_a_river() {
        let it = game("...k...../........./r......../........./P.......p/........./........./C......../........./.....K...", RED);
        let cannon = targets(&it, (7, 0));
        assert!([(2, 0), (5, 0), (6, 0), (7, 8)].iter().all(|to| cannon.contains(to)) && !cannon.contains(&(4, 0)) && !cannon.contains(&(3, 0)));
        assert_eq!(sorted(targets(&it, (4, 0))), [(3, 0), (4, 1)]);
        let black = game("...k...../........./........./p......../........./........p/........./........./........./.....K...", BLACK);
        assert_eq!(targets(&black, (3, 0)), [(4, 0)]);
        assert_eq!(sorted(targets(&black, (5, 8))), [(5, 7), (6, 8)]);
    }

    #[test]
    fn kings_do_not_face_each_other() {
        let it = game("....k..../........./........./........./....P..../........./........./........./........./....K....", RED);
        assert_eq!(targets(&it, (4, 4)), [(3, 4)], "the pawn has to stay between them");
        let open = game("....k..../........./........./........./........./........./........./........./........./...K.....", RED);
        assert!(!targets(&open, (9, 3)).contains(&(9, 4)));
    }

    #[test]
    fn check_is_seen_as_by_the_moves_of_the_pieces() {
        let mut rng = Rng::new(5);
        for _ in 0..30 {
            let mut game = Xiangqi::default();
            for _ in 0..120 {
                let Some(it) = game.legal().get(rng.below(game.legal().len().max(1))).copied() else { break };
                game.play(it);
                let mut board = game.board.clone();
                for side in [RED, BLACK] {
                    board.turn = 1 - side;
                    let king = board.kings[side];
                    let faces = board.kings[0] % COLUMNS == board.kings[1] % COLUMNS && line(board.kings[RED], (-1, 0)).find(|at| board.cells[*at].is_some()) == Some(board.kings[BLACK]);
                    assert_eq!(board.is_in_check(side), faces || board.moves().iter().any(|it| it.to == king));
                }
            }
        }
    }

    #[test]
    fn mate_and_no_move_left_both_lose() {
        let mut mate = game("...k...../R......../........./........./........./........./........./........./.R......./....K....", RED);
        assert!(mate.play(go((8, 1), (0, 1))));
        assert_eq!(mate.outcome(), Some(Outcome { winner: Some(RED), why: "将死" }));
        assert!(mate.legal().is_empty() && mate.is_check() && !mate.play(go((0, 3), (1, 3))));
        mate.undo();
        assert!(mate.outcome().is_none() && mate.legal().contains(&go((8, 1), (0, 1))));
        let mut stuck = game("...k...../........./........P/........./........./........./........./........./....R..../....K....", RED);
        assert!(stuck.play(go((8, 4), (1, 4))));
        assert_eq!(stuck.outcome().map(|o| o.winner), Some(Some(RED)), "no check, and still no move");
        assert!(!stuck.is_check());
    }

    #[test]
    fn who_always_gives_check_loses_and_other_repetitions_are_a_draw() {
        let mut checks = game("...k...../........./........./........./........./........./........./........./R......../....K....", RED);
        let round = [((8, 0), (0, 0)), ((0, 3), (1, 3)), ((0, 0), (1, 0)), ((1, 3), (0, 3)), ((1, 0), (0, 0)), ((0, 3), (1, 3))];
        for (from, to) in round.into_iter().chain(round.into_iter().skip(2).cycle().take(40)) {
            if checks.outcome().is_some() {
                break;
            }
            assert!(checks.play(go(from, to)));
        }
        assert_eq!(checks.outcome(), Some(Outcome { winner: Some(BLACK), why: "长将判负" }));

        let mut calm = Xiangqi::default();
        for _ in 0..2 {
            assert!(calm.outcome().is_none());
            [((9, 0), (8, 0)), ((0, 0), (1, 0)), ((8, 0), (9, 0)), ((1, 0), (0, 0))].into_iter().for_each(|(from, to)| assert!(calm.play(go(from, to))));
        }
        assert_eq!(calm.outcome().map(|o| o.winner), Some(None));
        calm.undo();
        assert!(calm.outcome().is_none() && Xiangqi::from_moves(&[go((9, 0), (5, 0))]).is_none());
    }

    #[test]
    fn moves_have_their_usual_names() {
        let mut game = Xiangqi::default();
        for (from, to, name) in [((7, 7), (7, 4), "炮二平五"), ((0, 7), (2, 6), "马8进7"), ((9, 7), (7, 6), "马二进三"), ((3, 0), (4, 0), "卒1进1"), ((7, 4), (3, 4), "炮五进四"), ((0, 4), (1, 4), "将5进1")] {
            assert!(game.play(go(from, to)));
            assert_eq!(game.last_name(), Some(name));
        }
        let twins = Board::parse("...k...../........./....R..../........./....R..../........./........./........./........./.....K...", RED);
        assert_eq!([go((2, 4), (2, 0)), go((4, 4), (5, 4))].map(|it| twins.name(it)), ["前车平九", "后车退一"]);
    }

    #[test]
    fn every_level_answers_check_and_takes_what_is_free() {
        for level in 0..LEVELS.len() {
            for seed in 0..4 {
                let free = game("...k...../........./........./r......../........./........./........./........./R......../.....K...", RED);
                assert_eq!(think(&free, level, seed, &GO).unwrap().it, go((8, 0), (3, 0)), "{level}");
                let mut mate = game("...k...../R......../........./........./........./........./........./........./.R......./....K....", RED);
                let thought = think(&mate, level, seed, &GO).unwrap();
                assert!(mate.play(thought.it));
                if level > 0 {
                    assert_eq!(mate.outcome().map(|o| o.why), Some("将死"), "{level}");
                }
            }
        }
    }

    #[test]
    fn a_protected_piece_is_left_alone_from_the_middle_level_on() {
        // The chariot could take a pawn that a horse protects.
        let it = game("...k...../........./.h......./........./p......../........./........./........./R......../.....K...", RED);
        for level in 1..LEVELS.len() - 1 {
            assert_ne!(think(&it, level, 1, &GO).unwrap().it, go((8, 0), (4, 0)), "{level}");
        }
    }

    #[test]
    fn a_cancelled_search_has_no_result() {
        assert_eq!(think(&Xiangqi::default(), 3, 0, &AtomicBool::new(true)), None);
    }

    /// The winner of a game between two levels, or who has more at the end.
    fn duel(red: usize, black: usize, seed: u64) -> usize {
        let mut game = Xiangqi::default();
        while game.outcome().is_none() && game.count() < 160 {
            let level = if game.turn() == RED { red } else { black };
            assert!(game.play(think(&game, level, seed + game.count() as u64, &GO).unwrap().it));
        }
        game.outcome().and_then(|o| o.winner).unwrap_or(if game.board.lead > 0 { RED } else { BLACK })
    }

    #[test]
    fn looking_further_ahead_wins() {
        let won = (0..6).filter(|seed| if seed % 2 == 0 { duel(1, 0, *seed) == RED } else { duel(0, 1, *seed) == BLACK }).count();
        assert!(won >= 5, "{won} of 6");
    }

    #[test]
    #[ignore = "measures"]
    fn strength() {
        use rayon::prelude::*;
        for (level, games) in [(1, 20), (2, 20), (3, 8)] {
            let won = (0..games).into_par_iter().filter(|seed| if seed % 2 == 0 { duel(level, level - 1, *seed) == RED } else { duel(level - 1, level, *seed) == BLACK }).count();
            println!("level {level} beats the one below in {won} of {games}");
        }
    }

    #[test]
    #[ignore = "measures"]
    fn speed() {
        let mut game = Xiangqi::default();
        let (mut slowest, mut depths) = (std::time::Duration::ZERO, Vec::new());
        while game.outcome().is_none() && game.count() < 40 {
            let start = std::time::Instant::now();
            let thought = think(&game, 3, 1, &GO).unwrap();
            slowest = slowest.max(start.elapsed());
            depths.push(thought.depth);
            game.play(thought.it);
        }
        println!("slowest {slowest:?}, depths {depths:?}");
    }
}
