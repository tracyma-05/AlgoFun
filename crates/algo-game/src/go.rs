//! Go by the Chinese rules, and a computer player: Monte Carlo tree search, which plays random games to their end and
//! goes on with the moves that win most of them.

use algo_steps::Rng;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};

pub const SIDES: [usize; 3] = [9, 13, 19];
/// White gets it for moving second. The half point leaves no draw.
pub const KOMI: f32 = 7.5;
pub const BLACK: usize = 0;
pub const WHITE: usize = 1;

/// How many random games are played for a move. With 0 the computer only takes and saves stones that could be taken
/// next, and otherwise plays near other stones.
pub const LEVELS: [(&str, u32); 4] = [("入门", 0), ("初级", 150), ("中级", 1200), ("高级", 20_000)];
pub const DEFAULT_LEVEL: usize = 0;

const MAX_SIDE: usize = 19;
/// Every board has an edge around it, so that no neighbor is outside.
const WIDE: usize = MAX_SIDE + 2;
const AREA: usize = WIDE * WIDE;
const EMPTY: u8 = 2;
const EDGE: u8 = 3;

fn around(spot: usize) -> [usize; 4] {
    [spot - WIDE, spot - 1, spot + 1, spot + WIDE]
}

fn corners(spot: usize) -> [usize; 4] {
    [spot - WIDE - 1, spot - WIDE + 1, spot + WIDE - 1, spot + WIDE + 1]
}

/// The free cells next to a chain, each counted once for every stone it touches. When all of them are the same cell,
/// the square of their sum is their number times the sum of their squares.
#[derive(Clone, Copy, Default)]
struct Liberties {
    count: u32,
    sum: u32,
    squares: u32,
}

impl Liberties {
    fn add(&mut self, spot: usize) {
        let spot = spot as u32;
        (self.count, self.sum, self.squares) = (self.count + 1, self.sum + spot, self.squares + spot * spot);
    }

    fn remove(&mut self, spot: usize) {
        let spot = spot as u32;
        (self.count, self.sum, self.squares) = (self.count - 1, self.sum - spot, self.squares - spot * spot);
    }

    fn join(&mut self, other: Self) {
        (self.count, self.sum, self.squares) = (self.count + other.count, self.sum + other.sum, self.squares + other.squares);
    }

    /// The last free cell of a chain that can be taken next.
    fn only(self) -> Option<usize> {
        let is_one = self.count > 0 && u64::from(self.count) * u64::from(self.squares) == u64::from(self.sum) * u64::from(self.sum);
        is_one.then(|| (self.sum / self.count) as usize)
    }
}

/// The stones, kept so that random games are fast.
#[derive(Clone)]
struct Board {
    side: usize,
    colors: [u8; AREA],
    /// The stone that stands for the chain, and the next one in it, in a circle.
    heads: [u16; AREA],
    next: [u16; AREA],
    /// Only up to date for the head of a chain.
    liberties: [Liberties; AREA],
    /// The free cells in no order, and where each is in the list.
    free: [u16; MAX_SIDE * MAX_SIDE],
    places: [u16; AREA],
    free_count: usize,
    /// Where a single stone was just taken by a single stone, which cannot be answered in kind. 0 for nowhere.
    ko: usize,
    /// How many stones each player has taken.
    taken: [usize; 2],
}

impl Board {
    fn new(side: usize) -> Self {
        let mut board = Self {
            side,
            colors: [EDGE; AREA],
            heads: [0; AREA],
            next: [0; AREA],
            liberties: [Liberties::default(); AREA],
            free: [0; MAX_SIDE * MAX_SIDE],
            places: [0; AREA],
            free_count: 0,
            ko: 0,
            taken: [0; 2],
        };
        for at in 0..side * side {
            let spot = board.spot(at);
            board.empty(spot);
        }
        board
    }

    fn spot(&self, at: usize) -> usize {
        (at / self.side + 1) * WIDE + at % self.side + 1
    }

    fn at(&self, spot: usize) -> usize {
        (spot / WIDE - 1) * self.side + spot % WIDE - 1
    }

    fn free(&self) -> impl Iterator<Item = usize> {
        self.free[..self.free_count].iter().map(|spot| *spot as usize)
    }

    fn empty(&mut self, spot: usize) {
        self.colors[spot] = EMPTY;
        self.places[spot] = self.free_count as u16;
        self.free[self.free_count] = spot as u16;
        self.free_count += 1;
    }

    fn head(&self, spot: usize) -> usize {
        self.heads[spot] as usize
    }

    fn chain(&self, spot: usize) -> impl Iterator<Item = usize> {
        let mut next = Some(spot);
        std::iter::from_fn(move || {
            let here = next?;
            next = Some(self.next[here] as usize).filter(|n| *n != spot);
            Some(here)
        })
    }

