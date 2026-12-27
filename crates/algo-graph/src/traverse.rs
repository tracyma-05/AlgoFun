//! Visiting a graph, and what follows from the order of the visits.

use crate::{Film, Graph, Run, join};
use algo_steps::Role;
use std::collections::VecDeque;

struct Depth<'a> {
    film: Film<'a>,
    pre: Vec<Option<usize>>,
    order: Vec<usize>,
    post: Vec<usize>,
}

impl Depth<'_> {
    fn visit(&mut self, v: usize) {
        self.pre[v] = Some(self.order.len() + 1);
        self.order.push(v);
        self.film.tag(v, format!("{}/", self.order.len()));
        self.film.mark(v, Role::Range);
        self.film.show(format!("第 {} 个访问 {v}", self.order.len()), &[(v, Role::Active)], &[]);
        for (next, edge) in self.film.graph.around(v) {
            if self.pre[*next].is_some() {
                self.film.show(format!("{v} 的邻居 {next} 已经访问过"), &[(v, Role::Active), (*next, Role::Other)], &[(*edge, Role::Other)]);
                continue;
            }
            self.film.mark_edge(*edge, Role::Path);
            self.film.show(format!("{v} 的邻居 {next} 还没访问，走过去"), &[(v, Role::Active), (*next, Role::Other)], &[]);
            self.visit(*next);
            self.film.show(format!("回到 {v}"), &[(v, Role::Active)], &[]);
        }
        self.post.push(v);
        self.film.tag(v, format!("{}/{}", self.pre[v].unwrap_or(0), self.post.len()));
        self.film.mark(v, Role::Done);
        self.film.show(format!("{v} 的邻居都看完了，第 {} 个完成", self.post.len()), &[], &[]);
    }
}

pub fn depth_first(graph: &Graph, start: usize, _: usize) -> Result<Run, String> {
    let n = graph.vertices();
    let mut d = Depth { film: Film::new(graph), pre: vec![None; n], order: Vec::new(), post: Vec::new() };
    let mut parts = 0;
    for v in std::iter::once(start).chain(0..n) {
        if d.pre[v].is_none() {
            parts += 1;
            d.film.show(format!("从 {v} 开始第 {parts} 个连通分量"), &[(v, Role::Active)], &[]);
            d.visit(v);
        }
    }
    let (pre, post) = (join(&d.order, " "), join(&d.post, " "));
    d.film.finish(format!("先序：{pre}；后序：{post}；连通分量 {parts} 个"))
}

pub fn breadth_first(graph: &Graph, start: usize, _: usize) -> Result<Run, String> {
    let mut film = Film::new(graph);
    let n = graph.vertices();
    let mut layer: Vec<Option<usize>> = vec![None; n];
    let mut order = Vec::new();
    for root in std::iter::once(start).chain(0..n) {
        if layer[root].is_some() {
            continue;
        }
        layer[root] = Some(0);
        film.tag(root, "第 0 层");
        film.mark(root, Role::Range);
        film.show(format!("{root} 入队"), &[(root, Role::Active)], &[]);
        let mut queue = VecDeque::from([root]);
        while let Some(v) = queue.pop_front() {
            order.push(v);
            film.show(format!("{v} 出队，队列剩下：{}", join(&queue, " ")), &[(v, Role::Active)], &[]);
            for (next, edge) in graph.around(v) {
                if layer[*next].is_some() {
                    continue;
                }
                let depth = layer[v].unwrap_or(0) + 1;
                layer[*next] = Some(depth);
                queue.push_back(*next);
                film.tag(*next, format!("第 {depth} 层"));
                film.mark(*next, Role::Range);
                film.mark_edge(*edge, Role::Path);
                film.show(format!("发现 {next}，它在第 {depth} 层，入队"), &[(v, Role::Active), (*next, Role::Other)], &[]);
            }
            film.mark(v, Role::Done);
        }
    }
    let deepest = layer.iter().flatten().max().copied().unwrap_or(0);
    film.finish(format!("访问顺序：{}；最远 {deepest} 步", join(order, " ")))
}

struct Search<'a> {
    film: Film<'a>,
    seen: Vec<bool>,
    path: Vec<usize>,
    target: usize,
}

impl Search<'_> {
    fn go(&mut self, v: usize) -> bool {
        self.seen[v] = true;
        self.path.push(v);
        self.film.mark(v, Role::Path);
        self.film.show(format!("到了 {v}，路径：{}", join(&self.path, " → ")), &[(v, Role::Active)], &[]);
        if v == self.target {
            return true;
        }
        for (next, edge) in self.film.graph.around(v) {
            if self.seen[*next] {
                self.film.show(format!("{next} 去过了"), &[(v, Role::Active), (*next, Role::Other)], &[]);
                continue;
            }
            self.film.mark_edge(*edge, Role::Path);
            if self.go(*next) {
                return true;
            }
            self.film.mark_edge(*edge, Role::Fail);
            self.film.show(format!("{next} 走不通，退回 {v}"), &[(v, Role::Active)], &[]);
        }
        self.path.pop();
        self.film.mark(v, Role::Fail);
        false
    }
}

