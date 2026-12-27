//! Runs that are played step by step. Only the step that is shown is turned into JSON.

use crate::pages::{Legend, legend, role_name};
use algo_graph::{Graph, GraphFrame};
use algo_steps::Role;
use algo_steps::scene::{self, Frame, Scene, Shape};
use algo_steps::trace::{self, Cell, Look, Playback, Trace};
use serde::{Serialize, Serializer};
use std::sync::Arc;

pub enum Film {
    Trace(Playback),
    Scenes(Vec<Frame>),
    Graph { graph: Graph, weighted: bool, places: Vec<[f32; 2]>, frames: Vec<GraphFrame> },
}

/// Left top and right bottom.
pub type World = ([f32; 2], [f32; 2]);

#[derive(Serialize)]
pub struct Panel {
    title: &'static str,
    look: &'static str,
    columns: usize,
    #[serde(rename = "columnHeads")]
    column_heads: Vec<String>,
    #[serde(rename = "rowHeads")]
    row_heads: Vec<String>,
    block: usize,
}

#[derive(Serialize, Default)]
pub struct Opened {
    pub film: u32,
    pub len: usize,
    pub legend: Legend,
    /// What came out, in a sentence.
    pub result: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub panels: Vec<Panel>,
    /// Comparisons and writes of the whole run.
    pub totals: (u32, u32),
    /// Has room for every step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub world: Option<World>,
    /// Has room for the last step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rest: Option<World>,
}

pub struct Value(Cell);

impl Serialize for Value {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Cell::Empty => s.serialize_none(),
            Cell::Num(n) => s.serialize_i32(n),
            Cell::Char(c) => s.serialize_char(c),
            Cell::Infinity => s.serialize_str("∞"),
        }
    }
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum Step {
    Trace {
        note: String,
        counts: (u32, u32),
        cells: Vec<Vec<Value>>,
        /// Panel, role, from and to. Later ones lie over earlier ones.
        marks: Vec<(u8, &'static str, u32, u32)>,
    },
    Scene {
        note: String,
        nodes: Vec<Node>,
        edges: Vec<Edge>,
    },
}

#[derive(Serialize)]
pub struct Node {
    id: u32,
    at: [f32; 2],
    shape: &'static str,
    width: f32,
    text: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    tag: String,
    role: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    ring: Option<&'static str>,
}

#[derive(Serialize)]
pub struct Edge {
    from: u32,
    to: u32,
    #[serde(skip_serializing_if = "String::is_empty")]
    text: String,
    role: &'static str,
    arrow: bool,
    dashed: bool,
    offset: f32,
}

fn node(n: scene::Node) -> Node {
    let shape = match n.shape {
        Shape::Circle => "circle",
        Shape::Box => "box",
        Shape::Cell => "cell",
    };
    Node { id: n.id, at: n.at, shape, width: n.width, text: n.text, tag: n.tag, role: role_name(n.role), ring: (n.ring != Role::Plain).then(|| role_name(n.ring)) }
}

fn edge(e: scene::Edge) -> Edge {
    Edge { from: e.from, to: e.to, text: e.text, role: role_name(e.role), arrow: e.arrow, dashed: e.dashed, offset: e.offset }
}

fn panel(p: &trace::Panel) -> Panel {
    let look = match p.look {
        Look::Bars => "bars",
        Look::Grid => "grid",
    };
    Panel { title: p.title, look, columns: p.columns, column_heads: p.column_heads.clone(), row_heads: p.row_heads.clone(), block: p.block }
}

fn around<'a>(scenes: impl Iterator<Item = &'a Scene>) -> Option<World> {
    scenes.filter_map(Scene::bounds).reduce(|a, b| ([0, 1].map(|i| a.0[i].min(b.0[i])), [0, 1].map(|i| a.1[i].max(b.1[i]))))
}

impl Film {
    pub fn from_trace(trace: Trace) -> (Film, Opened) {
        let opened = Opened {
            len: trace.len(),
            legend: legend(trace.legend),
            result: trace.result.clone(),
            panels: trace.panels.iter().map(panel).collect(),
            totals: trace.counts(trace.len() - 1),
            ..Opened::default()
        };
        (Film::Trace(Playback::new(Arc::new(trace))), opened)
    }

    pub fn from_frames(frames: Vec<Frame>, explained: algo_steps::Legend, result: String) -> (Film, Opened) {
        let opened = Opened {
            len: frames.len(),
            legend: legend(explained),
            result,
            world: around(frames.iter().map(|f| &f.scene)),
            rest: around(frames.last().map(|f| &f.scene).into_iter()),
            ..Opened::default()
        };
        (Film::Scenes(frames), opened)
    }

    /// The last step for anything beyond it.
    pub fn step(&mut self, at: usize) -> Step {
        let scene = |scene: Scene, note: String| Step::Scene { note, nodes: scene.nodes.into_iter().map(node).collect(), edges: scene.edges.into_iter().map(edge).collect() };
        match self {
            Film::Trace(playback) => {
                playback.seek(at);
                let (trace, at) = (playback.trace(), playback.at());
                Step::Trace {
                    note: trace.note(at),
                    counts: trace.counts(at),
                    cells: (0..trace.panels.len()).map(|i| playback.cells(i).iter().map(|c| Value(*c)).collect()).collect(),
                    marks: trace.marks(at).iter().map(|m| (m.panel, role_name(m.role), m.from, m.to)).collect(),
                }
            }
            Film::Scenes(frames) => {
                let frame = frames.get(at).or(frames.last()).cloned().unwrap_or_default();
                scene(frame.scene, frame.note)
            }
            Film::Graph { graph, weighted, places, frames } => {
                let frame = frames.get(at).or(frames.last());
                scene(algo_graph::scene(graph, frame, places, *weighted), frame.map(|f| f.note.clone()).unwrap_or_default())
            }
        }
    }
}
