use algo_steps::Rng;

pub const MAX_VERTICES: usize = 30;
pub const MAX_EDGES: usize = 90;
const MAX_WEIGHT: i32 = 999;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Link {
    pub from: usize,
    pub to: usize,
    pub weight: i32,
}

/// Without loops and without parallel edges.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Graph {
    vertices: usize,
    edges: Vec<Link>,
    directed: bool,
    /// For each vertex its neighbors with the index of the edge, in the order of the neighbors.
    around: Vec<Vec<(usize, usize)>>,
}

impl Graph {
    fn new(vertices: usize, mut edges: Vec<Link>, directed: bool) -> Self {
        if !directed {
            edges.iter_mut().filter(|e| e.from > e.to).for_each(|e| (e.from, e.to) = (e.to, e.from));
        }
        let mut around = vec![Vec::new(); vertices];
        for (i, e) in edges.iter().enumerate() {
            around[e.from].push((e.to, i));
            if !directed {
                around[e.to].push((e.from, i));
            }
        }
        around.iter_mut().for_each(|a: &mut Vec<_>| a.sort_unstable());
        Self { vertices, edges, directed, around }
    }

    /// The first line holds the number of vertices and may hold that of the edges. Each other line is an edge, with a
    /// weight if it has one.
    pub fn parse(text: &str, directed: bool) -> Result<Self, String> {
        let mut lines = text.lines().enumerate().map(|(i, l)| (i + 1, l.trim())).filter(|(_, l)| !l.is_empty());
        let (_, first) = lines.next().ok_or("第一行写顶点数和边数")?;
        let vertices = first.split_whitespace().next().and_then(|v| v.parse().ok()).ok_or(format!("第一行：“{first}”不是顶点数"))?;
        if !(1..=MAX_VERTICES).contains(&vertices) {
            return Err(format!("顶点数：要在 1–{MAX_VERTICES} 之间"));
        }
        let mut edges: Vec<Link> = Vec::new();
        for (number, line) in lines {
            let parts: Vec<i32> = line.split(|c: char| c.is_whitespace() || c == ',').filter(|p| !p.is_empty()).map(str::parse).collect::<Result<_, _>>().map_err(|_| format!("第 {number} 行：“{line}”里有不是整数的内容"))?;
            let (from, to, weight) = match parts[..] {
                [from, to] => (from, to, 1),
                [from, to, weight] => (from, to, weight),
                _ => return Err(format!("第 {number} 行：要写成“起点 终点”或“起点 终点 权重”")),
            };
            let vertex = |v: i32| usize::try_from(v).ok().filter(|v| *v < vertices).ok_or(format!("第 {number} 行：顶点 {v} 不在 0–{} 之间", vertices - 1));
            let (from, to) = (vertex(from)?, vertex(to)?);
            if from == to {
                return Err(format!("第 {number} 行：不支持自己连自己"));
            }
            if weight.abs() > MAX_WEIGHT {
                return Err(format!("第 {number} 行：权重要在 -{MAX_WEIGHT}–{MAX_WEIGHT} 之间"));
            }
            if edges.iter().any(|e| (e.from, e.to) == (from, to) || (!directed && (e.from, e.to) == (to, from))) {
                return Err(format!("第 {number} 行：{from} 和 {to} 之间的边重复了"));
            }
            edges.push(Link { from, to, weight });
        }
        if edges.len() > MAX_EDGES {
            return Err(format!("最多 {MAX_EDGES} 条边，现在有 {} 条", edges.len()));
        }
        Ok(Self::new(vertices, edges, directed))
    }

    /// Connected; weights are 1–20. A directed graph also has a way from vertex 0 to every other.
    pub fn random(vertices: usize, edges: usize, directed: bool, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let n = vertices.clamp(1, MAX_VERTICES);
        let possible = if directed { n * (n - 1) } else { n * (n - 1) / 2 };
        let wanted = edges.clamp(n - 1, MAX_EDGES).min(possible);
        let mut links: Vec<Link> = Vec::new();
        let mut taken = vec![false; n * n];
        let mut add = |from: usize, to: usize, links: &mut Vec<Link>, rng: &mut Rng| {
            if from == to || taken[from * n + to] || (!directed && taken[to * n + from]) {
                return;
            }
            taken[from * n + to] = true;
            links.push(Link { from, to, weight: 1 + rng.below(20) as i32 });
        };
        for to in 1..n {
            let from = rng.below(to);
            add(from, to, &mut links, &mut rng);
        }
        // Nearly complete graphs would need many tries, so the tries are limited.
        for _ in 0..wanted * 20 {
            if links.len() >= wanted {
                break;
            }
            let (from, to) = (rng.below(n), rng.below(n));
            add(from, to, &mut links, &mut rng);
        }
        Self::new(n, links, directed)
    }