    /// The last liberty of the chain of a stone.
    fn last_liberty(&self, spot: usize) -> Option<usize> {
        self.liberties[self.head(spot)].only()
    }

    /// By everything but earlier positions.
    fn is_legal(&self, spot: usize, color: u8) -> bool {
        spot != self.ko
            && self.colors[spot] == EMPTY
            && around(spot).into_iter().any(|n| match self.colors[n] {
                EMPTY => true,
                EDGE => false,
                other => (other == color) != self.last_liberty(n).is_some(),
            })
    }

    /// Sets a stone where it is legal.
    fn place(&mut self, spot: usize, color: u8) {
        self.free_count -= 1;
        let (hole, moved) = (self.places[spot], self.free[self.free_count]);
        self.free[hole as usize] = moved;
        self.places[moved as usize] = hole;

        self.colors[spot] = color;
        (self.heads[spot], self.next[spot]) = (spot as u16, spot as u16);
        self.liberties[spot] = Liberties::default();
        for n in around(spot) {
            match self.colors[n] {
                EMPTY => self.liberties[spot].add(n),
                EDGE => {}
                _ => self.liberties[self.heads[n] as usize].remove(spot),
            }
        }
        for n in around(spot) {
            if self.colors[n] == color && self.head(n) != self.head(spot) {
                self.join(n, spot);
            }
        }
        let (mut taken, mut last) = (0, 0);
        for n in around(spot) {
            if self.colors[n] == color ^ 1 && self.liberties[self.head(n)].count == 0 {
                taken += self.take(n);
                last = n;
            }
        }
        self.taken[color as usize] += taken;
        let is_single = self.next[spot] as usize == spot && self.liberties[spot].count == 1;
        self.ko = if taken == 1 && is_single { last } else { 0 };
    }

    fn join(&mut self, a: usize, b: usize) {
        let (head, other) = (self.head(a), self.head(b));
        self.liberties[head].join(self.liberties[other]);
        let mut spot = other;
        loop {
            self.heads[spot] = head as u16;
            spot = self.next[spot] as usize;
            if spot == other {
                break;
            }
        }
        self.next.swap(head, other);
    }

    fn take(&mut self, spot: usize) -> usize {
        let (mut here, mut count) = (spot, 0);
        loop {
            let next = self.next[here] as usize;
            self.empty(here);
            for n in around(here) {
                if self.colors[n] < EMPTY {
                    self.liberties[self.heads[n] as usize].add(here);
                }
            }
            count += 1;
            here = next;
            if here == spot {
                return count;
            }
        }
    }

    /// A cell that only an own stone would spoil.
    fn is_eye(&self, spot: usize, color: u8) -> bool {
        if !around(spot).into_iter().all(|n| self.colors[n] == color || self.colors[n] == EDGE) {
            return false;
        }
        let corners = corners(spot).map(|n| self.colors[n]);
        let edges = usize::from(corners.contains(&EDGE));
        corners.iter().filter(|c| **c == color ^ 1).count() + edges < 2
    }

    fn takes(&self, spot: usize, color: u8) -> bool {
        around(spot).into_iter().any(|n| self.colors[n] == color ^ 1 && self.last_liberty(n).is_some())
    }

    fn saves(&self, spot: usize, color: u8) -> bool {
        around(spot).into_iter().any(|n| self.colors[n] == color && self.last_liberty(n).is_some())
    }

    /// Whether the stone, or the chain it joins, could be taken with the next move.
    fn gives_away(&self, spot: usize, color: u8) -> bool {
        if self.takes(spot, color) {
            return false;
        }
        let mut found = None;
        let mut is_second = |n: usize| self.colors[n] == EMPTY && n != spot && *found.get_or_insert(n) != n;
        for n in around(spot) {
            if is_second(n) || (self.colors[n] == color && self.chain(n).any(|stone| around(stone).into_iter().any(&mut is_second))) {
                return false;
            }
        }
        true
    }

    /// Takes what the last move left to be taken, or saves what it threatens.
    fn answer(&self, last: usize, color: u8) -> Option<usize> {
        if last == 0 || self.colors[last] != color ^ 1 {
            return None;
        }
        if let Some(liberty) = self.last_liberty(last)
            && self.is_legal(liberty, color)
        {
            return Some(liberty);
        }
        around(last).into_iter().filter(|n| self.colors[*n] == color).find_map(|n| self.last_liberty(n)).filter(|liberty| self.is_legal(*liberty, color) && !self.gives_away(*liberty, color))
    }

