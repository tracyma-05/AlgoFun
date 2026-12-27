//! Disjoint sets, joined by size and flattened while searching.

use crate::film::{Film, unknown};
use crate::layout::tidy;
use crate::{Command, Demo, Structure};
use algo_steps::input::{number, numbers};
use algo_steps::scene::{Edge, Frame, Node, Scene};
use algo_steps::{Legend, Role};

const DEFAULT_SIZE: usize = 10;

pub struct UnionFind {
    /// A root is its own parent.
    parents: Vec<usize>,
    sizes: Vec<usize>,
    film: Film,
}

impl UnionFind {
    pub fn new() -> Self {
        Self::of(DEFAULT_SIZE)
    }

    fn of(n: usize) -> Self {
        Self { parents: (0..n).collect(), sizes: vec![1; n], film: Film::default() }
    }

    fn picture(&self, marks: &[(usize, Role)]) -> Scene {
        let n = self.parents.len();
        let mut scene = Scene::default();
        let children = |p: usize| (0..n).filter(|c| *c != p && self.parents[*c] == p).map(Some).collect();
        let mut left = 0.;
        for root in (0..n).filter(|r| self.parents[*r] == *r) {
            let placed = tidy(root, &children, &|_| 0.8);
            let (low, high) = placed.iter().fold((0f32, 0f32), |(low, high), (_, [x, _])| (low.min(*x), high.max(*x)));
            for (i, [x, y]) in placed {
                let role = marks.iter().rev().find(|(m, _)| *m == i).map_or(Role::Plain, |m| m.1);
                let tag = if i == root { format!("{} 个", self.sizes[i]) } else { String::new() };
                scene.nodes.push(Node::circle(i as u32, [left + x - low, y], i.to_string(), role).tagged(tag));
                if i != root {
                    scene.edges.push(Edge::new(i as u32, self.parents[i] as u32).arrow());
                }
            }
            left += high - low + 1.4;
        }
        scene
    }

    fn show(&mut self, note: impl Into<String>, marks: &[(usize, Role)]) {
        let scene = self.picture(marks);
        self.film.add(scene, note);
    }

    fn find(&mut self, start: usize) -> usize {
        let mut path = vec![start];
        let mut root = start;
        while self.parents[root] != root {
            self.show(format!("{root} 的上级是 {}，继续往上", self.parents[root]), &path.iter().map(|i| (*i, Role::Active)).collect::<Vec<_>>());
            root = self.parents[root];
            path.push(root);
        }
        self.show(format!("{root} 是根：{start} 属于 {root} 的集合"), &[(root, Role::Done)]);
        path.pop();
        // The last one hangs on the root already.
        path.pop();
        if !path.is_empty() {
            path.iter().for_each(|i| self.parents[*i] = root);
            let marks: Vec<(usize, Role)> = path.iter().map(|i| (*i, Role::Best)).chain([(root, Role::Done)]).collect();
            self.show("路径压缩：路上的节点直接挂到根下面", &marks);
        }
        root
    }

    fn union(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        if a == b {
            self.show(format!("两个数的根都是 {a}，已经在一起"), &[(a, Role::Done)]);
            return;
        }
        let (large, small) = if self.sizes[a] >= self.sizes[b] { (a, b) } else { (b, a) };
        self.show(format!("{large} 的集合有 {} 个，{small} 的有 {} 个：小的挂到大的下面", self.sizes[large], self.sizes[small]), &[(large, Role::Done), (small, Role::Best)]);
        self.parents[small] = large;
        self.sizes[large] += self.sizes[small];
        self.show(format!("合并完成，新集合有 {} 个", self.sizes[large]), &[(large, Role::Done), (small, Role::Best)]);
    }

    fn element(&self, value: i32) -> Result<usize, String> {
        let n = self.parents.len();
        usize::try_from(value).ok().filter(|i| *i < n).ok_or(format!("{value} 不在 0–{} 之间", n - 1))
    }
}

impl Structure for UnionFind {
    fn legend(&self) -> Legend {
        &[(Role::Active, "往上找的路"), (Role::Done, "集合的根"), (Role::Best, "改挂的节点")]
    }

    fn commands(&self) -> &'static [Command] {
        const { &[
            Command::new("union", "合并", "成对的整数：0 1 2 3 表示合并 0 和 1，再合并 2 和 3"),
            Command::new("find", "查找根", "一个整数"),
            Command::new("reset", "重新开始", "元素个数，2–20"),
        ] }
    }

    fn demos(&self) -> &'static [Demo] {
        const { &[
            Demo::new("示例", &[("union", "0 1 2 3 4 5 6 7 0 2 4 6")]),
            Demo::new("路径压缩", &[("union", "0 1 2 3 0 2 4 5 6 7 4 6 0 4"), ("find", "7")]),
        ] }
    }

    fn run(&mut self, command: &str, argument: &str) -> Result<Vec<Frame>, String> {
        match command {
            "union" => {
                let values = numbers(argument, "合并", 2..=40, -999..=999)?;
                let values = values.into_iter().map(|v| self.element(v)).collect::<Result<Vec<_>, _>>()?;
                if !values.len().is_multiple_of(2) {
                    return Err("合并：要成对输入".to_string());
                }
                values.chunks_exact(2).for_each(|pair| self.union(pair[0], pair[1]));
            }
            "find" => {
                let element = self.element(number(argument, "查找", -999..=999)?)?;
                self.find(element);
            }
            "reset" => {
                let n = number(argument, "元素个数", 2..=20)?;
                *self = Self::of(n as usize);
                self.show("每个元素各成一个集合", &[]);
            }
            _ => return Err(unknown()),
        }
        let rest = self.scene();
        Ok(self.film.finish(rest))
    }

    fn clear(&mut self) {
        *self = Self::new();
    }

    fn scene(&self) -> Scene {
        self.picture(&[])
    }

    fn summary(&self) -> String {
        let sets = self.parents.iter().enumerate().filter(|(i, p)| i == *p).count();
        format!("{} 个元素，{sets} 个集合", self.parents.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joined_elements_have_the_same_root() {
        let mut rng = algo_steps::Rng::new(2);
        for _ in 0..50 {
            let mut sets = UnionFind::of(20);
            let mut labels: Vec<usize> = (0..20).collect();
            for _ in 0..15 {
                let (a, b) = (rng.below(20), rng.below(20));
                sets.union(a, b);
                let (from, to) = (labels[a], labels[b]);
                labels.iter_mut().filter(|l| **l == from).for_each(|l| *l = to);
            }
            for a in 0..20 {
                for b in 0..20 {
                    assert_eq!(sets.find(a) == sets.find(b), labels[a] == labels[b]);
                }
            }
        }
    }
}