pub fn find_path(graph: &Graph, start: usize, target: usize) -> Result<Run, String> {
    let mut s = Search { film: Film::new(graph), seen: vec![false; graph.vertices()], path: Vec::new(), target };
    s.film.mark(target, Role::Pivot);
    s.film.show(format!("从 {start} 找到 {target}"), &[(start, Role::Active)], &[]);
    if !s.go(start) {
        return s.film.finish(format!("{start} 到不了 {target}"));
    }
    s.path.iter().for_each(|v| s.film.mark(*v, Role::Done));
    for pair in s.path.windows(2) {
        if let Some((_, edge)) = graph.around(pair[0]).iter().find(|(next, _)| *next == pair[1]) {
            s.film.mark_edge(*edge, Role::Done);
        }
    }
    let text = join(&s.path, " → ");
    s.film.finish(format!("找到一条路径（不一定最短）：{text}"))
}

pub fn bipartite(graph: &Graph, _: usize, _: usize) -> Result<Run, String> {
    let mut film = Film::new(graph);
    let mut group: Vec<Option<bool>> = vec![None; graph.vertices()];
    let role = |second: bool| if second { Role::High } else { Role::Low };
    let name = |second: bool| if second { "乙组" } else { "甲组" };
    for root in 0..graph.vertices() {
        if group[root].is_some() {
            continue;
        }
        group[root] = Some(false);
        film.mark(root, Role::Low);
        film.show(format!("{root} 先放进甲组"), &[], &[]);
        let mut queue = VecDeque::from([root]);
        while let Some(v) = queue.pop_front() {
            let own = group[v].unwrap_or(false);
            for (next, edge) in graph.around(v) {
                match group[*next] {
                    None => {
                        group[*next] = Some(!own);
                        queue.push_back(*next);
                        film.mark(*next, role(!own));
                        film.show(format!("{v} 在{}，邻居 {next} 放进{}", name(own), name(!own)), &[], &[(*edge, Role::Active)]);
                    }
                    Some(other) if other == own => {
                        film.mark_edge(*edge, Role::Fail);
                        return film.finish(format!("不是二分图：{v} 和 {next} 相邻却都在{}，有长度为奇数的环", name(own)));
                    }
                    Some(_) => film.show(format!("{v} 和 {next} 在不同组，没问题"), &[], &[(*edge, Role::Active)]),
                }
            }
        }
    }
    let members = |second: bool| join(group.iter().enumerate().filter(|(_, g)| **g == Some(second)).map(|(v, _)| v), " ");
    let (first, second) = (members(false), members(true));
    film.finish(format!("是二分图。甲组：{first}；乙组：{second}"))
}

/// Tarjan's search: when a vertex was found, and the earliest one that can be reached from below it.
struct Low<'a> {
    film: Film<'a>,
    found: Vec<Option<usize>>,
    low: Vec<usize>,
    count: usize,
    cuts: Vec<usize>,
    bridges: Vec<usize>,
    stack: Vec<usize>,
    component: Vec<Option<usize>>,
    components: Vec<Vec<usize>>,
}

impl<'a> Low<'a> {
    fn new(graph: &'a Graph) -> Self {
        let n = graph.vertices();
        Self {
            film: Film::new(graph),
            found: vec![None; n],
            low: vec![0; n],
            count: 0,
            cuts: Vec::new(),
            bridges: Vec::new(),
            stack: Vec::new(),
            component: vec![None; n],
            components: Vec::new(),
        }
    }

    fn enter(&mut self, v: usize) {
        self.count += 1;
        self.found[v] = Some(self.count);
        self.low[v] = self.count;
        self.film.mark(v, Role::Range);
        self.update_tag(v);
    }

    fn update_tag(&mut self, v: usize) {
        self.film.tag(v, format!("{}/{}", self.found[v].unwrap_or(0), self.low[v]));
    }

    fn lower(&mut self, v: usize, to: usize) {
        self.low[v] = self.low[v].min(to);
        self.update_tag(v);
    }