    /// Any move that is legal and does not fill an own eye.
    fn any(&self, color: u8, rng: &mut Rng) -> Option<usize> {
        let from = rng.below(self.free_count);
        let (after, before) = (&self.free[from..self.free_count], &self.free[..from]);
        after.iter().chain(before).map(|spot| *spot as usize).find(|spot| self.is_legal(*spot, color) && !self.is_eye(*spot, color))
    }

    /// Plays to the end at random. `first` gets the player who first set a stone on each cell.
    fn finish(&mut self, mut color: u8, mut last: usize, rng: &mut Rng, first: &mut [u8; AREA]) {
        let mut passes = 0;
        for _ in 0..self.side * self.side * 3 {
            let spot = self.answer(last, color).or_else(|| self.any(color, rng));
            match spot {
                Some(spot) => {
                    self.place(spot, color);
                    if first[spot] == EMPTY {
                        first[spot] = color;
                    }
                    passes = 0;
                }
                None if passes == 1 => return,
                None => passes = 1,
            }
            last = spot.unwrap_or(0);
            color ^= 1;
        }
    }

    /// Whose cell it is after the end, when only eyes are free.
    fn owner(&self, spot: usize) -> u8 {
        match self.colors[spot] {
            EMPTY => around(spot).into_iter().map(|n| self.colors[n]).find(|c| *c < EMPTY).unwrap_or(EMPTY),
            color => color,
        }
    }

    fn spots(&self) -> impl Iterator<Item = usize> + use<> {
        let side = self.side;
        (1..=side).flat_map(move |row| (1..=side).map(move |column| row * WIDE + column))
    }

    /// Black's cells without white's, after the end.
    fn lead(&self) -> f32 {
        self.spots().map(|spot| [1., -1., 0.][self.owner(spot) as usize]).sum::<f32>() - KOMI
    }

    fn key(&self) -> u64 {
        self.spots().filter(|spot| self.colors[*spot] < EMPTY).fold(0, |key, spot| key ^ KEYS[self.colors[spot] as usize][spot])
    }
}

/// Random numbers. Those of all stones together stand for a position.
static KEYS: LazyLock<[[u64; AREA]; 2]> = LazyLock::new(|| {
    let mut rng = Rng::new(0x60);
    std::array::from_fn(|_| std::array::from_fn(|_| rng.next()))
});

/// The moves of a game; `None` is a pass. Black has the even ones.
#[derive(Clone)]
pub struct Go {
    board: Board,
    moves: Vec<Option<usize>>,
    /// All positions so far: none may come back.
    seen: Vec<u64>,
}

impl Go {
    /// A side that is not in [`SIDES`] becomes the smallest one.
    pub fn new(side: usize) -> Self {
        Self { board: Board::new(if SIDES.contains(&side) { side } else { SIDES[0] }), moves: Vec::new(), seen: vec![0] }
    }

    pub fn from_moves(side: usize, moves: &[Option<usize>]) -> Result<Self, &'static str> {
        let mut game = Self::new(side);
        moves.iter().try_for_each(|at| game.play(*at))?;
        Ok(game)
    }

    pub fn side(&self) -> usize {
        self.board.side
    }

    pub fn cells(&self) -> usize {
        self.side() * self.side()
    }

    pub fn moves(&self) -> &[Option<usize>] {
        &self.moves
    }

    pub fn turn(&self) -> usize {
        self.moves.len() % 2
    }

    pub fn stone(&self, at: usize) -> Option<usize> {
        let color = if at < self.cells() { self.board.colors[self.board.spot(at)] } else { EMPTY };
        (color < EMPTY).then_some(color as usize)
    }

    /// How many stones each player has taken.
    pub fn taken(&self) -> [usize; 2] {
        self.board.taken
    }

    /// Both have passed.
    pub fn is_over(&self) -> bool {
        matches!(self.moves[..], [.., None, None])
    }

    /// The board after a stone, or why it cannot be set.
    fn after(&self, at: usize) -> Result<Board, &'static str> {
        if at >= self.cells() || self.is_over() {
            return Err("不能下在这里");
        }
        let (spot, color) = (self.board.spot(at), self.turn() as u8);
        if self.board.colors[spot] != EMPTY {
            return Err("这里已经有棋子了");
        }
        if spot != self.board.ko && !self.board.is_legal(spot, color) {
            return Err("这里没有气，下了会被马上提掉");
        }
        let mut board = self.board.clone();
        board.place(spot, color);
        if self.seen.contains(&board.key()) {
            return Err("打劫：不能马上提回来，先在别处下一手");
        }
        Ok(board)
    }

    /// `None` passes. The reason if the move is not allowed.
    pub fn play(&mut self, at: Option<usize>) -> Result<(), &'static str> {
        match at {
            Some(at) => {
                self.board = self.after(at)?;
                self.seen.push(self.board.key());
            }
            None if self.is_over() => return Err("这一局已经结束"),
            None => self.board.ko = 0,
        }
        self.moves.push(at);
        Ok(())
    }

    pub fn undo(&mut self) {
        self.moves.pop();
        if let Ok(before) = Self::from_moves(self.side(), &self.moves) {
            *self = before;
        }
    }

    fn last_spot(&self) -> usize {
        self.moves.last().copied().flatten().map_or(0, |at| self.board.spot(at))
    }
}

