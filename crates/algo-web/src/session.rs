//! Takes the calls and keeps what lives longer than one of them.

use crate::films::{Film, Opened, World};
use crate::games::{self, Calendar, CalendarAct, Day, GuessAct, LifeAct, LightsAct, Lying, MinesAct, SudokuAct};
use crate::pages;
use algo_classic::{method, sort};
use algo_fractal::{Canvas, View};
use algo_game::guess::Guessing;
use algo_game::life::Life;
use algo_game::lights::Lights;
use algo_game::maze::{self, Maze};
use algo_game::mines::Mines;
use algo_game::sudoku::Sudoku;
use algo_graph::{Graph, plane};
use algo_structure::Structure;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;

/// Vertices can be dragged this far beyond the places they start from, in units.
const ROOM: f32 = 0.6;
/// A picture for the largest screens; more would only fill the memory.
const MAX_SIDE: u32 = 8192;

#[derive(Deserialize)]
#[serde(tag = "call", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Call {
    Catalog,
    Page { id: String },
    Close { handle: u32 },
    Step { film: u32, at: usize },
    /// `data` is an index into the kinds of data.
    Sort { id: String, data: usize, count: usize, bound: usize, seed: u32 },
    Method { id: String, values: Vec<String> },
    Structure { id: String },
    StructureRun { structure: u32, command: String, argument: String },
    StructureDemo { structure: u32, demo: usize },
    StructureClear { structure: u32 },
    /// `places` are kept if they fit the graph.
    Graph { id: String, text: String, start: usize, target: usize, places: Vec<[f32; 2]> },
    GraphMove { film: u32, vertex: usize, to: [f32; 2] },
    GraphRandom { id: String, seed: u32 },
    Plane { id: String, points: Vec<[f32; 2]> },
    PlaneRandom { count: usize, seed: u32 },
    Fractal(Shot),
    Maze { shape: usize, size: usize, making: usize, seed: u32 },
    MazeSolve { maze: u32, solving: usize, fog: bool },
    Life { rows: usize, columns: usize },
    LifeDo { life: u32, act: LifeAct },
    Mines { rows: usize, columns: usize, mines: usize, seed: u32 },
    MinesDo { mines: u32, act: MinesAct },
    Calendar { with_week: bool, date: Day },
    CalendarDo { calendar: u32, act: CalendarAct },
    CalendarSolve { with_week: bool, date: Day, pieces: Vec<Lying>, limit: usize },
    Lights { side: usize, seed: u32 },
    LightsDo { lights: u32, act: LightsAct },
    Sudoku { level: usize, seed: u32 },
    SudokuDo { sudoku: u32, act: SudokuAct },
    Guess { computer: bool, seed: u32 },
    GuessDo { guess: u32, act: GuessAct },
    /// The page keeps the moves.
    Gomoku { moves: Vec<usize> },
    GomokuThink { moves: Vec<usize>, level: usize, seed: u32 },
    /// Moves are from one cell to another.
    Xiangqi { moves: Vec<(usize, usize)> },
    XiangqiThink { moves: Vec<(usize, usize)>, level: usize, seed: u32 },
    /// A move without a cell is a pass.
    Go { side: usize, moves: Vec<Option<usize>> },
    GoThink { side: usize, moves: Vec<Option<usize>>, level: usize, seed: u32 },
    GoJudge { side: usize, moves: Vec<Option<usize>> },
}

#[derive(Deserialize)]
struct Shot {
    id: String,
    params: Vec<f64>,
    offset: [f64; 2],
    zoom: f64,
    width: u32,
    height: u32,
    background: [u8; 3],
    palette: usize,
    samples: u32,
}

enum Thing {
    Film(Film),
    Structure(Box<dyn Structure>),
    Maze(Maze),
    Life(Life),
    Mines(Mines),
    Calendar(Calendar),
    Lights(Lights),
    Sudoku(Box<Sudoku>),
    Guess(Guessing),
}