    fn cut(&mut self, v: usize, parent: Option<usize>) {
        self.enter(v);
        self.film.show(format!("访问 {v}：发现次序 {}，low 先等于它", self.count), &[(v, Role::Active)], &[]);
        let mut children = 0;
        for (next, edge) in self.film.graph.around(v) {
            if Some(*edge) == parent {
                continue;
            }
            if let Some(time) = self.found[*next] {
                self.lower(v, time);
                if time < self.found[v].unwrap_or(0) {
                    self.film.show(format!("{v}–{next} 是回边，low 变为 {}", self.low[v]), &[(v, Role::Active)], &[(*edge, Role::Other)]);
                }
                continue;
            }
            children += 1;
            self.cut(*next, Some(*edge));
            self.lower(v, self.low[*next]);
            let own = self.found[v].unwrap_or(0);
            if self.low[*next] > own {
                self.bridges.push(*edge);
                self.film.mark_edge(*edge, Role::Fail);
                self.film.show(format!("low[{next}] = {} > {own}：{next} 绕不回来，{v}–{next} 是桥", self.low[*next]), &[(v, Role::Active)], &[]);
            } else {
                self.film.show(format!("回到 {v}：low[{next}] = {}", self.low[*next]), &[(v, Role::Active)], &[]);
            }
            if parent.is_some() && self.low[*next] >= own && !self.cuts.contains(&v) {
                self.cuts.push(v);
                self.film.show(format!("low[{next}] ≥ {own}：去掉 {v} 会断开 {next}，{v} 是割点"), &[(v, Role::Pivot)], &[]);
            }
        }
        if parent.is_none() && children > 1 {
            self.cuts.push(v);
            self.film.show(format!("根 {v} 有 {children} 棵子树，是割点"), &[(v, Role::Pivot)], &[]);
        }
        self.film.mark(v, if self.cuts.contains(&v) { Role::Pivot } else { Role::Faint });
    }

    fn strong(&mut self, v: usize) {
        self.enter(v);
        self.stack.push(v);
        self.film.show(format!("访问 {v} 并入栈，栈：{}", join(&self.stack, " ")), &[(v, Role::Active)], &[]);
        for (next, edge) in self.film.graph.around(v) {
            match self.found[*next] {
                None => {
                    self.strong(*next);
                    self.lower(v, self.low[*next]);
                    self.film.show(format!("回到 {v}：low 是 {}", self.low[v]), &[(v, Role::Active)], &[]);
                }
                Some(time) if self.component[*next].is_none() => {
                    self.lower(v, time);
                    self.film.show(format!("{next} 还在栈里，low[{v}] 变为 {}", self.low[v]), &[(v, Role::Active)], &[(*edge, Role::Other)]);
                }
                Some(_) => {}
            }
        }
        if Some(self.low[v]) != self.found[v] {
            return;
        }
        let from = self.stack.iter().position(|s| *s == v).unwrap_or(0);
        let mut members = self.stack.split_off(from);
        members.sort_unstable();
        let number = self.components.len() + 1;
        for m in &members {
            self.component[*m] = Some(number);
            self.film.mark(*m, Role::Done);
            self.film.tag(*m, format!("分量 {number}"));
        }
        let marks: Vec<(usize, Role)> = members.iter().map(|m| (*m, Role::Best)).collect();
        self.film.show(format!("low[{v}] 等于发现次序：弹出 {}，是第 {number} 个强连通分量", join(&members, " ")), &marks, &[]);
        self.components.push(members);
    }
}

pub fn bridges(graph: &Graph, _: usize, _: usize) -> Result<Run, String> {
    let mut s = Low::new(graph);
    for v in 0..graph.vertices() {
        if s.found[v].is_none() {
            s.cut(v, None);
        }
    }
    s.cuts.sort_unstable();
    s.bridges.sort_unstable();
    let or_none = |text: String| if text.is_empty() { "没有".to_string() } else { text };
    let cuts = or_none(join(&s.cuts, " "));
    let bridges = or_none(join(s.bridges.iter().map(|e| format!("{}–{}", graph.edges()[*e].from, graph.edges()[*e].to)), "、"));
    s.film.finish(format!("割点：{cuts}；桥：{bridges}"))
}

pub fn strong_components(graph: &Graph, _: usize, _: usize) -> Result<Run, String> {
    let mut s = Low::new(graph);
    for v in 0..graph.vertices() {
        if s.found[v].is_none() {
            s.strong(v);
        }
    }
    let list = join(s.components.iter().map(|c| format!("{{{}}}", join(c, " "))), " ");
    let count = s.components.len();
    s.film.finish(format!("{count} 个强连通分量：{list}"))
}

