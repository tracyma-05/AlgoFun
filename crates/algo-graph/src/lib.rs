//! Graph algorithms, and geometry of points in the plane.

mod flow;
mod graph;
mod paths;
pub mod plane;
mod spanning;
mod traverse;

pub use graph::{Graph, MAX_EDGES, MAX_VERTICES};

use algo_steps::scene::{Edge, Node, Scene};
use algo_steps::{Legend, Role};

/// Highlights and labels at one step. Where the vertices are is up to the app: they can be moved.
#[derive(Debug, Clone, PartialEq)]
pub struct GraphFrame {
    pub note: String,
    pub vertices: Vec<(Role, String)>,
    /// Replaces the weight when it is not empty.
    pub edges: Vec<(Role, String)>,
}

pub struct Run {
    pub frames: Vec<GraphFrame>,
    pub result: String,
}

pub struct Algorithm {
    pub id: &'static str,
    pub directed: bool,
    pub weighted: bool,
    pub has_start: bool,
    pub has_target: bool,
    /// A graph that shows what is special about it.
    pub sample: &'static str,
    pub legend: Legend,
    run: fn(&Graph, usize, usize) -> Result<Run, String>,
}

impl Algorithm {
    /// `start` and `target` only matter if the algorithm has them.
    pub fn run(&self, graph: &Graph, start: usize, target: usize) -> Result<Run, String> {
        let n = graph.vertices();
        if n == 0 {
            return Err("图是空的".to_string());
        }
        if (self.has_start && start >= n) || (self.has_target && target >= n) {
            return Err("起点或终点不在图里".to_string());
        }
        (self.run)(graph, start, target)
    }
}

const PLAIN: &str = "12 16\n0 1\n0 2\n1 3\n2 3\n3 5\n4 5\n4 6\n4 7\n5 6\n6 8\n8 9\n8 10\n8 11\n9 10\n9 11\n10 11";
const WEIGHTED: &str = "9 14\n0 1 4\n0 7 8\n1 2 8\n1 7 11\n2 3 7\n2 5 4\n2 8 2\n3 4 9\n3 5 14\n4 5 10\n5 6 2\n6 7 1\n6 8 6\n7 8 7";

const VISIT: Legend = &[(Role::Active, "正在访问"), (Role::Other, "正在看的邻居"), (Role::Range, "已发现，还没处理完"), (Role::Done, "已完成"), (Role::Path, "遍历用到的边")];
const DISTANCE: Legend = &[(Role::Active, "正在处理"), (Role::Other, "没有更短"), (Role::Best, "刚变短"), (Role::Range, "已知一条路"), (Role::Done, "距离已确定"), (Role::Path, "最短路"), (Role::Fail, "负权环")];
const TREE: Legend = &[(Role::Active, "正在考虑"), (Role::Range, "候选"), (Role::Done, "已选入"), (Role::Fail, "会成环，舍弃"), (Role::Faint, "舍弃的边")];