/// Who has what at the end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Count {
    /// `None` for cells between both.
    pub owners: Vec<Option<usize>>,
    /// Stones that could not be saved; they count for the other player.
    pub dead: Vec<usize>,
    /// Cells of each player.
    pub cells: [usize; 2],
}

impl Count {
    /// How far black is ahead, in points. White's advantage for moving second is taken off.
    pub fn lead(&self) -> f32 {
        self.cells[0] as f32 - self.cells[1] as f32 - KOMI
    }
}

/// Enough to tell dead stones from living ones.
const JUDGE_GAMES: u32 = 1000;

/// Counts the cells. Which stones are dead is found out with random games: they are those that are mostly taken.
/// `None` if it was cancelled.
pub fn judge(game: &Go, cancel: &AtomicBool) -> Option<Count> {
    let chances = sample(&game.board, JUDGE_GAMES, &mut Rng::new(1), cancel)?;
    Some(count(&game.board, &chances))
}

/// Whose each cell is after random games: 1 for always black's, -1 for always white's. Either player goes first in
/// half of them: otherwise a cell that both need would look decided.
fn sample(board: &Board, games: u32, rng: &mut Rng, cancel: &AtomicBool) -> Option<[f32; AREA]> {
    let mut sums = [0; AREA];
    for i in 0..games {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let mut end = board.clone();
        end.finish((i % 2) as u8, 0, rng, &mut [EMPTY; AREA]);
        board.spots().for_each(|spot| sums[spot] += [1, -1, 0][end.owner(spot) as usize]);
    }
    Some(sums.map(|sum| sum as f32 / games as f32))
}

fn count(board: &Board, chances: &[f32; AREA]) -> Count {
    let mut rest = board.colors;
    for spot in board.spots().filter(|spot| board.colors[*spot] < EMPTY && board.head(*spot) == *spot) {
        let (sum, stones) = board.chain(spot).fold((0., 0.), |(sum, stones), stone| (sum + chances[stone], stones + 1.));
        let own = if board.colors[spot] as usize == BLACK { sum / stones } else { -sum / stones };
        if own < 0. {
            board.chain(spot).for_each(|stone| rest[stone] = EMPTY);
        }
    }
    let mut owners = [EMPTY; AREA];
    let mut visited = [false; AREA];
    for start in board.spots() {
        if rest[start] < EMPTY {
            owners[start] = rest[start];
        } else if !std::mem::replace(&mut visited[start], true) {
            let (mut region, mut touched, mut i) = (vec![start], [false; 2], 0);
            while let Some(spot) = region.get(i).copied() {
                for n in around(spot) {
                    match rest[n] {
                        EMPTY if !std::mem::replace(&mut visited[n], true) => region.push(n),
                        color if color < EMPTY => touched[color as usize] = true,
                        _ => {}
                    }
                }
                i += 1;
            }
            for spot in region {
                owners[spot] = match touched {
                    [true, false] => BLACK as u8,
                    [false, true] => WHITE as u8,
                    // Not closed yet: only what is clear counts.
                    _ if chances[spot] > 0.7 => BLACK as u8,
                    _ if chances[spot] < -0.7 => WHITE as u8,
                    _ => EMPTY,
                };
            }
        }
    }
    let owner = |spot: usize| Some(owners[spot] as usize).filter(|o| *o < 2);
    let cells = [BLACK, WHITE].map(|color| board.spots().filter(|spot| owner(*spot) == Some(color)).count());
    let dead = board.spots().filter(|spot| board.colors[*spot] < EMPTY && rest[*spot] == EMPTY).map(|spot| board.at(spot)).collect();
    Count { owners: board.spots().map(owner).collect(), dead, cells }
}

/// What the computer found, and how much work it was.
#[derive(Debug, Clone, PartialEq)]
pub struct Thought {
    /// `None` passes.
    pub at: Option<usize>,
    /// The moves that were tried most, the best first.
    pub considered: Vec<usize>,
    /// Random games.
    pub games: u32,
    /// The share of them that were won.
    pub won: f32,
}

const SAMPLES: u32 = 150;
/// A cell that is the same player's in so many random games is not worth a move.
const SETTLED: f32 = 0.9;
const SHOWN: usize = 8;

