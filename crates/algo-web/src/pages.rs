//! What a page needs to know before it runs anything: the catalog, and the controls of each algorithm.

use algo_steps::Role;
use serde::Serialize;

#[derive(Serialize)]
pub struct Category {
    id: &'static str,
    name: &'static str,
    summary: &'static str,
    groups: Vec<Group>,
}

#[derive(Serialize)]
struct Group {
    name: &'static str,
    entries: Vec<Entry>,
}

#[derive(Serialize)]
struct Entry {
    id: &'static str,
    name: &'static str,
    english: &'static str,
    summary: &'static str,
    facts: &'static [(&'static str, &'static str)],
    sections: Vec<(&'static str, &'static str)>,
}

pub fn catalog() -> Vec<Category> {
    let entry = |e: &algo_catalog::Entry| Entry { id: e.id, name: e.name, english: e.english, summary: e.summary, facts: e.facts, sections: e.sections().collect() };
    let group = |g: &algo_catalog::Group| Group { name: g.name, entries: g.entries.iter().map(entry).collect() };
    algo_catalog::CATEGORIES.iter().map(|c| Category { id: c.id, name: c.name, summary: c.summary, groups: c.groups.iter().map(group).collect() }).collect()
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Page {
    Sort { data: Vec<&'static str>, max_count: usize, max_bound: usize },
    Method { inputs: Vec<Input> },
    Structure { commands: Vec<Command>, demos: Vec<&'static str>, legend: Legend },
    Graph { directed: bool, weighted: bool, has_start: bool, has_target: bool, sample: &'static str },
    Plane { max_points: usize, size: [f32; 2] },
    Fractal { params: Vec<Param>, presets: Vec<Preset>, palettes: Vec<&'static str>, max_zoom: f64 },
    Maze { shapes: Vec<&'static str>, makings: Vec<(&'static str, &'static str)>, solvings: Vec<&'static str>, min_size: usize, max_size: usize },
    Mines { min_side: usize, max_side: usize },
    Life { patterns: Vec<&'static str> },
    Calendar,
    Lights { min_side: usize, max_side: usize },
    /// `level` is the one to begin with.
    Sudoku { levels: Vec<&'static str>, level: usize },
    Guess { max_turns: usize, codes: usize },
    Gomoku { side: usize, levels: Vec<&'static str>, level: usize },
    Xiangqi { rows: usize, columns: usize, levels: Vec<&'static str>, level: usize },
    Go { sides: Vec<usize>, komi: f32, levels: Vec<&'static str>, level: usize },
}

#[derive(Serialize)]
pub struct Input {
    label: &'static str,
    value: &'static str,
    hint: &'static str,
}

#[derive(Serialize)]
pub struct Command {
    id: &'static str,
    label: &'static str,
    hint: &'static str,
}

#[derive(Serialize)]
pub struct Param {
    label: &'static str,
    min: f64,
    max: f64,
    step: f64,
    default: f64,
}

#[derive(Serialize)]
pub struct Preset {
    label: &'static str,
    values: &'static [f64],
}

pub type Legend = Vec<(&'static str, &'static str)>;

pub fn legend(legend: algo_steps::Legend) -> Legend {
    legend.iter().map(|(role, text)| (role_name(*role), *text)).collect()
}

pub fn role_name(role: Role) -> &'static str {
    match role {
        Role::Plain => "plain",
        Role::Range => "range",
        Role::Active => "active",
        Role::Other => "other",
        Role::Pivot => "pivot",
        Role::Low => "low",
        Role::High => "high",
        Role::Best => "best",
        Role::Done => "done",
        Role::Path => "path",
        Role::Fail => "fail",
        Role::Faint => "faint",
        Role::Red => "red",
        Role::Black => "black",
    }
}

pub fn page(id: &str) -> Option<Page> {
    if algo_classic::sort::ids().any(|known| known == id) {
        let data = algo_classic::sort::Data::ALL.iter().map(|d| d.1).collect();
        return Some(Page::Sort { data, max_count: algo_classic::sort::MAX_COUNT, max_bound: algo_classic::sort::MAX_BOUND });
    }
    if let Some(method) = algo_classic::method::find(id) {
        return Some(Page::Method { inputs: method.inputs.iter().map(|i| Input { label: i.label, value: i.value, hint: i.hint }).collect() });
    }
    if let Some(structure) = algo_structure::create(id) {
        return Some(Page::Structure {
            commands: structure.commands().iter().map(|c| Command { id: c.id, label: c.label, hint: c.hint }).collect(),
            demos: structure.demos().iter().map(|d| d.label).collect(),
            legend: legend(structure.legend()),
        });
    }
    if let Some(a) = algo_graph::find(id) {
        return Some(Page::Graph { directed: a.directed, weighted: a.weighted, has_start: a.has_start, has_target: a.has_target, sample: a.sample });
    }
    if algo_graph::plane::find(id).is_some() {
        return Some(Page::Plane { max_points: algo_graph::plane::MAX_POINTS, size: algo_graph::plane::SIZE });
    }
    if let Some(f) = algo_fractal::find(id) {
        return Some(Page::Fractal {
            params: f.params.iter().map(|p| Param { label: p.label, min: p.min, max: p.max, step: p.step, default: p.default }).collect(),
            presets: f.presets.iter().map(|p| Preset { label: p.label, values: p.values }).collect(),
            palettes: f.palettes().iter().map(|p| p.label).collect(),
            max_zoom: f.max_zoom(),
        });
    }
    use algo_game::{go, gomoku, guess, life, lights, maze, mines, sudoku, xiangqi};
    match id {
        "game.maze" => Some(Page::Maze {
            shapes: maze::Shape::ALL.iter().map(|s| s.1).collect(),
            makings: maze::Making::ALL.iter().map(|m| (m.1, m.2)).collect(),
            solvings: maze::Solving::ALL.iter().map(|s| s.1).collect(),
            min_size: maze::MIN_SIZE,
            max_size: maze::MAX_SIZE,
        }),
        "game.mines" => Some(Page::Mines { min_side: mines::MIN_SIDE, max_side: mines::MAX_SIDE }),
        "game.life" => Some(Page::Life { patterns: life::PATTERNS.iter().map(|p| p.label).collect() }),
        "game.calendar" => Some(Page::Calendar),
        "game.lights" => Some(Page::Lights { min_side: lights::MIN_SIDE, max_side: lights::MAX_SIDE }),
        "game.sudoku" => Some(Page::Sudoku { levels: sudoku::LEVELS.iter().map(|l| l.name).collect(), level: sudoku::DEFAULT_LEVEL }),
        "game.guess" => Some(Page::Guess { max_turns: guess::MAX_TURNS, codes: guess::count() }),
        "game.gomoku" => Some(Page::Gomoku { side: gomoku::SIDE, levels: gomoku::LEVELS.iter().map(|l| l.0).collect(), level: gomoku::DEFAULT_LEVEL }),
        "game.xiangqi" => Some(Page::Xiangqi { rows: xiangqi::ROWS, columns: xiangqi::COLUMNS, levels: xiangqi::LEVELS.iter().map(|l| l.name).collect(), level: xiangqi::DEFAULT_LEVEL }),
        "game.go" => Some(Page::Go { sides: go::SIDES.to_vec(), komi: go::KOMI, levels: go::LEVELS.iter().map(|l| l.0).collect(), level: go::DEFAULT_LEVEL }),
        _ => None,
    }
}