#[derive(Default)]
pub struct Session {
    last: u32,
    things: HashMap<u32, Thing>,
    pixels: Vec<u8>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum Answer {
    Ok(Box<RawValue>),
    Error(String),
}

type Outcome = Result<Box<RawValue>, String>;

fn json(value: impl Serialize) -> Outcome {
    serde_json::value::to_raw_value(&value).map_err(|e| e.to_string())
}

const UNKNOWN: &str = "没有这个算法";
const CLOSED: &str = "这个演示已经关闭";

#[derive(Serialize)]
struct StructureRun {
    #[serde(flatten)]
    opened: Opened,
    /// Size and similar, in a few words.
    summary: String,
}

#[derive(Serialize)]
struct GraphRun {
    #[serde(flatten)]
    opened: Opened,
    vertices: usize,
    places: Vec<[f32; 2]>,
    /// The places can be moved within it.
    field: World,
    start: usize,
    target: usize,
    /// Why the algorithm cannot run on this graph.
    problem: Option<String>,
}

#[derive(Serialize)]
struct PlaneRun {
    #[serde(flatten)]
    opened: Opened,
    /// Why the algorithm could not run.
    problem: Option<String>,
}

#[derive(Serialize)]
struct MazeRun {
    #[serde(flatten)]
    opened: Opened,
    maze: u32,
}

macro_rules! thing {
    ($session:expr, $kind:ident, $handle:expr) => {
        match $session.things.get_mut(&$handle) {
            Some(Thing::$kind(thing)) => Ok(thing),
            _ => Err(CLOSED.to_string()),
        }
    };
}

impl Session {
    pub fn answer(&mut self, call: &[u8]) -> Vec<u8> {
        let outcome = serde_json::from_slice(call).map_err(|e| e.to_string()).and_then(|call| self.run(call));
        serde_json::to_vec(&outcome.map_or_else(Answer::Error, Answer::Ok)).unwrap_or_default()
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    fn keep(&mut self, thing: Thing) -> u32 {
        self.last += 1;
        self.things.insert(self.last, thing);
        self.last
    }

    fn open(&mut self, (film, opened): (Film, Opened)) -> Opened {
        Opened { film: self.keep(Thing::Film(film)), ..opened }
    }

    fn run(&mut self, call: Call) -> Outcome {
        match call {
            Call::Catalog => json(pages::catalog()),
            Call::Page { id } => json(pages::page(&id).ok_or(UNKNOWN)?),
            Call::Close { handle } => json(self.things.remove(&handle).is_some()),
            Call::Step { film, at } => json(thing!(self, Film, film)?.step(at)),
            Call::Sort { id, data, count, bound, seed } => {
                let data = sort::Data::ALL.get(data).ok_or("没有这种数据")?.0;
                let values = data.generate(count.min(sort::MAX_COUNT), bound.min(sort::MAX_BOUND), seed.into());
                let trace = sort::run(&id, &values, seed.into()).ok_or(UNKNOWN)?;
                json(self.open(Film::from_trace(trace)))
            }
            Call::Method { id, values } => {
                let values: Vec<&str> = values.iter().map(String::as_str).collect();
                let trace = method::find(&id).ok_or(UNKNOWN)?.run(&values)?;
                json(self.open(Film::from_trace(trace)))
            }
            Call::Structure { id } => {
                let structure = algo_structure::create(&id).ok_or(UNKNOWN)?;
                json(self.keep(Thing::Structure(structure)))
            }
            Call::StructureRun { structure, command, argument } => {
                let structure = thing!(self, Structure, structure)?;
                let frames = structure.run(&command, argument.trim())?;
                let (legend, summary) = (structure.legend(), structure.summary());
                json(StructureRun { opened: self.open(Film::from_frames(frames, legend, String::new())), summary })
            }
            Call::StructureDemo { structure, demo } => {
                let structure = thing!(self, Structure, structure)?;
                let demo = structure.demos().get(demo).ok_or("没有这个示例")?;
                let frames = algo_structure::play(&mut **structure, demo)?;
                let (legend, summary) = (structure.legend(), structure.summary());
                json(StructureRun { opened: self.open(Film::from_frames(frames, legend, String::new())), summary })
            }
            Call::StructureClear { structure } => {
                let structure = thing!(self, Structure, structure)?;
                structure.clear();
                let frames = vec![algo_steps::scene::Frame { scene: structure.scene(), note: "已清空".to_string() }];
                let (legend, summary) = (structure.legend(), structure.summary());
                json(StructureRun { opened: self.open(Film::from_frames(frames, legend, String::new())), summary })
            }
            Call::Graph { id, text, start, target, places } => self.graph(&id, &text, start, target, places),
            Call::GraphMove { film, vertex, to } => {
                if let Film::Graph { places, .. } = thing!(self, Film, film)?
                    && let Some(place) = places.get_mut(vertex)
                {
                    *place = to;
                }
                json(())
            }
            Call::GraphRandom { id, seed } => {
                let algorithm = algo_graph::find(&id).ok_or(UNKNOWN)?;
                json(Graph::random(9, 14, algorithm.directed, seed.into()).text(algorithm.weighted))
            }
            Call::Plane { id, points } => {
                let algorithm = plane::find(&id).ok_or(UNKNOWN)?;
                let (frames, result, problem) = match algorithm.run(&points) {
                    Ok((frames, result)) => (frames, result, None),
                    Err(why) => (vec![algo_steps::scene::Frame { scene: plane::scene(&points), note: String::new() }], String::new(), Some(why)),
                };
                let opened = self.open(Film::from_frames(frames, algorithm.legend, result));
                json(PlaneRun { opened, problem })
            }
            Call::PlaneRandom { count, seed } => json(plane::random(count, seed.into())),
            Call::Fractal(shot) => self.fractal(&shot),
            Call::Maze { shape, size, making, seed } => {
                let shape = maze::Shape::ALL.get(shape).ok_or("没有这个形状")?.0;
                let making = maze::Making::ALL.get(making).ok_or("没有这种生成方法")?.0;
                let (maze, trace) = maze::make(size, shape, making, seed.into());
                let opened = self.open(Film::from_trace(trace));
                let maze = self.keep(Thing::Maze(maze));
                json(MazeRun { opened, maze })
            }
            Call::MazeSolve { maze, solving, fog } => {
                let solving = maze::Solving::ALL.get(solving).ok_or("没有这种寻路方法")?.0;
                let trace = maze::solve(thing!(self, Maze, maze)?, solving, fog);
                json(self.open(Film::from_trace(trace)))
            }
            Call::Life { rows, columns } => json(self.keep(Thing::Life(Life::new(rows.min(500), columns.min(500))))),
            Call::LifeDo { life, act } => json(games::life(thing!(self, Life, life)?, act)?),
            Call::Mines { rows, columns, mines, seed } => json(self.keep(Thing::Mines(Mines::new(rows, columns, mines, seed.into())))),
            Call::MinesDo { mines, act } => json(games::mines(thing!(self, Mines, mines)?, act)?),
            Call::Calendar { with_week, date } => {
                let calendar = Calendar::new(with_week, date)?;
                json(self.keep(Thing::Calendar(calendar)))
            }
            Call::CalendarDo { calendar, act } => json(thing!(self, Calendar, calendar)?.act(act)?),
            Call::CalendarSolve { with_week, date, pieces, limit } => json(games::solve(with_week, date, &pieces, limit)?),
            Call::Lights { side, seed } => json(self.keep(Thing::Lights(Lights::new(side, seed.into())))),
            Call::LightsDo { lights, act } => json(games::lights(thing!(self, Lights, lights)?, act)),
            Call::Sudoku { level, seed } => json(self.keep(Thing::Sudoku(Box::new(Sudoku::new(level, seed.into()))))),
            Call::SudokuDo { sudoku, act } => json(games::sudoku(thing!(self, Sudoku, sudoku)?, act)),
            Call::Guess { computer, seed } => json(self.keep(Thing::Guess(Guessing::new(computer, seed.into())))),
            Call::GuessDo { guess, act } => json(games::guess(thing!(self, Guess, guess)?, act)?),
            Call::Gomoku { moves } => json(games::gomoku(&moves)?),
            Call::GomokuThink { moves, level, seed } => json(games::gomoku_think(&moves, level, seed)?),
            Call::Xiangqi { moves } => json(games::xiangqi(&moves)?),
            Call::XiangqiThink { moves, level, seed } => json(games::xiangqi_think(&moves, level, seed)?),
            Call::Go { side, moves } => json(games::go(side, &moves)?),
            Call::GoThink { side, moves, level, seed } => json(games::go_think(side, &moves, level, seed)?),
            Call::GoJudge { side, moves } => json(games::go_judge(side, &moves)?),
        }
    }

    fn graph(&mut self, id: &str, text: &str, start: usize, target: usize, places: Vec<[f32; 2]>) -> Outcome {
        let algorithm = algo_graph::find(id).ok_or(UNKNOWN)?;
        let graph = Graph::parse(text, algorithm.directed)?;
        let vertices = graph.vertices();
        let (start, target) = (start.min(vertices - 1), target.min(vertices - 1));
        let (frames, result, problem) = match algorithm.run(&graph, start, target) {
            Ok(run) => (run.frames, run.result, None),
            Err(why) => (Vec::new(), String::new(), Some(why)),
        };
        let arranged = graph.arrange();
        let field = [f32::min, f32::max].map(|pick| [0, 1].map(|i| arranged.iter().map(|p| p[i]).reduce(pick).unwrap_or(0.)));
        let field = (field[0].map(|v| v - ROOM), field[1].map(|v| v + ROOM));
        let places = if places.len() == vertices { places } else { arranged };
        let opened = Opened { len: frames.len().max(1), legend: pages::legend(algorithm.legend), result, ..Opened::default() };
        let film = Film::Graph { graph, weighted: algorithm.weighted, places: places.clone(), frames };
        let opened = self.open((film, opened));
        json(GraphRun { opened, vertices, places, field, start, target, problem })
    }

    fn fractal(&mut self, shot: &Shot) -> Outcome {
        let fractal = algo_fractal::find(&shot.id).ok_or(UNKNOWN)?;
        let canvas = Canvas { width: shot.width.min(MAX_SIDE), height: shot.height.min(MAX_SIDE), background: shot.background, palette: shot.palette, samples: shot.samples };
        // Freed first, so that two pictures never are in the memory at once.
        self.pixels = Vec::new();
        let picture = fractal.render(&shot.params, View { offset: shot.offset, zoom: shot.zoom }, &canvas, &AtomicBool::new(false)).ok_or("没有地方画")?;
        self.pixels = picture.pixels;
        self.pixels.chunks_exact_mut(4).for_each(|pixel| pixel.swap(0, 2));
        json((picture.width, picture.height, picture.fit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    impl Session {
        fn ask(&mut self, call: Value) -> Result<Value, String> {
            let answer: Value = serde_json::from_slice(&self.answer(call.to_string().as_bytes())).unwrap();
            match answer.get("error") {
                Some(why) => Err(why.as_str().unwrap().to_string()),
                None => Ok(answer["ok"].clone()),
            }
        }

        /// Plays a film from its last to its first step and closes it.
        fn watch(&mut self, opened: &Value) {
            let (film, len) = (&opened["film"], opened["len"].as_u64().unwrap());
            assert!(len > 0, "{opened}");
            let roles: Vec<&str> = opened["legend"].as_array().unwrap().iter().map(|l| l[0].as_str().unwrap()).collect();
            for at in [len + 5, len - 1, len / 2, 0] {
                let step = self.ask(json!({"call": "step", "film": film, "at": at})).unwrap();
                assert!(step["note"].is_string());
                if let Some(panels) = opened["panels"].as_array() {
                    assert_eq!(step["cells"].as_array().unwrap().len(), panels.len());
                    assert!(step["marks"].as_array().unwrap().iter().all(|m| roles.contains(&m[1].as_str().unwrap())), "{step}");
                } else {
                    assert!(step["nodes"].is_array() && step["edges"].is_array());
                }
            }
            assert_eq!(self.ask(json!({"call": "close", "handle": film})), Ok(json!(true)));
        }
    }

    #[test]
    fn every_entry_of_the_catalog_opens() {
        let mut s = Session::default();
        let catalog = s.ask(json!({"call": "catalog"})).unwrap();
        let ids: Vec<String> = catalog.as_array().unwrap().iter().flat_map(|c| c["groups"].as_array().unwrap()).flat_map(|g| g["entries"].as_array().unwrap()).map(|e| e["id"].as_str().unwrap().to_string()).collect();
        assert_eq!(ids.len(), algo_catalog::count());
        for id in ids {
            let page = s.ask(json!({"call": "page", "id": id})).unwrap_or_else(|e| panic!("{id}: {e}"));
            let film = match page["kind"].as_str().unwrap() {
                "sort" => s.ask(json!({"call": "sort", "id": id, "data": 0, "count": 30, "bound": 50, "seed": 1})),
                "method" => {
                    let values: Vec<&Value> = page["inputs"].as_array().unwrap().iter().map(|i| &i["value"]).collect();
                    s.ask(json!({"call": "method", "id": id, "values": values}))
                }
                "structure" => {
                    let structure = s.ask(json!({"call": "structure", "id": id})).unwrap();
                    let cleared = s.ask(json!({"call": "structureClear", "structure": structure})).unwrap();
                    s.watch(&cleared);
                    let film = s.ask(json!({"call": "structureDemo", "structure": structure, "demo": 0}));
                    assert_eq!(s.ask(json!({"call": "close", "handle": structure})), Ok(json!(true)));
                    film
                }
                "graph" => s.ask(json!({"call": "graph", "id": id, "text": page["sample"], "start": 0, "target": 99, "places": []})),
                "plane" => {
                    let points = s.ask(json!({"call": "planeRandom", "count": 20, "seed": 3})).unwrap();
                    s.ask(json!({"call": "plane", "id": id, "points": points}))
                }
                "fractal" => {
                    let shot = json!({"call": "fractal", "id": id, "params": [], "offset": [0, 0], "zoom": 1, "width": 40, "height": 30, "background": [255, 0, 0], "palette": 0, "samples": 1});
                    let picture = s.ask(shot).unwrap();
                    assert_eq!((&picture[0], &picture[1], s.pixels().len()), (&json!(40), &json!(30), 40 * 30 * 4));
                    continue;
                }
                "maze" => s.ask(json!({"call": "maze", "shape": 0, "size": 21, "making": 0, "seed": 1})).map(|run| {
                    let way = s.ask(json!({"call": "mazeSolve", "maze": run["maze"], "solving": 2, "fog": true})).unwrap();
                    s.watch(&way);
                    assert_eq!(s.ask(json!({"call": "close", "handle": run["maze"]})), Ok(json!(true)));
                    run
                }),
                _ => continue,
            };
            s.watch(&film.unwrap_or_else(|e| panic!("{id}: {e}")));
        }
        assert!(s.things.is_empty());
    }

    #[test]
    fn red_and_blue_are_in_the_order_of_the_browser() {
        let mut s = Session::default();
        s.ask(json!({"call": "fractal", "id": "fractal.tree", "params": [], "offset": [1e6, 0], "zoom": 1, "width": 2, "height": 1, "background": [250, 120, 10], "palette": 0, "samples": 1})).unwrap();
        assert_eq!(s.pixels()[..4], [250, 120, 10, 255]);
    }

    #[test]
    fn nonsense_is_answered_with_a_reason() {
        let mut s = Session::default();
        assert!(!s.answer(b"{").is_empty());
        for call in [
            json!({"call": "nothing"}),
            json!({"call": "page", "id": "sort.none"}),
            json!({"call": "step", "film": 7, "at": 0}),
            json!({"call": "sort", "id": "sort.bubble", "data": 99, "count": 5, "bound": 5, "seed": 1}),
            json!({"call": "graph", "id": "graph.bfs", "text": "x", "start": 0, "target": 0, "places": []}),
            json!({"call": "calendar", "withWeek": true, "date": {"month": 13, "day": 1, "weekday": 0}}),
        ] {
            assert!(s.ask(call.clone()).is_err_and(|why| !why.is_empty()), "{call}");
        }
        assert!(s.things.is_empty());
    }

    #[test]
    fn moved_vertices_stay_where_they_are_as_long_as_the_graph_has_as_many() {
        let mut s = Session::default();
        let graph = |text: &str, places: &Value| json!({"call": "graph", "id": "graph.bfs", "text": text, "start": 9, "target": 0, "places": places});
        let first = s.ask(graph("3 1\n0 1", &json!([]))).unwrap();
        assert_eq!((&first["vertices"], &first["start"]), (&json!(3), &json!(2)));
        s.ask(json!({"call": "graphMove", "film": first["film"], "vertex": 1, "to": [0.5, 0.25]})).unwrap();
        let step = s.ask(json!({"call": "step", "film": first["film"], "at": 0})).unwrap();
        assert_eq!(step["nodes"][1]["at"], json!([0.5, 0.25]));
        let places = json!([[0.0, 0.0], [0.5, 0.25], [1.0, 1.0]]);
        assert_eq!(s.ask(graph("3 2\n0 1\n1 2", &places)).unwrap()["places"], places);
        assert_eq!(s.ask(graph("4 1\n0 1", &places)).unwrap()["places"].as_array().unwrap().len(), 4);
    }

    #[test]
    fn a_graph_that_does_not_fit_the_algorithm_is_shown_with_the_reason() {
        let mut s = Session::default();
        let run = s.ask(json!({"call": "graph", "id": "graph.dijkstra", "text": "2 1\n0 1 -3", "start": 0, "target": 1, "places": []})).unwrap();
        assert!(run["problem"].is_string(), "{run}");
        s.watch(&run);
    }

    #[test]
    fn games_are_played() {
        let mut s = Session::default();
        let life = s.ask(json!({"call": "life", "rows": 10, "columns": 12})).unwrap();
        let placed = s.ask(json!({"call": "lifeDo", "life": life, "act": {"do": "place", "pattern": 0}})).unwrap();
        let later = s.ask(json!({"call": "lifeDo", "life": life, "act": {"do": "step"}})).unwrap();
        assert_eq!((&placed["count"], &later["count"], &later["generation"]), (&json!(5), &json!(5), &json!(1)));
        assert_eq!(later["cells"].as_str().unwrap().len(), 120);

        let mines = s.ask(json!({"call": "mines", "rows": 9, "columns": 9, "mines": 10, "seed": 5})).unwrap();
        let view = s.ask(json!({"call": "minesDo", "mines": mines, "act": {"do": "open", "at": 40}})).unwrap();
        assert_eq!((&view["state"], view["fields"].as_str().unwrap().as_bytes()[40]), (&json!("playing"), b'0'));
        assert!(!view["fields"].as_str().unwrap().contains('*'), "mines are not told before the end");
        assert!(s.ask(json!({"call": "minesDo", "mines": mines, "act": {"do": "open", "at": 81}})).is_err());
    }

    #[test]
    fn puzzles_are_played_with_help() {
        let mut s = Session::default();
        let lights = s.ask(json!({"call": "lights", "side": 5, "seed": 3})).unwrap();
        let mut view = s.ask(json!({"call": "lightsDo", "lights": lights, "act": {"do": "look"}})).unwrap();
        while let Some(at) = view["solution"].get(0).cloned() {
            view = s.ask(json!({"call": "lightsDo", "lights": lights, "act": {"do": "press", "at": at}})).unwrap();
        }
        assert_eq!((&view["done"], &view["lamps"]), (&json!(true), &json!("0".repeat(25))));

        let sudoku = s.ask(json!({"call": "sudoku", "level": 0, "seed": 3})).unwrap();
        let mut act = |act: Value| s.ask(json!({"call": "sudokuDo", "sudoku": sudoku, "act": act})).unwrap();
        let before = act(json!({"do": "look"}));
        let hinted = act(json!({"do": "hint"}));
        let at = hinted["hint"]["at"].as_u64().unwrap() as usize;
        assert!(before["digits"][at] == 0 && hinted["digits"][at] != 0 && hinted["canUndo"] == true);
        act(json!({"do": "set", "at": 500, "digit": 3}));
        assert_eq!((&before["side"], &before["block"], before["digits"].as_array().unwrap().len()), (&json!(4), &json!(2), 16));
        assert_eq!(act(json!({"do": "undo"}))["digits"], before["digits"]);
        assert_eq!(act(json!({"do": "solve"}))["solved"], true);
    }

    #[test]
    fn codes_are_guessed_by_both_sides() {
        let mut s = Session::default();
        let mine = s.ask(json!({"call": "guess", "computer": false, "seed": 3})).unwrap();
        let mut act = |act: Value| s.ask(json!({"call": "guessDo", "guess": mine, "act": act}));
        assert!(act(json!({"do": "guess", "code": "1123"})).is_err());
        let mut view = act(json!({"do": "look"})).unwrap();
        while view["state"] == "playing" {
            assert!(view["secret"].is_null() && view["next"].is_null());
            let advice = act(json!({"do": "advise"})).unwrap()["advice"].clone();
            view = act(json!({"do": "guess", "code": advice})).unwrap();
        }
        assert_eq!((&view["state"], &view["secret"]), (&json!("won"), &view["turns"].as_array().unwrap().last().unwrap()["guess"]));

        let other = s.ask(json!({"call": "guess", "computer": true, "seed": 3})).unwrap();
        let view = s.ask(json!({"call": "guessDo", "guess": other, "act": {"do": "answer", "right": 4, "moved": 0}})).unwrap();
        assert_eq!((&view["state"], &view["next"], &view["answers"]), (&json!("won"), &json!(null), &json!([])));
    }

    #[test]
    fn the_computer_answers_in_five_in_a_row() {
        let mut s = Session::default();
        let moves = json!([112, 0, 113, 1, 114, 2, 115]);
        let thought = s.ask(json!({"call": "gomokuThink", "moves": moves, "level": 1, "seed": 0})).unwrap();
        assert!(thought["at"] == 111 || thought["at"] == 116, "{thought}");
        assert_eq!(s.ask(json!({"call": "gomoku", "moves": [112, 0, 113, 1, 114, 2, 115, 3, 116]})).unwrap(), json!({"line": [112, 113, 114, 115, 116], "over": true}));
        assert!(s.ask(json!({"call": "gomoku", "moves": [5, 5]})).is_err());
    }

    #[test]
    fn the_computer_answers_in_chinese_chess() {
        let mut s = Session::default();
        let start = s.ask(json!({"call": "xiangqi", "moves": []})).unwrap();
        assert_eq!((start["pieces"].as_array().unwrap().len(), start["legal"].as_array().unwrap().len(), &start["outcome"]), (90, 44, &json!(null)));
        assert_eq!((&start["pieces"][4], &start["pieces"][85]), (&json!(["将", 1]), &json!(["帅", 0])));
        let thought = s.ask(json!({"call": "xiangqiThink", "moves": [[70, 67]], "level": 1, "seed": 0})).unwrap();
        let after = s.ask(json!({"call": "xiangqi", "moves": [[70, 67], thought["at"]]})).unwrap();
        assert!(after["name"].is_string() && thought["depth"] == 2);
        assert!(s.ask(json!({"call": "xiangqi", "moves": [[0, 80]]})).is_err());
    }

    #[test]
    fn the_computer_answers_in_go_and_counts() {
        let mut s = Session::default();
        let thought = s.ask(json!({"call": "goThink", "side": 9, "moves": [40, 41], "level": 1, "seed": 0})).unwrap();
        assert!(thought["games"] == 150 && thought["considered"][0] == thought["at"], "{thought}");
        let view = s.ask(json!({"call": "go", "side": 9, "moves": [40, null, null]})).unwrap();
        assert_eq!((&view["stones"][40], &view["over"], &view["taken"]), (&json!(0), &json!(true), &json!([0, 0])));
        let count = s.ask(json!({"call": "goJudge", "side": 9, "moves": [40, null, null]})).unwrap();
        assert_eq!((&count["cells"], &count["lead"]), (&json!([81, 0]), &json!(73.5)));
        assert_eq!(s.ask(json!({"call": "go", "side": 9, "moves": [40, 40]})), Err("这里已经有棋子了".to_string()));
    }

    #[test]
    fn the_calendar_is_solved_shown_and_taken_apart() {
        let mut s = Session::default();
        let date = json!({"month": 12, "day": 27, "weekday": 0});
        let calendar = s.ask(json!({"call": "calendar", "withWeek": false, "date": date})).unwrap();
        let act = |s: &mut Session, act: Value| s.ask(json!({"call": "calendarDo", "calendar": calendar, "act": act})).unwrap();
        let empty = act(&mut s, json!({"do": "look"}));
        assert_eq!((empty["marks"].as_array().unwrap().len(), &empty["solved"]), (2, &json!(false)));
        let found = s.ask(json!({"call": "calendarSolve", "withWeek": false, "date": date, "pieces": [], "limit": 2})).unwrap();
        assert_eq!(found.as_array().unwrap().len(), 2);
        let solved = act(&mut s, json!({"do": "show", "pieces": found[0]}));
        assert_eq!((&solved["solved"], solved["free"].as_array().unwrap().len()), (&json!(true), 0));
        let cell = found[0][0]["cells"][1].as_u64().unwrap();
        let lifted = act(&mut s, json!({"do": "lift", "row": cell / 8, "column": cell % 8}));
        let (piece, grip) = (&lifted["lifted"][0], &lifted["lifted"][1]);
        assert_eq!(piece, &found[0][0]["piece"]);
        let (row, column) = ((cell / 8) as i64 - grip[0].as_i64().unwrap(), (cell % 8) as i64 - grip[1].as_i64().unwrap());
        assert_eq!(act(&mut s, json!({"do": "place", "piece": piece, "row": row, "column": column}))["solved"], json!(true));
        assert_eq!(act(&mut s, json!({"do": "clear"}))["pieces"], json!([]));
    }
}