/// A good move for whose turn it is. `None` when the game is over or it was cancelled.
pub fn think(game: &Go, level: usize, seed: u64, cancel: &AtomicBool) -> Option<Thought> {
    if game.is_over() {
        return None;
    }
    let mut rng = Rng::new(seed);
    let only = |at: Option<usize>| Some(Thought { at, considered: at.into_iter().collect(), games: 0, won: 0. });
    if let Some(at) = opening(game, &mut rng) {
        return only(Some(at));
    }
    let (board, color) = (&game.board, game.turn() as u8);
    let chances = sample(board, SAMPLES, &mut rng, cancel)?;
    // Random players take a long time to find the one move that takes or saves a chain, so its cell can look decided.
    let is_urgent = |spot: usize| board.takes(spot, color) || (board.saves(spot, color) && !board.gives_away(spot, color));
    let useful: Vec<usize> = board.free().filter(|spot| (chances[*spot].abs() < SETTLED || is_urgent(*spot)) && !board.is_eye(*spot, color) && game.after(board.at(*spot)).is_ok()).collect();
    let is_asked = game.moves.last() == Some(&None);
    let (_, games) = LEVELS[level.min(LEVELS.len() - 1)];
    if useful.is_empty() {
        return only(None);
    }
    if is_asked {
        let count = judge(game, cancel)?;
        let is_ahead = (count.lead() > 0.) == (game.turn() == BLACK);
        if is_closed(game, &count) && (games == 0 || is_ahead) {
            return only(None);
        }
    }
    if games == 0 {
        return only(simple(board, color, &useful, &mut rng).map(|spot| board.at(spot)));
    }
    let mut thought = Tree::new(board, color, game.last_spot(), &useful).grow(games, &mut rng, cancel)?;
    if is_asked && thought.won < HOPELESS {
        thought.at = None;
    }
    Some(thought)
}

/// The computer answers a pass with a pass when it wins fewer games than this.
const HOPELESS: f32 = 0.1;

/// Whether the borders are drawn: hardly a free cell can be reached by both players.
fn is_closed(game: &Go, count: &Count) -> bool {
    let open = count.owners.iter().filter(|o| o.is_none()).count();
    game.board.free_count * 5 <= game.cells() * 4 && open <= game.side()
}

/// The middle of a small board, and the empty corners of a large one: random games say little about such moves.
fn opening(game: &Go, rng: &mut Rng) -> Option<usize> {
    let side = game.side();
    if side == SIDES[0] {
        return (game.board.free_count == game.cells()).then_some(side * side / 2);
    }
    let reach = side / 2 - 1;
    let mut corners: Vec<[bool; 2]> = [[false, false], [false, true], [true, false], [true, true]].to_vec();
    let place = |[bottom, right]: [bool; 2], row: usize, column: usize| {
        let row = if bottom { side - 1 - row } else { row };
        row * side + if right { side - 1 - column } else { column }
    };
    corners.retain(|corner| (0..reach * reach).all(|i| game.stone(place(*corner, i / reach, i % reach)).is_none()));
    let corner = *corners.get(rng.below(corners.len()))?;
    let (row, column) = [(3, 3), (2, 3), (3, 2)][rng.below(3)];
    Some(place(corner, row, column))
}

/// Takes and saves stones, and otherwise plays anywhere near others.
fn simple(board: &Board, color: u8, useful: &[usize], rng: &mut Rng) -> Option<usize> {
    let mut pick = |fits: &dyn Fn(usize) -> bool| {
        let fitting: Vec<usize> = useful.iter().copied().filter(|spot| fits(*spot)).collect();
        fitting.get(rng.below(fitting.len())).copied()
    };
    let is_safe = |spot: usize| !board.gives_away(spot, color);
    let is_inside = |spot: usize| around(spot).into_iter().all(|n| board.colors[n] != EDGE);
    let is_near = |spot: usize| around(spot).into_iter().chain(corners(spot)).any(|n| board.colors[n] < EMPTY);
    pick(&|spot| board.takes(spot, color))
        .or_else(|| pick(&|spot| board.saves(spot, color) && is_safe(spot)))
        .or_else(|| pick(&|spot| is_near(spot) && is_inside(spot) && is_safe(spot)))
        .or_else(|| pick(&is_safe))
}

/// A move in the tree. Wins are those of the player who makes it.
struct Node {
    /// 0 for a pass.
    spot: u16,
    children: std::ops::Range<u32>,
    visits: f32,
    wins: f32,
    /// Games in which the player made this move at any later time. They tell sooner which moves are good.
    later_visits: f32,
    later_wins: f32,
}

/// Until then, games with the move at any time count more than those with the move now.
const TRUST: f32 = 600.;
const CURIOSITY: f32 = 0.25;
/// A move gets its own answers in the tree once it was tried so often.
const RIPE: f32 = 4.;
/// Ends the growth, not the search.
const MAX_NODES: usize = 1_000_000;