pub const ALGORITHMS: &[Algorithm] = &[
    Algorithm { id: "graph.dfs", directed: false, weighted: false, has_start: true, has_target: false, sample: PLAIN, legend: VISIT, run: traverse::depth_first },
    Algorithm { id: "graph.bfs", directed: false, weighted: false, has_start: true, has_target: false, sample: PLAIN, legend: VISIT, run: traverse::breadth_first },
    Algorithm {
        id: "graph.path",
        directed: false,
        weighted: false,
        has_start: true,
        has_target: true,
        sample: PLAIN,
        legend: &[(Role::Active, "当前位置"), (Role::Other, "正在看的邻居"), (Role::Path, "当前路径"), (Role::Fail, "走不通，退回"), (Role::Done, "找到的路径"), (Role::Pivot, "终点")],
        run: traverse::find_path,
    },
    Algorithm {
        id: "graph.bipartite",
        directed: false,
        weighted: false,
        has_start: false,
        has_target: false,
        sample: "8 9\n0 1\n0 3\n1 2\n2 3\n1 4\n4 5\n5 6\n6 7\n4 7",
        legend: &[(Role::Active, "正在检查的边"), (Role::Low, "甲组"), (Role::High, "乙组"), (Role::Fail, "冲突：两端同组")],
        run: traverse::bipartite,
    },
    Algorithm {
        id: "graph.bridges",
        directed: false,
        weighted: false,
        has_start: false,
        has_target: false,
        sample: "10 11\n0 1\n1 2\n2 0\n2 3\n3 4\n4 5\n5 3\n4 6\n6 7\n7 8\n6 9",
        legend: &[(Role::Active, "正在访问"), (Role::Other, "回边"), (Role::Range, "搜索路径上"), (Role::Faint, "已完成"), (Role::Pivot, "割点"), (Role::Fail, "桥")],
        run: traverse::bridges,
    },
    Algorithm {
        id: "graph.scc",
        directed: true,
        weighted: false,
        has_start: false,
        has_target: false,
        sample: "9 12\n0 1\n1 2\n2 0\n2 3\n3 4\n4 5\n5 3\n6 5\n6 7\n7 8\n8 6\n1 4",
        legend: &[(Role::Active, "正在访问"), (Role::Other, "指回栈里的边"), (Role::Range, "在栈里"), (Role::Best, "刚找到的强连通分量"), (Role::Done, "已归入分量")],
        run: traverse::strong_components,
    },
    Algorithm { id: "graph.dijkstra", directed: false, weighted: true, has_start: true, has_target: true, sample: WEIGHTED, legend: DISTANCE, run: paths::dijkstra },
    Algorithm {
        id: "graph.bellman-ford",
        directed: true,
        weighted: true,
        has_start: true,
        has_target: true,
        sample: "6 9\n0 1 6\n0 2 7\n1 2 8\n1 3 5\n1 4 -4\n2 3 -3\n2 4 9\n3 1 -2\n4 5 2",
        legend: DISTANCE,
        run: paths::bellman_ford,
    },
    Algorithm { id: "graph.prim", directed: false, weighted: true, has_start: true, has_target: false, sample: WEIGHTED, legend: TREE, run: spanning::prim },
    Algorithm { id: "graph.kruskal", directed: false, weighted: true, has_start: false, has_target: false, sample: WEIGHTED, legend: TREE, run: spanning::kruskal },
    Algorithm {
        id: "graph.topological",
        directed: true,
        weighted: false,
        has_start: false,
        has_target: false,
        sample: "8 10\n0 1\n0 2\n1 3\n2 3\n2 4\n3 5\n4 5\n5 6\n4 7\n7 6",
        legend: &[(Role::Active, "正在输出"), (Role::Range, "入度为 0，等待输出"), (Role::Done, "已输出"), (Role::Other, "去掉的边"), (Role::Faint, "已去掉的边"), (Role::Fail, "在环上，无法排序")],
        run: traverse::topological,
    },
    Algorithm {
        id: "graph.max-flow",
        directed: true,
        weighted: true,
        has_start: true,
        has_target: true,
        sample: "6 9\n0 1 16\n0 2 13\n1 3 12\n2 1 4\n2 4 14\n3 2 9\n3 5 20\n4 3 7\n4 5 4",
        legend: &[(Role::Active, "正在处理"), (Role::Range, "搜索到的顶点"), (Role::Path, "增广路"), (Role::Best, "刚改变的流量"), (Role::Done, "有流量"), (Role::Fail, "最小割")],
        run: flow::edmonds_karp,
    },
];

pub fn find(id: &str) -> Option<&'static Algorithm> {
    ALGORITHMS.iter().find(|a| a.id == id)
}

