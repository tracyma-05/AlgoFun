//! The games that are played by hand: what the page can do in them, and what it sees.

use algo_game::calendar::{self, Date, Form, Kind, Placed, Puzzle, SIDE};
use algo_game::go::{self, Go};
use algo_game::gomoku::{self, Gomoku};
use algo_game::guess::{self, Answer, Code, Guessing};
use algo_game::life::{Life, PATTERNS};
use algo_game::lights::Lights;
use algo_game::mines::{Cover, Mines, State};
use algo_game::sudoku::Sudoku;
use algo_game::xiangqi::{self, Move, Xiangqi};
use serde::{Deserialize, Serialize};
use std::sync::atomic::AtomicBool;

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum LifeAct {
    Look,
    Step,
    Place { pattern: usize },
    Set { row: usize, column: usize, alive: bool },
    Scatter { seed: u32 },
    Clear,
}

#[derive(Serialize)]
pub struct LifeView {
    /// `1` is alive; row after row.
    cells: String,
    generation: u64,
    count: usize,
}

pub fn life(life: &mut Life, act: LifeAct) -> Result<LifeView, String> {
    const SHARE: f64 = 0.28;
    match act {
        LifeAct::Look => {}
        LifeAct::Step => life.step(),
        LifeAct::Place { pattern } => life.place(PATTERNS.get(pattern).ok_or("没有这个图案")?),
        LifeAct::Set { row, column, alive } => life.set(row, column, alive),
        LifeAct::Scatter { seed } => life.scatter(SHARE, seed.into()),
        LifeAct::Clear => life.clear(),
    }
    Ok(LifeView { cells: life.cells().iter().map(|c| if *c { '1' } else { '0' }).collect(), generation: life.generation, count: life.count() })
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum MinesAct {
    Look,
    /// Opens a closed field, or what is around an open one.
    Open { at: usize },
    Flag { at: usize },
}

#[derive(Serialize)]
pub struct MinesView {
    rows: usize,
    columns: usize,
    mines: usize,
    flags: usize,
    started: bool,
    state: &'static str,
    /// The mine that was opened.
    hit: Option<usize>,
    /// `.` closed, `f` flagged, a digit when open; when it is over also `*` for a mine and `x` for a wrong flag.
    fields: String,
}

pub fn mines(game: &mut Mines, act: MinesAct) -> Result<MinesView, String> {
    let known = |at: usize| if at < game.fields().len() { Ok(at) } else { Err("没有这一格".to_string()) };
    match act {
        MinesAct::Look => {}
        MinesAct::Open { at } => {
            let at = known(at)?;
            if game.fields()[at].cover == Cover::Open { game.open_around(at) } else { game.open(at) }
        }
        MinesAct::Flag { at } => {
            let at = known(at)?;
            game.toggle_flag(at);
        }
    }
    let is_over = game.state() != State::Playing;
    let field = |f: &algo_game::mines::Field| match f.cover {
        Cover::Flagged if is_over && !f.mine => 'x',
        Cover::Flagged => 'f',
        Cover::Closed if is_over && f.mine => '*',
        Cover::Closed => '.',
        Cover::Open => char::from(b'0' + f.near),
    };
    let (state, hit) = match game.state() {
        State::Playing => ("playing", None),
        State::Won => ("won", None),
        State::Lost(at) => ("lost", Some(at)),
    };
    Ok(MinesView { rows: game.rows, columns: game.columns, mines: game.mines, flags: game.flags(), started: game.has_started(), state, hit, fields: game.fields().iter().map(field).collect() })
}

/// `month` and `day` count from 1, `weekday` from 0 for Sunday.
#[derive(Deserialize, Clone, Copy)]
pub struct Day {
    month: usize,
    day: usize,
    weekday: usize,
}

/// A piece on the board with the numbers of its cells.
#[derive(Deserialize, Serialize)]
pub struct Lying {
    piece: usize,
    cells: Vec<usize>,
}

impl Lying {
    fn from(placed: &Placed) -> Self {
        Self { piece: placed.piece, cells: numbers(placed.cells) }
    }

    fn placed(&self) -> Placed {
        Placed { piece: self.piece, cells: self.cells.iter().filter(|c| **c < SIDE * SIDE).fold(0, |bits, c| bits | 1 << c) }
    }
}

fn numbers(cells: u64) -> Vec<usize> {
    (0..SIDE * SIDE).filter(|i| cells >> i & 1 == 1).collect()
}

pub struct Calendar {
    puzzle: Puzzle,
    /// As the pieces are turned now.
    forms: Vec<Form>,
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum CalendarAct {
    Look,
    /// Puts a piece down with the corner of its form at a place.
    Place { piece: usize, row: isize, column: isize },
    /// Takes the piece at a place from the board.
    Lift { row: usize, column: usize },
    Rotate { piece: usize },
    Flip { piece: usize },
    Undo,
    Clear,
    Show { pieces: Vec<Lying> },
}

#[derive(Serialize)]
pub struct CalendarView {
    labels: Vec<Option<String>>,
    /// The date.
    marks: Vec<usize>,
    /// The piece on each cell.
    owners: Vec<Option<usize>>,
    /// Cells that still have to be covered.
    free: Vec<usize>,
    pieces: Vec<Lying>,
    forms: Vec<Form>,
    solved: bool,
    /// The piece that was lifted, and which of its cells was taken.
    lifted: Option<(usize, (usize, usize))>,
}

fn day(kind: Kind, day: Day) -> Result<(Kind, Date), String> {
    if !(1..=12).contains(&day.month) || !(1..=31).contains(&day.day) || day.weekday > 6 {
        return Err("没有这一天".to_string());
    }
    Ok((kind, Date { month: day.month, day: day.day, weekday: day.weekday }))
}

fn kind(with_week: bool) -> Kind {
    if with_week { Kind::WithWeek } else { Kind::WithoutWeek }
}

impl Calendar {
    pub fn new(with_week: bool, date: Day) -> Result<Self, String> {
        let (kind, date) = day(kind(with_week), date)?;
        Ok(Self { puzzle: Puzzle::new(kind, date), forms: (0..kind.pieces()).map(|piece| kind.form(piece)).collect() })
    }

    pub fn act(&mut self, act: CalendarAct) -> Result<CalendarView, String> {
        let known = |piece: usize| if piece < self.forms.len() { Ok(piece) } else { Err("没有这一块".to_string()) };
        let mut lifted = None;
        match act {
            CalendarAct::Look => {}
            CalendarAct::Place { piece, row, column } => {
                let piece = known(piece)?;
                if let Some(cells) = calendar::covered(&self.forms[piece], row, column) {
                    self.puzzle.place(piece, cells);
                }
            }
            CalendarAct::Lift { row, column } => {
                let on_board = if row < SIDE && column < SIDE { self.puzzle.piece_at(row, column) } else { None };
                if let Some(placed) = on_board.and_then(|piece| self.puzzle.placed().iter().find(|p| p.piece == piece)).copied() {
                    let (form, corner) = form_of(placed.cells);
                    self.forms[placed.piece] = form;
                    self.puzzle.remove(placed.piece);
                    lifted = Some((placed.piece, (row - corner.0, column - corner.1)));
                }
            }
            CalendarAct::Rotate { piece } => {
                let piece = known(piece)?;
                self.forms[piece] = calendar::rotated(&self.forms[piece]);
            }
            CalendarAct::Flip { piece } => {
                let piece = known(piece)?;
                self.forms[piece] = calendar::flipped(&self.forms[piece]);
            }
            CalendarAct::Undo => {
                self.puzzle.undo();
            }
            CalendarAct::Clear => self.puzzle.clear(),
            CalendarAct::Show { pieces } => {
                pieces.iter().try_for_each(|p| known(p.piece).map(|_| ()))?;
                self.puzzle.show(&pieces.iter().map(Lying::placed).collect::<Vec<_>>());
            }
        }
        Ok(self.view(lifted))
    }

    fn view(&self, lifted: Option<(usize, (usize, usize))>) -> CalendarView {
        let kind = self.puzzle.kind;
        let places = || (0..SIDE * SIDE).map(|i| (i / SIDE, i % SIDE));
        CalendarView {
            labels: places().map(|(r, c)| kind.label(r, c)).collect(),
            marks: numbers(kind.marks(self.puzzle.date)),
            owners: places().map(|(r, c)| self.puzzle.piece_at(r, c)).collect(),
            free: numbers(self.puzzle.free()),
            pieces: self.puzzle.placed().iter().map(Lying::from).collect(),
            forms: self.forms.clone(),
            solved: self.puzzle.is_solved(),
            lifted,
        }
    }
}

/// The form and where its corner is.
fn form_of(cells: u64) -> (Form, (usize, usize)) {
    let all: Vec<(usize, usize)> = numbers(cells).into_iter().map(|i| (i / SIDE, i % SIDE)).collect();
    let (top, left) = (all.iter().map(|c| c.0).min().unwrap_or(0), all.iter().map(|c| c.1).min().unwrap_or(0));
    (all.into_iter().map(|(r, c)| (r - top, c - left)).collect(), (top, left))
}

/// Takes a while: call it in a worker, which can be ended.
pub fn solve(with_week: bool, date: Day, pieces: &[Lying], limit: usize) -> Result<Vec<Vec<Lying>>, String> {
    let (kind, date) = day(kind(with_week), date)?;
    let mut puzzle = Puzzle::new(kind, date);
    for piece in pieces {
        if piece.piece >= kind.pieces() || !puzzle.place(piece.piece, piece.placed().cells) {
            return Err("这些拼块放不下".to_string());
        }
    }
    let found = calendar::solve(&puzzle, limit, &AtomicBool::new(false));
    Ok(found.iter().map(|solution| solution.iter().map(Lying::from).collect()).collect())
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum LightsAct {
    Look,
    Press { at: usize },
    Restart,
}

#[derive(Serialize)]
pub struct LightsView {
    side: usize,
    /// `1` is lit; row after row.
    lamps: String,
    presses: usize,
    done: bool,
    /// The fewest lamps that have to be pressed from here.
    solution: Vec<usize>,
}

pub fn lights(game: &mut Lights, act: LightsAct) -> LightsView {
    match act {
        LightsAct::Look => {}
        LightsAct::Press { at } => game.press(at),
        LightsAct::Restart => game.restart(),
    }
    let lamps = (0..game.lamps()).map(|at| if game.is_lit(at) { '1' } else { '0' }).collect();
    LightsView { side: game.side, lamps, presses: game.presses, done: game.is_done(), solution: game.solution() }
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum SudokuAct {
    Look,
    /// 0 empties the cell.
    Set { at: usize, digit: u8 },
    Note { at: usize, digit: u8 },
    Undo,
    Clear,
    Solve,
    /// Does the next step, unless a wrong digit is in the way.
    Hint,
}

#[derive(Serialize)]
pub struct SudokuView {
    side: usize,
    /// Rows and columns of a block.
    block: usize,
    /// 0 is an empty cell.
    digits: Vec<u8>,
    given: Vec<bool>,
    clashes: Vec<bool>,
    /// Bit `d` for a note of digit `d`.
    notes: Vec<u16>,
    blanks: usize,
    solved: bool,
    #[serde(rename = "canUndo")]
    can_undo: bool,
    hint: Option<SudokuHint>,
}

#[derive(Serialize)]
struct SudokuHint {
    at: usize,
    wrong: bool,
    why: String,
}

pub fn sudoku(game: &mut Sudoku, act: SudokuAct) -> SudokuView {
    let mut hint = None;
    match act {
        SudokuAct::Look => {}
        SudokuAct::Set { at, digit } => game.set(at, digit),
        SudokuAct::Note { at, digit } => game.toggle_note(at, digit),
        SudokuAct::Undo => game.undo(),
        SudokuAct::Clear => game.clear(),
        SudokuAct::Solve => game.solve(),
        SudokuAct::Hint => {
            hint = game.hint().map(|hint| {
                if let Some(digit) = hint.digit {
                    game.set(hint.at, digit);
                }
                SudokuHint { at: hint.at, wrong: hint.digit.is_none(), why: hint.why }
            });
        }
    }
    let cells = || 0..game.cells();
    SudokuView {
        side: game.side(),
        block: game.block(),
        digits: cells().map(|at| game.digit(at)).collect(),
        given: cells().map(|at| game.is_given(at)).collect(),
        clashes: cells().map(|at| game.clashes(at)).collect(),
        notes: cells().map(|at| game.notes(at)).collect(),
        blanks: game.blanks(),
        solved: game.is_solved(),
        can_undo: game.can_undo(),
        hint,
    }
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum GuessAct {
    Look,
    /// The player guesses.
    Guess { code: String },
    /// The player answers the computer.
    Answer { right: u8, moved: u8 },
    Undo,
    /// Tells the best guess for the player.
    Advise,
}

#[derive(Serialize)]
struct GuessTurn {
    guess: String,
    right: u8,
    moved: u8,
    left: usize,
}

#[derive(Serialize)]
pub struct GuessView {
    turns: Vec<GuessTurn>,
    left: usize,
    state: &'static str,
    /// Only told when it is over.
    secret: Option<String>,
    /// What the computer guesses, and the answers that are possible.
    next: Option<String>,
    answers: Vec<(u8, u8)>,
    advice: Option<String>,
}

pub fn guess(game: &mut Guessing, act: GuessAct) -> Result<GuessView, String> {
    let mut advice = None;
    match act {
        GuessAct::Look => {}
        GuessAct::Guess { code } => game.guess(Code::parse(&code)?),
        GuessAct::Answer { right, moved } => game.answer(Answer { right, moved }),
        GuessAct::Undo => game.undo(),
        GuessAct::Advise => advice = Some(game.best_guess().to_string()),
    }
    Ok(GuessView {
        turns: game.turns().iter().map(|t| GuessTurn { guess: t.guess.to_string(), right: t.answer.right, moved: t.answer.moved, left: t.left }).collect(),
        left: game.left(),
        state: match game.state() {
            guess::State::Playing => "playing",
            guess::State::Won => "won",
            guess::State::Lost => "lost",
        },
        secret: game.secret().map(|c| c.to_string()),
        next: game.next().map(|c| c.to_string()),
        answers: game.answers().iter().map(|a| (a.right, a.moved)).collect(),
        advice,
    })
}

#[derive(Serialize)]
pub struct GomokuView {
    /// The stones that won.
    line: Vec<usize>,
    over: bool,
}

#[derive(Serialize)]
pub struct GomokuThought {
    at: usize,
    considered: Vec<usize>,
    depth: usize,
    positions: u64,
    pruned: u64,
}

fn game_of(moves: &[usize]) -> Result<Gomoku, String> {
    Gomoku::from_moves(moves).ok_or("不能下在这里".to_string())
}

pub fn gomoku(moves: &[usize]) -> Result<GomokuView, String> {
    let game = game_of(moves)?;
    Ok(GomokuView { line: game.line().to_vec(), over: game.is_over() })
}

/// Takes a while: call it in a worker, which can be ended.
pub fn gomoku_think(moves: &[usize], level: usize, seed: u32) -> Result<GomokuThought, String> {
    let thought = gomoku::think(&game_of(moves)?, level, seed.into(), &AtomicBool::new(false)).ok_or("这一局已经结束")?;
    Ok(GomokuThought { at: thought.at, considered: thought.considered, depth: thought.depth, positions: thought.positions, pruned: thought.pruned })
}

#[derive(Serialize)]
struct XiangqiOutcome {
    /// `None` when nobody wins.
    winner: Option<usize>,
    why: &'static str,
}

#[derive(Serialize)]
pub struct XiangqiView {
    /// The name of the piece on each cell, and its side: 0 for red.
    pieces: Vec<Option<(&'static str, usize)>>,
    /// Every move that is allowed now.
    legal: Vec<(usize, usize)>,
    check: bool,
    /// The last move as it is written in books.
    name: Option<String>,
    outcome: Option<XiangqiOutcome>,
}

#[derive(Serialize)]
pub struct XiangqiThought {
    at: (usize, usize),
    depth: usize,
    positions: u64,
    pruned: u64,
}

fn xiangqi_of(moves: &[(usize, usize)]) -> Result<Xiangqi, String> {
    let moves: Vec<Move> = moves.iter().map(|(from, to)| Move { from: *from, to: *to }).collect();
    Xiangqi::from_moves(&moves).ok_or("不能这样走".to_string())
}

pub fn xiangqi(moves: &[(usize, usize)]) -> Result<XiangqiView, String> {
    let game = xiangqi_of(moves)?;
    Ok(XiangqiView {
        pieces: (0..xiangqi::CELLS).map(|at| game.piece(at).map(|p| (p.name(), p.side()))).collect(),
        legal: game.legal().iter().map(|it| (it.from, it.to)).collect(),
        check: game.is_check(),
        name: game.last_name().map(str::to_string),
        outcome: game.outcome().map(|o| XiangqiOutcome { winner: o.winner, why: o.why }),
    })
}

/// Takes a while: call it in a worker, which can be ended.
pub fn xiangqi_think(moves: &[(usize, usize)], level: usize, seed: u32) -> Result<XiangqiThought, String> {
    let thought = xiangqi::think(&xiangqi_of(moves)?, level, seed.into(), &AtomicBool::new(false)).ok_or("这一局已经结束")?;
    Ok(XiangqiThought { at: (thought.it.from, thought.it.to), depth: thought.depth, positions: thought.positions, pruned: thought.pruned })
}

#[derive(Serialize)]
pub struct GoView {
    /// 0 for black, 1 for white.
    stones: Vec<Option<usize>>,
    /// How many stones each player has taken.
    taken: [usize; 2],
    over: bool,
}

#[derive(Serialize)]
pub struct GoThought {
    /// `None` passes.
    at: Option<usize>,
    considered: Vec<usize>,
    games: u32,
    won: f32,
}

#[derive(Serialize)]
pub struct GoCount {
    owners: Vec<Option<usize>>,
    dead: Vec<usize>,
    cells: [usize; 2],
    /// How far black is ahead, in points.
    lead: f32,
}

pub fn go(side: usize, moves: &[Option<usize>]) -> Result<GoView, String> {
    let game = Go::from_moves(side, moves)?;
    Ok(GoView { stones: (0..game.cells()).map(|at| game.stone(at)).collect(), taken: game.taken(), over: game.is_over() })
}

/// Takes a while: call it in a worker, which can be ended.
pub fn go_think(side: usize, moves: &[Option<usize>], level: usize, seed: u32) -> Result<GoThought, String> {
    let thought = go::think(&Go::from_moves(side, moves)?, level, seed.into(), &AtomicBool::new(false)).ok_or("这一局已经结束")?;
    Ok(GoThought { at: thought.at, considered: thought.considered, games: thought.games, won: thought.won })
}

/// Takes a while, too.
pub fn go_judge(side: usize, moves: &[Option<usize>]) -> Result<GoCount, String> {
    let count = go::judge(&Go::from_moves(side, moves)?, &AtomicBool::new(false)).ok_or("没有数完")?;
    Ok(GoCount { lead: count.lead(), owners: count.owners, dead: count.dead, cells: count.cells })
}