struct Tree<'a> {
    board: &'a Board,
    color: u8,
    last: usize,
    nodes: Vec<Node>,
}

impl<'a> Tree<'a> {
    fn new(board: &'a Board, color: u8, last: usize, moves: &[usize]) -> Self {
        let root = Node { spot: last as u16, children: 0..0, visits: 0., wins: 0., later_visits: 0., later_wins: 0. };
        let mut tree = Self { board, color, last, nodes: vec![root] };
        tree.open(0, board, color, last, moves);
        tree
    }

    /// Adds the moves with a first guess of how good they are.
    fn open(&mut self, node: usize, board: &Board, color: u8, last: usize, moves: &[usize]) {
        let from = self.nodes.len() as u32;
        for spot in moves {
            let (mut visits, mut wins) = (10., 5.);
            let mut guess = |weight: f32, share: f32| (visits, wins) = (visits + weight, wins + weight * share);
            if board.takes(*spot, color) {
                guess(12., 1.);
            } else if board.gives_away(*spot, color) {
                guess(15., 0.);
            } else if board.saves(*spot, color) {
                guess(10., 1.);
            }
            let distance = (spot / WIDE).abs_diff(last / WIDE) + (spot % WIDE).abs_diff(last % WIDE);
            if last > 0 && distance <= 2 {
                guess(6., 0.9);
            }
            let is_alone = around(*spot).into_iter().chain(corners(*spot)).all(|n| board.colors[n] >= EMPTY);
            if is_alone {
                let line = [spot / WIDE, spot % WIDE].map(|i| i.min(board.side + 1 - i)).into_iter().min().unwrap_or(1);
                match line {
                    1 => guess(15., 0.),
                    2 => guess(8., 0.2),
                    3 | 4 => guess(6., 0.8),
                    _ => {}
                }
            }
            self.nodes.push(Node { spot: *spot as u16, children: 0..0, visits: 0., wins: 0., later_visits: visits, later_wins: wins });
        }
        if moves.is_empty() {
            self.nodes.push(Node { spot: 0, children: 0..0, visits: 0., wins: 0., later_visits: 10., later_wins: 5. });
        }
        self.nodes[node].children = from..self.nodes.len() as u32;
    }

    fn children(&self, node: usize) -> std::ops::Range<usize> {
        self.nodes[node].children.start as usize..self.nodes[node].children.end as usize
    }