pub fn topological(graph: &Graph, _: usize, _: usize) -> Result<Run, String> {
    let n = graph.vertices();
    let mut film = Film::new(graph);
    let mut incoming = vec![0; n];
    graph.edges().iter().for_each(|e| incoming[e.to] += 1);
    for (v, count) in incoming.iter().enumerate() {
        film.tag(v, format!("入度 {count}"));
    }
    let mut queue: VecDeque<usize> = (0..n).filter(|v| incoming[*v] == 0).collect();
    queue.iter().for_each(|v| film.mark(*v, Role::Range));
    film.show(format!("数出入度，入度为 0 的先入队：{}", join(&queue, " ")), &[], &[]);
    let mut order = Vec::new();
    while let Some(v) = queue.pop_front() {
        order.push(v);
        film.tag(v, format!("第 {} 个", order.len()));
        film.mark(v, Role::Done);
        film.show(format!("输出 {v}：{}", join(&order, " ")), &[(v, Role::Active)], &[]);
        for (next, edge) in graph.around(v) {
            incoming[*next] -= 1;
            film.tag(*next, format!("入度 {}", incoming[*next]));
            film.mark_edge(*edge, Role::Faint);
            let ready = incoming[*next] == 0;
            if ready {
                queue.push_back(*next);
                film.mark(*next, Role::Range);
            }
            film.show(format!("去掉 {v} → {next}，{next} 的入度剩 {}{}", incoming[*next], if ready { "，入队" } else { "" }), &[(v, Role::Active)], &[(*edge, Role::Other)]);
        }
    }
    if order.len() == n {
        return film.finish(format!("拓扑顺序：{}", join(order, " ")));
    }
    let stuck: Vec<usize> = (0..n).filter(|v| incoming[*v] > 0).collect();
    stuck.iter().for_each(|v| film.mark(*v, Role::Fail));
    film.finish(format!("没有拓扑顺序：{} 的入度降不到 0，图里有环", join(stuck, " ")))
}

#[cfg(test)]
mod tests {
    use crate::Graph;
    use crate::tests::run;

    fn result(id: &str, text: &str, directed: bool, start: usize, target: usize) -> String {
        run(id, &Graph::parse(text, directed).unwrap(), start, target).unwrap().result
    }

    fn components(graph: &Graph, without: Option<usize>) -> usize {
        let mut seen = vec![false; graph.vertices()];
        without.iter().for_each(|v| seen[*v] = true);
        let mut count = 0;
        for v in 0..graph.vertices() {
            let mut open = vec![v];
            count += usize::from(!seen[v]);
            while let Some(v) = open.pop() {
                if !std::mem::replace(&mut seen[v], true) {
                    open.extend(graph.around(v).iter().map(|a| a.0));
                }
            }
        }
        count
    }

    #[test]
    fn known_answers() {
        assert_eq!(result("graph.dfs", "4\n0 1\n0 2\n1 2", false, 0, 0), "先序：0 1 2 3；后序：2 1 0 3；连通分量 2 个");
        assert_eq!(result("graph.bfs", "5\n0 1\n0 2\n1 3\n3 4", false, 0, 0), "访问顺序：0 1 2 3 4；最远 3 步");
        assert_eq!(result("graph.path", "5\n0 1\n0 2\n2 3", false, 0, 3), "找到一条路径（不一定最短）：0 → 2 → 3");
        assert_eq!(result("graph.path", "5\n0 1\n0 2\n2 3", false, 0, 4), "0 到不了 4");
        assert_eq!(result("graph.bipartite", "4\n0 1\n1 2\n2 3\n3 0", false, 0, 0), "是二分图。甲组：0 2；乙组：1 3");
        assert!(result("graph.bipartite", "3\n0 1\n1 2\n2 0", false, 0, 0).starts_with("不是二分图"));
        assert_eq!(result("graph.bridges", "5\n0 1\n1 2\n2 0\n1 3\n3 4", false, 0, 0), "割点：1 3；桥：1–3、3–4");
        assert_eq!(result("graph.scc", "5\n0 1\n1 2\n2 0\n2 3\n3 4", true, 0, 0), "3 个强连通分量：{4} {3} {0 1 2}");
        assert_eq!(result("graph.topological", "4\n0 1\n0 2\n1 3\n2 3", true, 0, 0), "拓扑顺序：0 1 2 3");
        assert_eq!(result("graph.topological", "4\n0 1\n1 2\n2 1\n2 3", true, 0, 0), "没有拓扑顺序：1 2 3 的入度降不到 0，图里有环");
    }

    #[test]
    fn cut_vertices_are_those_whose_loss_divides_the_graph() {
        for seed in 0..40 {
            let graph = Graph::random(14, 16, false, seed);
            let expected: Vec<String> = (0..14).filter(|v| components(&graph, Some(*v)) > 1).map(|v| v.to_string()).collect();
            let result = run("graph.bridges", &graph, 0, 0).unwrap().result;
            let found = result.trim_start_matches("割点：").split('；').next().unwrap().to_string();
            assert_eq!(found, if expected.is_empty() { "没有".to_string() } else { expected.join(" ") });
        }
    }
}
