//! Shortest paths.

use crate::{Film, Graph, Run, join};
use algo_steps::Role;

struct Paths<'a> {
    film: Film<'a>,
    distance: Vec<Option<i32>>,
    /// The vertex and the edge before each vertex.
    before: Vec<Option<(usize, usize)>>,
}

impl<'a> Paths<'a> {
    fn new(graph: &'a Graph, start: usize) -> Self {
        let n = graph.vertices();
        let mut paths = Self { film: Film::new(graph), distance: vec![None; n], before: vec![None; n] };
        (0..n).for_each(|v| paths.film.tag(v, "∞"));
        paths.distance[start] = Some(0);
        paths.film.tag(start, "0");
        paths.film.mark(start, Role::Range);
        paths.film.show(format!("起点 {start} 的距离是 0，其他是 ∞"), &[(start, Role::Active)], &[]);
        paths
    }

    /// Tries to reach `to` over `from`. Returns whether that is shorter.
    fn relax(&mut self, from: usize, to: usize, edge: usize, weight: i32) -> bool {
        let Some(base) = self.distance[from] else { return false };
        let new = base + weight;
        let better = self.distance[to].is_none_or(|old| new < old);
        if better {
            self.distance[to] = Some(new);
            self.before[to] = Some((from, edge));
            self.film.tag(to, new.to_string());
            self.film.show(format!("经过 {from} 到 {to}：{base} + {weight} = {new}，更短"), &[(from, Role::Active), (to, Role::Best)], &[(edge, Role::Best)]);
        } else {
            let old = self.distance[to].unwrap_or(0);
            self.film.show(format!("经过 {from} 到 {to}：{base} + {weight} = {new}，不如 {old}"), &[(from, Role::Active)], &[(edge, Role::Other)]);
        }
        better
    }

    fn finish(mut self, start: usize, target: usize) -> Result<Run, String> {
        let Some(length) = self.distance[target] else {
            return self.film.finish(format!("{start} 到不了 {target}"));
        };
        let mut path = vec![target];
        self.film.mark(target, Role::Path);
        while let Some((before, edge)) = self.before[path[path.len() - 1]] {
            path.push(before);
            self.film.mark(before, Role::Path);
            self.film.mark_edge(edge, Role::Path);
        }
        path.reverse();
        self.film.finish(format!("{start} 到 {target} 的最短距离是 {length}：{}", join(path, " → ")))
    }
}

pub fn dijkstra(graph: &Graph, start: usize, target: usize) -> Result<Run, String> {
    if graph.edges().iter().any(|e| e.weight < 0) {
        return Err("Dijkstra 不能处理负权边，可以改用 Bellman–Ford".to_string());
    }
    let mut p = Paths::new(graph, start);
    let mut open: Vec<usize> = (0..graph.vertices()).collect();
    loop {
        let nearest = open.iter().enumerate().filter_map(|(i, v)| p.distance[*v].map(|d| (d, *v, i))).min();
        let Some((distance, v, i)) = nearest else { break };
        open.remove(i);
        p.film.mark(v, Role::Done);
        p.film.show(format!("没确定的里面 {v} 最近，距离 {distance} 就此确定"), &[(v, Role::Active)], &[]);
        for (next, edge) in graph.around(v) {
            if open.contains(next) && p.relax(v, *next, *edge, graph.edges()[*edge].weight) {
                p.film.mark(*next, Role::Range);
            }
        }
    }
    p.finish(start, target)
}

pub fn bellman_ford(graph: &Graph, start: usize, target: usize) -> Result<Run, String> {
    let mut p = Paths::new(graph, start);
    let n = graph.vertices();
    for round in 1..=n {
        let mut changed = None;
        for (i, e) in graph.edges().iter().enumerate() {
            if p.relax(e.from, e.to, i, e.weight) {
                p.film.mark(e.to, Role::Range);
                changed = Some(e.to);
            }
        }
        let Some(vertex) = changed else {
            p.film.show(format!("第 {round} 轮没有变化，可以提前结束"), &[], &[]);
            break;
        };
        if round < n {
            p.film.show(format!("第 {round} 轮结束，最多要 {} 轮", n - 1), &[], &[]);
            continue;
        }
        // After n steps back one is on the cycle for sure.
        let mut on_cycle = vertex;
        for _ in 0..n {
            on_cycle = p.before[on_cycle].map_or(on_cycle, |b| b.0);
        }
        let mut cycle = vec![on_cycle];
        while let Some((before, edge)) = p.before[cycle[cycle.len() - 1]] {
            p.film.mark(before, Role::Fail);
            p.film.mark_edge(edge, Role::Fail);
            cycle.push(before);
            if before == on_cycle {
                break;
            }
        }
        cycle.reverse();
        return p.film.finish(format!("第 {n} 轮还能变短：有负权环 {}，最短路不存在", join(cycle, " → ")));
    }
    p.finish(start, target)
}

#[cfg(test)]
mod tests {
    use crate::Graph;
    use crate::tests::run;

    fn distances(graph: &Graph, start: usize) -> Vec<i32> {
        let mut d = vec![i32::MAX / 2; graph.vertices()];
        d[start] = 0;
        for _ in 0..graph.vertices() {
            for e in graph.edges() {
                d[e.to] = d[e.to].min(d[e.from] + e.weight);
                if !graph.is_directed() {
                    d[e.from] = d[e.from].min(d[e.to] + e.weight);
                }
            }
        }
        d
    }

    #[test]
    fn distances_are_the_shortest() {
        for seed in 0..40 {
            for (id, directed) in [("graph.dijkstra", false), ("graph.bellman-ford", true)] {
                let graph = Graph::random(12, 25, directed, seed);
                let expected = distances(&graph, 0);
                for (target, length) in expected.iter().enumerate() {
                    let result = run(id, &graph, 0, target).unwrap().result;
                    assert!(result.starts_with(&format!("0 到 {target} 的最短距离是 {length}：0")), "{result} but {length}");
                }
            }
        }
    }

    #[test]
    fn negative_weights() {
        let graph = Graph::parse("4\n0 1 4\n0 2 5\n2 1 -3\n1 3 1", true).unwrap();
        assert_eq!(run("graph.bellman-ford", &graph, 0, 3).unwrap().result, "0 到 3 的最短距离是 3：0 → 2 → 1 → 3");
        assert!(run("graph.dijkstra", &graph, 0, 3).is_err());
        let cycle = Graph::parse("4\n0 1 1\n1 2 -2\n2 1 1\n2 3 1", true).unwrap();
        assert!(run("graph.bellman-ford", &cycle, 0, 3).unwrap().result.contains("有负权环"));
    }
}