    /// The move to try next: one that wins often, or that was not tried much yet.
    fn choose(&self, node: usize) -> Option<usize> {
        let spread = CURIOSITY * (self.nodes[node].visits + 1.).ln().sqrt();
        let promise = |child: &Node| {
            let trust = (TRUST / (3. * child.visits + TRUST)).sqrt();
            let now = if child.visits > 0. { child.wins / child.visits } else { 0. };
            (1. - trust) * now + trust * child.later_wins / child.later_visits + spread / (child.visits + 1.).sqrt() * (1. - trust)
        };
        self.children(node).map(|child| (promise(&self.nodes[child]), child)).max_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, child)| child)
    }

    fn try_once(&mut self, rng: &mut Rng) {
        let mut board = self.board.clone();
        let mut first = [EMPTY; AREA];
        let (mut color, mut last, mut node, mut path) = (self.color, self.last, 0, vec![0]);
        let mut passes = 0;
        while passes < 2 {
            let Some(child) = self.choose(node) else { break };
            node = child;
            path.push(node);
            last = self.nodes[node].spot as usize;
            if last == 0 {
                passes += 1;
                board.ko = 0;
            } else {
                passes = 0;
                board.place(last, color);
                if first[last] == EMPTY {
                    first[last] = color;
                }
            }
            color ^= 1;
            if self.nodes[node].children.is_empty() && self.nodes[node].visits >= RIPE && self.nodes.len() < MAX_NODES {
                let moves: Vec<usize> = board.free().filter(|spot| board.is_legal(*spot, color) && !board.is_eye(*spot, color)).collect();
                self.open(node, &board, color, last, &moves);
            }
        }
        board.finish(color, last, rng, &mut first);
        let black_wins = board.lead() > 0.;
        let win = |color: u8| if (color as usize == BLACK) == black_wins { 1. } else { 0. };
        // Whoever moves after the first node of the path.
        let mut color = self.color;
        for node in path {
            let it = &mut self.nodes[node];
            it.visits += 1.;
            it.wins += win(color ^ 1);
            for child in self.children(node) {
                let child = &mut self.nodes[child];
                if first[child.spot as usize] == color {
                    child.later_visits += 1.;
                    child.later_wins += win(color);
                }
            }
            color ^= 1;
        }
    }

    fn grow(mut self, games: u32, rng: &mut Rng, cancel: &AtomicBool) -> Option<Thought> {
        for _ in 0..games {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            self.try_once(rng);
        }
        let mut tried: Vec<&Node> = self.nodes[self.children(0)].iter().filter(|n| n.visits > 0. && n.spot > 0).collect();
        tried.sort_by(|a, b| b.visits.total_cmp(&a.visits));
        tried.truncate(SHOWN);
        let best = tried.first()?;
        Some(Thought { at: Some(self.board.at(best.spot as usize)), considered: tried.iter().map(|n| self.board.at(n.spot as usize)).collect(), games, won: best.wins / best.visits })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static GO: AtomicBool = AtomicBool::new(false);

    /// Black is `x`, white `o`; black moves next.
    fn game(rows: &[&str]) -> Go {
        let mut game = Go::new(rows.len());
        for (at, stone) in rows.iter().flat_map(|row| row.chars()).enumerate() {
            let spot = game.board.spot(at);
            match stone {
                'x' => game.board.place(spot, BLACK as u8),
                'o' => game.board.place(spot, WHITE as u8),
                _ => {}
            }
        }
        game.seen = vec![game.board.key()];
        game
    }

    const CORNER: [&str; 9] = [".xo......", "xo.......", "o........", ".........", ".........", ".........", ".........", ".........", "........."];

    #[test]
    fn chains_and_liberties_are_the_same_as_counted_slowly() {
        let mut rng = Rng::new(4);
        for side in SIDES {
            let (mut board, mut color) = (Board::new(side), 0);
            for _ in 0..side * side * 2 {
                let Some(spot) = board.any(color, &mut rng) else { break };
                board.place(spot, color);
                color ^= 1;
                for stone in board.spots().filter(|spot| board.colors[*spot] < EMPTY) {
                    let mut chain = vec![stone];
                    let mut i = 0;
                    while i < chain.len() {
                        let more: Vec<usize> = around(chain[i]).into_iter().filter(|n| board.colors[*n] == board.colors[stone] && !chain.contains(n)).collect();
                        chain.extend(more);
                        i += 1;
                    }
                    let mut liberties: Vec<usize> = chain.iter().flat_map(|s| around(*s)).filter(|n| board.colors[*n] == EMPTY).collect();
                    liberties.sort_unstable();
                    liberties.dedup();
                    assert!(!liberties.is_empty());
                    assert_eq!(board.last_liberty(stone), (liberties.len() == 1).then(|| liberties[0]));
                    let mut listed: Vec<usize> = board.chain(stone).collect();
                    listed.sort_unstable();
                    chain.sort_unstable();
                    assert_eq!(listed, chain);
                }
                assert_eq!(board.free_count, board.spots().filter(|spot| board.colors[*spot] == EMPTY).count());
            }
        }
    }

    #[test]
    fn stones_without_liberties_are_taken() {
        let mut it = game(&CORNER);
        it.play(Some(80)).unwrap();
        it.play(Some(0)).unwrap();
        assert_eq!((it.stone(0), it.stone(1), it.stone(9)), (Some(WHITE), None, None));
        assert_eq!(it.taken(), [0, 2]);
        it.undo();
        assert_eq!(it.moves().len(), 1);
    }

    #[test]
    fn a_stone_needs_a_liberty() {
        let mut it = game(&[".o.......", "o........", ".........", ".........", ".........", ".........", ".........", ".........", "........."]);
        assert!(it.play(Some(0)).is_err_and(|why| why.contains("没有气")));
        assert!(it.play(Some(1)).is_err() && it.play(Some(81)).is_err());
        assert!(it.moves().is_empty());
    }

    #[test]
    fn a_position_does_not_come_back() {
        let mut it = game(&[".xo......", "x.xo.....", ".xo......", ".........", ".........", ".........", ".........", ".........", "........."]);
        it.play(Some(80)).unwrap();
        // White takes one stone and black may not take back at once.
        it.play(Some(10)).unwrap();
        assert_eq!(it.stone(11), None);
        assert!(it.play(Some(11)).is_err_and(|why| why.contains("打劫")));
        it.play(Some(70)).unwrap();
        it.play(Some(60)).unwrap();
        assert_eq!(it.play(Some(11)), Ok(()));
        assert!(it.play(Some(10)).is_err_and(|why| why.contains("打劫")));
    }

    /// Black has the left, white the right.
    const DIVIDED: [&str; 9] = ["...xo....", "...xo....", "...xo....", "...xo....", "...xo.x..", "...xo....", ".o.xo....", "...xo....", "...xo...."];

    #[test]
    fn the_end_is_counted_without_dead_stones() {
        let mut it = game(&DIVIDED);
        it.play(None).unwrap();
        assert!(!it.is_over());
        it.play(None).unwrap();
        assert!(it.is_over() && it.play(None).is_err() && it.play(Some(0)).is_err());
        let count = judge(&it, &GO).unwrap();
        assert_eq!((count.cells, count.dead.clone()), ([36, 45], vec![4 * 9 + 6, 6 * 9 + 1]));
        assert_eq!(count.lead(), -16.5);
        assert_eq!(judge(&it, &AtomicBool::new(true)), None);
    }

    #[test]
    fn the_computer_takes_the_stones_that_decide_the_game() {
        // Both have a row that can be taken: who comes first wins. Black takes, or saves the own row and then takes.
        let rows = [".........", ".........", "xxxxxxx.x", "oooooooox", "xxxxxxxx.", "ooooooooo", ".........", ".........", "........."];
        for level in 0..LEVELS.len() - 1 {
            for seed in 0..3 {
                let thought = think(&game(&rows), level, seed, &GO).unwrap();
                let at = thought.at.unwrap();
                assert!(at == 2 * 9 + 7 || (level > 0 && at == 4 * 9 + 8), "level {level}: {at}");
                assert!(thought.considered.contains(&at));
                assert_eq!(thought.games, LEVELS[level].1);
            }
        }
    }

    #[test]
    fn a_pass_ends_a_decided_game() {
        for level in 0..LEVELS.len() - 1 {
            let mut it = game(&DIVIDED);
            it.play(None).unwrap();
            assert_eq!(think(&it, level, 1, &GO).unwrap().at, None, "white is ahead");
            it.play(None).unwrap();
            assert_eq!(think(&it, level, 1, &GO), None);
        }
        let mut early = Go::new(9);
        early.play(Some(40)).unwrap();
        early.play(None).unwrap();
        assert!(think(&early, 0, 1, &GO).unwrap().at.is_some(), "nothing is decided");
    }

    #[test]
    fn corners_come_first_on_large_boards() {
        for side in [13, 19] {
            let mut it = Go::new(side);
            for seed in 0..4 {
                let at = think(&it, 1, seed, &GO).unwrap().at.unwrap();
                assert!([at / side, at % side].iter().all(|i| [2, 3].contains(&(*i).min(side - 1 - i))));
                it.play(Some(at)).unwrap();
            }
            assert!(opening(&it, &mut Rng::new(1)).is_none());
        }
    }

    #[test]
    fn a_cancelled_search_has_no_result() {
        let it = Go::from_moves(9, &[Some(40), Some(41)]).unwrap();
        assert_eq!(think(&it, 3, 0, &AtomicBool::new(true)), None);
    }

    /// How far black is ahead at the end, and how many moves it took.
    fn duel(side: usize, levels: [usize; 2], seed: u64) -> (f32, usize) {
        let mut it = Go::new(side);
        while !it.is_over() && it.moves().len() < 3 * it.cells() {
            let at = think(&it, levels[it.turn()], seed * 1000 + it.moves().len() as u64, &GO).unwrap().at;
            it.play(at).unwrap();
        }
        assert!(it.is_over(), "the game ends");
        (judge(&it, &GO).unwrap().lead(), it.moves().len())
    }

    #[test]
    fn games_come_to_an_end() {
        for seed in 0..2 {
            let (_, moves) = duel(9, [0, 0], seed);
            assert!(moves > 20, "{moves}");
        }
    }

    #[test]
    #[ignore = "measures"]
    fn strength() {
        use rayon::prelude::*;
        for (level, games) in [(1, 20), (2, 20), (3, 8)] {
            let results: Vec<(bool, usize)> = (0..games)
                .into_par_iter()
                .map(|seed| {
                    let is_black = seed % 2 == 0;
                    let (lead, moves) = duel(9, if is_black { [level, level - 1] } else { [level - 1, level] }, seed);
                    ((lead > 0.) == is_black, moves)
                })
                .collect();
            println!("level {level} beats the one below in {} of {games}, moves {:?}", results.iter().filter(|r| r.0).count(), results.iter().map(|r| r.1).collect::<Vec<_>>());
        }
    }

    #[test]
    #[ignore = "measures"]
    fn speed() {
        for side in SIDES {
            let moves: Vec<Option<usize>> = [side * 2 + 2, side * 3 - 3, side * (side - 3) + 2, side * (side - 2) - 3].map(Some).to_vec();
            let it = Go::from_moves(side, &moves).unwrap();
            let start = std::time::Instant::now();
            let thought = think(&it, 3, 1, &GO).unwrap();
            let time = start.elapsed();
            let start = std::time::Instant::now();
            judge(&it, &GO);
            println!("{side}: {time:?}, won {:.2}, judged in {:?}", thought.won, start.elapsed());
        }
    }
}
