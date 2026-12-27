//! Maximum flow.

use crate::{Film, Graph, Run, join};
use algo_steps::Role;
use std::collections::VecDeque;

pub fn edmonds_karp(graph: &Graph, start: usize, target: usize) -> Result<Run, String> {
    if start == target {
        return Err("起点和终点要不同".to_string());
    }
    if graph.edges().iter().any(|e| e.weight < 0) {
        return Err("容量不能是负数".to_string());
    }
    let n = graph.vertices();
    let edges = graph.edges();
    let mut flow = vec![0; edges.len()];
    let mut film = Film::new(graph);
    // For each vertex its edges in both directions: along an edge there is room, against it flow can be taken back.
    let mut around: Vec<Vec<(usize, usize, bool)>> = vec![Vec::new(); n];
    for (i, e) in edges.iter().enumerate() {
        around[e.from].push((e.to, i, true));
        around[e.to].push((e.from, i, false));
        film.edges[i].1 = format!("0/{}", e.weight);
    }
    film.show(format!("所有边的流量是 0，从 {start} 流向 {target}"), &[(start, Role::Active), (target, Role::Active)], &[]);
    let mut total = 0;
    loop {
        let mut before: Vec<Option<(usize, usize, bool)>> = vec![None; n];
        let mut seen = vec![false; n];
        seen[start] = true;
        let mut queue = VecDeque::from([start]);
        while let Some(v) = queue.pop_front() {
            for (next, edge, along) in &around[v] {
                let room = if *along { edges[*edge].weight - flow[*edge] } else { flow[*edge] };
                if room > 0 && !seen[*next] {
                    seen[*next] = true;
                    before[*next] = Some((v, *edge, *along));
                    queue.push_back(*next);
                }
            }
        }
        let reached: Vec<(usize, Role)> = (0..n).filter(|v| seen[*v]).map(|v| (v, Role::Range)).collect();
        if !seen[target] {
            let cut: Vec<usize> = (0..edges.len()).filter(|e| seen[edges[*e].from] && !seen[edges[*e].to]).collect();
            film.show(format!("从 {start} 只能到这些顶点，再也到不了 {target}"), &reached, &[]);
            cut.iter().for_each(|e| film.mark_edge(*e, Role::Fail));
            let list = join(cut.iter().map(|e| format!("{}→{}", edges[*e].from, edges[*e].to)), "、");
            return film.finish(format!("最大流是 {total}；最小割：{}", if list.is_empty() { "没有边" } else { &list }));
        }
        let mut path = Vec::new();
        let mut v = target;
        while let Some((from, edge, along)) = before[v] {
            path.push((from, edge, along));
            v = from;
        }
        path.reverse();
        let room = |(_, edge, along): &(usize, usize, bool)| if *along { edges[*edge].weight - flow[*edge] } else { flow[*edge] };
        let least = path.iter().map(room).min().unwrap_or(0);
        let names = join(path.iter().map(|p| p.0).chain([target]), " → ");
        let marks: Vec<(usize, Role)> = path.iter().map(|p| (p.0, Role::Path)).chain([(target, Role::Path)]).collect();
        let on_path: Vec<(usize, Role)> = path.iter().map(|p| (p.1, Role::Path)).collect();
        film.show(format!("最短的增广路 {names}，最窄处还能通过 {least}"), &marks, &on_path);
        for (_, edge, along) in &path {
            flow[*edge] += if *along { least } else { -least };
            film.edges[*edge] = (if flow[*edge] > 0 { Role::Done } else { Role::Plain }, format!("{}/{}", flow[*edge], edges[*edge].weight));
        }
        total += least;
        let changed: Vec<(usize, Role)> = path.iter().map(|p| (p.1, Role::Best)).collect();
        film.show(format!("沿路增加 {least}，总流量 {total}"), &marks, &changed);
    }
}

#[cfg(test)]
mod tests {
    use crate::Graph;
    use crate::tests::run;

    #[test]
    fn the_flow_equals_the_smallest_cut() {
        for seed in 0..30 {
            let graph = Graph::random(9, 22, true, seed);
            let least = (0..1u32 << 9)
                .filter(|side| side & 1 == 1 && side >> 8 & 1 == 0)
                .map(|side| graph.edges().iter().filter(|e| side >> e.from & 1 == 1 && side >> e.to & 1 == 0).map(|e| e.weight).sum::<i32>())
                .min()
                .unwrap();
            let result = run("graph.max-flow", &graph, 0, 8).unwrap().result;
            assert!(result.starts_with(&format!("最大流是 {least}；")), "{result} but {least}");
        }
        let sample = Graph::parse(crate::find("graph.max-flow").unwrap().sample, true).unwrap();
        assert!(run("graph.max-flow", &sample, 0, 5).unwrap().result.starts_with("最大流是 23"));
        assert!(crate::find("graph.max-flow").unwrap().run(&sample, 1, 1).is_err());
    }
}