    pub fn text(&self, weighted: bool) -> String {
        let mut text = format!("{} {}", self.vertices, self.edges.len());
        for e in &self.edges {
            text += &if weighted { format!("\n{} {} {}", e.from, e.to, e.weight) } else { format!("\n{} {}", e.from, e.to) };
        }
        text
    }

    pub fn vertices(&self) -> usize {
        self.vertices
    }

    pub fn edges(&self) -> &[Link] {
        &self.edges
    }

    pub fn is_directed(&self) -> bool {
        self.directed
    }

    /// Neighbors (of a directed graph those it leads to) with the index of the edge.
    pub fn around(&self, vertex: usize) -> &[(usize, usize)] {
        &self.around[vertex]
    }

    /// Positions in units of a node distance: connected vertices pull each other, all push each other away.
    pub fn arrange(&self) -> Vec<[f32; 2]> {
        let n = self.vertices;
        let radius = (n as f32).sqrt() * 1.1;
        let mut at: Vec<[f32; 2]> = (0..n)
            .map(|i| {
                let angle = i as f32 / n as f32 * std::f32::consts::TAU;
                [angle.cos() * radius * 1.4, angle.sin() * radius]
            })
            .collect();
        const REST: f32 = 1.9;
        const ROUNDS: usize = 300;
        for round in 0..ROUNDS {
            let mut force = vec![[0f32; 2]; n];
            for i in 0..n {
                for j in 0..i {
                    let (dx, dy) = (at[i][0] - at[j][0], at[i][1] - at[j][1]);
                    let distance = dx.hypot(dy).max(0.05);
                    let push = REST * REST / distance / distance;
                    for (k, d) in [dx, dy].into_iter().enumerate() {
                        force[i][k] += d * push;
                        force[j][k] -= d * push;
                    }
                }
                // Keeps loose parts together, and the picture wider than high.
                force[i][0] -= at[i][0] * 0.12;
                force[i][1] -= at[i][1] * 0.3;
            }
            for e in &self.edges {
                let (dx, dy) = (at[e.to][0] - at[e.from][0], at[e.to][1] - at[e.from][1]);
                let pull = dx.hypot(dy) / REST;
                for (k, d) in [dx, dy].into_iter().enumerate() {
                    force[e.from][k] += d * pull;
                    force[e.to][k] -= d * pull;
                }
            }
            let most = 0.5 * (1. - round as f32 / ROUNDS as f32);
            for (at, force) in at.iter_mut().zip(force) {
                let length = force[0].hypot(force[1]).max(1e-6);
                let step = (length * 0.1).min(most) / length;
                at[0] += force[0] * step;
                at[1] += force[1] * step;
            }
        }
        at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_read_and_written() {
        let graph = Graph::parse("3 2\n0 1 5\n 2,1 -7 \n", false).unwrap();
        assert_eq!(graph.text(true), "3 2\n0 1 5\n1 2 -7");
        assert_eq!(graph.around(1), [(0, 0), (2, 1)]);
        let directed = Graph::parse("3\n0 1\n1 0", true).unwrap();
        assert_eq!((directed.around(0), directed.around(1)), (&[(1, 0)][..], &[(0, 1)][..]));
        for (text, line) in [("", "第一行"), ("x", "第一行"), ("99", "顶点数"), ("3\n0 3", "第 2 行"), ("3\n0", "第 2 行"), ("3\n1 1", "自己"), ("3\n0 1\n1 0", "第 3 行"), ("3\n0 a", "不是整数")] {
            assert!(Graph::parse(text, false).unwrap_err().contains(line), "{text}");
        }
    }

    #[test]
    fn a_random_graph_is_connected_and_reads_back() {
        for seed in 0..60 {
            let n = 1 + seed as usize % MAX_VERTICES;
            let graph = Graph::random(n, n * 2, seed % 2 == 0, seed);
            assert_eq!(Graph::parse(&graph.text(true), seed % 2 == 0).unwrap(), graph);
            let mut seen = vec![false; n];
            let mut open = vec![0];
            while let Some(v) = open.pop() {
                if !std::mem::replace(&mut seen[v], true) {
                    open.extend(graph.around(v).iter().map(|a| a.0));
                }
            }
            assert!(seen.into_iter().all(|s| s));
        }
    }

    #[test]
    fn vertices_do_not_lie_on_each_other() {
        for seed in 0..20 {
            let graph = Graph::random(MAX_VERTICES, 45, false, seed);
            let at = graph.arrange();
            for i in 0..at.len() {
                for j in 0..i {
                    let distance = (at[i][0] - at[j][0]).hypot(at[i][1] - at[j][1]);
                    assert!(distance > 0.8 && at[i][0].is_finite(), "{seed}: {i} and {j} are {distance} apart");
                }
            }
        }
    }
}