/// A picture of the graph with its vertices at `positions`.
pub fn scene(graph: &Graph, frame: Option<&GraphFrame>, positions: &[[f32; 2]], weighted: bool) -> Scene {
    let nodes = positions.iter().enumerate().map(|(i, at)| {
        let (role, tag) = frame.and_then(|f| f.vertices.get(i)).map_or((Role::Plain, ""), |(role, tag)| (*role, tag.as_str()));
        Node::circle(i as u32, *at, i.to_string(), role).tagged(tag)
    });
    let edges = graph.edges().iter().enumerate().map(|(i, e)| {
        let (role, text) = frame.and_then(|f| f.edges.get(i)).map_or((Role::Plain, ""), |(role, text)| (*role, text.as_str()));
        let text = if text.is_empty() && weighted { e.weight.to_string() } else { text.to_string() };
        let edge = Edge::new(e.from as u32, e.to as u32).role(role).text(text);
        if graph.is_directed() { edge.arrow() } else { edge }
    });
    Scene { nodes: nodes.collect(), edges: edges.collect() }
}

/// Collects the frames of a run.
struct Film<'a> {
    graph: &'a Graph,
    frames: Vec<GraphFrame>,
    vertices: Vec<(Role, String)>,
    edges: Vec<(Role, String)>,
}

/// More than any graph within the limits needs; it only guards the memory.
const MAX_FRAMES: usize = 4000;

impl<'a> Film<'a> {
    fn new(graph: &'a Graph) -> Self {
        let plain = |n| vec![(Role::Plain, String::new()); n];
        Self { graph, frames: Vec::new(), vertices: plain(graph.vertices()), edges: plain(graph.edges().len()) }
    }

    /// Highlights for this step only, on top of the lasting ones.
    fn show(&mut self, note: impl Into<String>, vertices: &[(usize, Role)], edges: &[(usize, Role)]) {
        let mut frame = GraphFrame { note: note.into(), vertices: self.vertices.clone(), edges: self.edges.clone() };
        vertices.iter().for_each(|(v, role)| frame.vertices[*v].0 = *role);
        edges.iter().for_each(|(e, role)| frame.edges[*e].0 = *role);
        if self.frames.len() >= MAX_FRAMES {
            self.frames.pop();
        }
        self.frames.push(frame);
    }

    fn mark(&mut self, vertex: usize, role: Role) {
        self.vertices[vertex].0 = role;
    }

    fn tag(&mut self, vertex: usize, tag: impl Into<String>) {
        self.vertices[vertex].1 = tag.into();
    }

    fn mark_edge(&mut self, edge: usize, role: Role) {
        self.edges[edge].0 = role;
    }

    fn finish(mut self, result: impl Into<String>) -> Result<Run, String> {
        let result = result.into();
        self.show(result.clone(), &[], &[]);
        Ok(Run { frames: self.frames, result })
    }
}

fn join(values: impl IntoIterator<Item = impl ToString>, by: &str) -> String {
    values.into_iter().map(|v| v.to_string()).collect::<Vec<_>>().join(by)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs an algorithm and checks what every run must fulfill.
    pub fn run(id: &str, graph: &Graph, start: usize, target: usize) -> Result<Run, String> {
        let algorithm = find(id).unwrap();
        let run = algorithm.run(graph, start, target)?;
        assert!(!run.frames.is_empty() && !run.result.is_empty());
        for frame in &run.frames {
            assert_eq!((frame.vertices.len(), frame.edges.len()), (graph.vertices(), graph.edges().len()));
            for (role, _) in frame.vertices.iter().chain(&frame.edges).filter(|(r, _)| *r != Role::Plain) {
                assert!(algorithm.legend.iter().any(|(r, _)| r == role), "{id} does not explain {role:?}: {}", frame.note);
            }
        }
        Ok(run)
    }

    #[test]
    fn every_sample_and_many_random_graphs_run() {
        for algorithm in ALGORITHMS {
            let sample = Graph::parse(algorithm.sample, algorithm.directed).unwrap();
            run(algorithm.id, &sample, 0, sample.vertices() - 1).unwrap();
            for seed in 0..40 {
                let n = 2 + (seed as usize * 7) % (MAX_VERTICES - 1);
                let graph = Graph::random(n, n * 3, algorithm.directed, seed);
                run(algorithm.id, &graph, 0, n - 1).unwrap();
            }
            assert!(algorithm.run(&sample, 99, 0).is_err() || !algorithm.has_start);
            assert!(algorithm.run(&Graph::parse("0 0", false).unwrap_or_default(), 0, 0).is_err());
        }
    }
}
