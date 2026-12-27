//! Minimum spanning trees.

use crate::{Film, Graph, Run};
use algo_steps::Role;

fn summary(edges: usize, vertices: usize, weight: i32) -> String {
    if edges + 1 == vertices { format!("最小生成树的总权重是 {weight}，共 {edges} 条边") } else { format!("图不连通：最小生成森林的总权重是 {weight}，共 {edges} 条边") }
}

pub fn prim(graph: &Graph, start: usize, _: usize) -> Result<Run, String> {
    let n = graph.vertices();
    let mut film = Film::new(graph);
    let mut inside = vec![false; n];
    let (mut weight, mut count) = (0, 0);
    for root in std::iter::once(start).chain(0..n) {
        if inside[root] {
            continue;
        }
        inside[root] = true;
        film.mark(root, Role::Done);
        film.show(format!("从 {root} 开始长树"), &[(root, Role::Active)], &[]);
        loop {
            let across: Vec<usize> = (0..graph.edges().len()).filter(|e| inside[graph.edges()[*e].from] != inside[graph.edges()[*e].to]).collect();
            let Some(best) = across.iter().copied().min_by_key(|e| graph.edges()[*e].weight) else { break };
            let edge = graph.edges()[best];
            let candidates: Vec<(usize, Role)> = across.iter().map(|e| (*e, Role::Range)).chain([(best, Role::Active)]).collect();
            film.show(format!("树内外之间有 {} 条边，最轻的是 {}–{}（{}）", across.len(), edge.from, edge.to, edge.weight), &[], &candidates);
            let new = if inside[edge.from] { edge.to } else { edge.from };
            inside[new] = true;
            weight += edge.weight;
            count += 1;
            film.mark(new, Role::Done);
            film.mark_edge(best, Role::Done);
            film.show(format!("{new} 加入树，总权重 {weight}"), &[(new, Role::Active)], &[]);
        }
    }
    film.finish(summary(count, n, weight))
}

pub fn kruskal(graph: &Graph, _: usize, _: usize) -> Result<Run, String> {
    let n = graph.vertices();
    let mut film = Film::new(graph);
    let mut order: Vec<usize> = (0..graph.edges().len()).collect();
    order.sort_by_key(|e| graph.edges()[*e].weight);
    let mut set: Vec<usize> = (0..n).collect();
    let (mut weight, mut count) = (0, 0);
    film.show("把所有边按权重从小到大排好", &[], &[]);
    for e in order {
        let edge = graph.edges()[e];
        film.show(format!("下一条最轻的边是 {}–{}（{}）", edge.from, edge.to, edge.weight), &[], &[(e, Role::Active)]);
        let (a, b) = (set[edge.from], set[edge.to]);
        if a == b {
            film.show(format!("{} 和 {} 已经连通，加上会成环，舍弃", edge.from, edge.to), &[], &[(e, Role::Fail)]);
            film.mark_edge(e, Role::Faint);
            continue;
        }
        set.iter_mut().filter(|s| **s == b).for_each(|s| *s = a);
        weight += edge.weight;
        count += 1;
        film.mark_edge(e, Role::Done);
        film.mark(edge.from, Role::Done);
        film.mark(edge.to, Role::Done);
        film.show(format!("连起两部分，总权重 {weight}"), &[], &[]);
    }
    film.finish(summary(count, n, weight))
}

#[cfg(test)]
mod tests {
    use crate::Graph;
    use crate::tests::run;

    #[test]
    fn both_find_trees_of_the_same_weight() {
        for seed in 0..60 {
            let graph = Graph::random(15, 40, false, seed);
            let (prim, kruskal) = (run("graph.prim", &graph, 3, 0).unwrap().result, run("graph.kruskal", &graph, 0, 0).unwrap().result);
            assert_eq!(prim, kruskal);
            assert!(prim.ends_with("共 14 条边"));
        }
        let sample = Graph::parse(crate::find("graph.prim").unwrap().sample, false).unwrap();
        assert_eq!(run("graph.kruskal", &sample, 0, 0).unwrap().result, "最小生成树的总权重是 37，共 8 条边");
        let apart = Graph::parse("4\n0 1 2\n2 3 5", false).unwrap();
        assert!(run("graph.prim", &apart, 0, 0).unwrap().result.starts_with("图不连通") && run("graph.kruskal", &apart, 0, 0).unwrap().result.contains("是 7"));
    }
}
