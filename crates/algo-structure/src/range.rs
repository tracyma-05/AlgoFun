//! Trees over an array that answer questions about ranges.

use crate::film::{Film, join, unknown};
use crate::layout::tidy;
use crate::{Command, Demo, Structure};
use algo_steps::input::{number, numbers};
use algo_steps::scene::{Edge, Frame, Node, Scene};
use algo_steps::{Legend, Role};

const MAX_VALUES: usize = 16;
const EXAMPLE: &str = "5 8 6 3 2 7 2 6";
/// Ids of the cells of the array.
const FIRST_CELL_ID: u32 = 1000;

fn read(argument: &str) -> Result<Vec<i32>, String> {
    numbers(argument, "数组", 1..=MAX_VALUES, -999..=999)
}

fn index(value: i32, n: usize) -> Result<usize, String> {
    usize::try_from(value).ok().filter(|i| *i < n).ok_or(if n == 0 { "先建立数组".to_string() } else { format!("下标：{value} 不在 0–{} 之间", n - 1) })
}

/// The array as a row of boxes centered below a tree.
fn row(values: &[i32], y: f32, role: impl Fn(usize) -> Role) -> Vec<Node> {
    let left = -((values.len() as f32 - 1.) / 2.);
    let cell = |(i, value): (usize, &i32)| Node::boxed(FIRST_CELL_ID + i as u32, [left + i as f32, y], 0.96, value.to_string(), role(i)).tagged(i.to_string());
    values.iter().enumerate().map(cell).collect()
}

pub struct SegmentTree {
    values: Vec<i32>,
    /// Node 1 is the root, 2n and 2n+1 its children.
    sums: Vec<i32>,
    film: Film,
}

impl SegmentTree {
    pub fn new() -> Self {
        Self { values: Vec::new(), sums: Vec::new(), film: Film::default() }
    }

    /// Node, first index, end of the range.
    fn spans(&self) -> Vec<(usize, usize, usize)> {
        fn collect(node: usize, from: usize, to: usize, out: &mut Vec<(usize, usize, usize)>) {
            out.push((node, from, to));
            if to - from > 1 {
                let middle = from.midpoint(to);
                collect(2 * node, from, middle, out);
                collect(2 * node + 1, middle, to, out);
            }
        }
        let mut spans = Vec::new();
        if !self.values.is_empty() {
            collect(1, 0, self.values.len(), &mut spans);
        }
        spans
    }

    fn picture(&self, marks: &[(usize, Role)]) -> Scene {
        let mut scene = Scene::default();
        if self.values.is_empty() {
            return scene;
        }
        let spans = self.spans();
        let span = |n: usize| spans.iter().find(|s| s.0 == n).map_or((0, 1), |s| (s.1, s.2));
        let children = |n: usize| {
            let (from, to) = span(n);
            if to - from > 1 { vec![Some(2 * n), Some(2 * n + 1)] } else { Vec::new() }
        };
        for (n, at) in tidy(1, &children, &|_| 1.1) {
            let (from, to) = span(n);
            let role = marks.iter().rev().find(|(m, _)| *m == n).map_or(Role::Plain, |m| m.1);
            let tag = if to - from == 1 { format!("[{from}]") } else { format!("[{from}–{}]", to - 1) };
            scene.nodes.push(Node::boxed(n as u32, at, 1.1, self.sums[n].to_string(), role).tagged(tag));
            scene.edges.extend(children(n).into_iter().flatten().map(|c| Edge::new(n as u32, c as u32)));
        }
        scene
    }

    fn show(&mut self, note: impl Into<String>, marks: &[(usize, Role)]) {
        let scene = self.picture(marks);
        self.film.add(scene, note);
    }

    fn build(&mut self, values: Vec<i32>) {
        self.sums = vec![0; 4 * values.len()];
        self.values = values;
        self.show("每个节点负责一段下标，先算叶子", &[]);
        for (node, from, to) in self.spans().into_iter().rev() {
            if to - from == 1 {
                self.sums[node] = self.values[from];
                self.show(format!("叶子 [{from}] = {}", self.values[from]), &[(node, Role::Best)]);
            } else {
                self.sums[node] = self.sums[2 * node] + self.sums[2 * node + 1];
                self.show(format!("两个孩子相加：{} + {} = {}", self.sums[2 * node], self.sums[2 * node + 1], self.sums[node]), &[(node, Role::Best), (2 * node, Role::Other), (2 * node + 1, Role::Other)]);
            }
        }
    }

    fn sum(&mut self, (node, from, to): (usize, usize, usize), low: usize, high: usize, taken: &mut Vec<(usize, Role)>) -> i32 {
        let with = |taken: &[(usize, Role)], role| taken.iter().copied().chain([(node, role)]).collect::<Vec<_>>();
        if to <= low || high <= from {
            self.show(format!("[{from}–{}] 与查询范围没有交集，返回 0", to - 1), &with(taken, Role::Faint));
            return 0;
        }
        if low <= from && to <= high {
            taken.push((node, Role::Done));
            self.show(format!("[{from}–{}] 全在查询范围里，直接取 {}", to - 1, self.sums[node]), taken);
            return self.sums[node];
        }
        self.show(format!("[{from}–{}] 只有一部分在范围里，分头问两个孩子", to - 1), &with(taken, Role::Active));
        let middle = from.midpoint(to);
        self.sum((2 * node, from, middle), low, high, taken) + self.sum((2 * node + 1, middle, to), low, high, taken)
    }
}

impl Structure for SegmentTree {
    fn legend(&self) -> Legend {
        &[(Role::Active, "正在访问"), (Role::Best, "刚算出"), (Role::Other, "用到的孩子"), (Role::Done, "计入答案"), (Role::Faint, "范围之外")]
    }

    fn commands(&self) -> &'static [Command] {
        const { &[
            Command::new("build", "建立", "1–16 个整数"),
            Command::new("sum", "区间和", "两个下标：起点 终点（都包含，从 0 开始）"),
            Command::new("set", "单点修改", "两个整数：下标 新值"),
        ] }
    }

    fn demos(&self) -> &'static [Demo] {
        const { &[Demo::new("示例", &[("build", EXAMPLE)]), Demo::new("区间查询", &[("build", EXAMPLE), ("sum", "1 6")]), Demo::new("单点修改", &[("build", EXAMPLE), ("set", "3 10")])] }
    }

    fn run(&mut self, command: &str, argument: &str) -> Result<Vec<Frame>, String> {
        let n = self.values.len();
        match command {
            "build" => self.build(read(argument)?),
            "sum" => {
                let bounds = numbers(argument, "区间", 2..=2, -999..=999)?;
                let (low, high) = (index(bounds[0], n)?, index(bounds[1], n)?);
                if low > high {
                    return Err("区间：起点不能大于终点".to_string());
                }
                let mut taken = Vec::new();
                let sum = self.sum((1, 0, n), low, high + 1, &mut taken);
                self.show(format!("[{low}–{high}] 的和是 {sum}，只用了 {} 个节点", taken.len()), &taken);
            }
            "set" => {
                let parts = numbers(argument, "下标和新值", 2..=2, -999..=999)?;
                let at = index(parts[0], n)?;
                self.values[at] = parts[1];
                let above: Vec<_> = self.spans().into_iter().filter(|(_, from, to)| (*from..*to).contains(&at)).collect();
                for (node, from, to) in above.into_iter().rev() {
                    self.sums[node] = if to - from == 1 { parts[1] } else { self.sums[2 * node] + self.sums[2 * node + 1] };
                    let note = if to - from == 1 { format!("叶子 [{at}] 改成 {}", parts[1]) } else { format!("重新相加：[{from}–{}] = {}", to - 1, self.sums[node]) };
                    self.show(note, &[(node, Role::Best)]);
                }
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
        format!("数组：{}", if self.values.is_empty() { "空".to_string() } else { join(&self.values) })
    }
}

/// A binary indexed tree. Node i covers the `i & -i` values that end at i, counted from 1.
pub struct FenwickTree {
    values: Vec<i32>,
    sums: Vec<i32>,
    film: Film,
}

fn low_bit(i: usize) -> usize {
    1 << i.trailing_zeros()
}

impl FenwickTree {
    pub fn new() -> Self {
        Self { values: Vec::new(), sums: Vec::new(), film: Film::default() }
    }

    fn picture(&self, marks: &[(usize, Role)], cells: Option<(usize, usize, Role)>) -> Scene {
        let n = self.values.len();
        let mut scene = Scene::default();
        if n == 0 {
            return scene;
        }
        let left = -((n as f32 - 1.) / 2.);
        for i in 1..=n {
            let span = low_bit(i);
            let role = marks.iter().rev().find(|(m, _)| *m == i).map_or(Role::Plain, |m| m.1);
            let x = left + (i - 1) as f32 - (span - 1) as f32 / 2.;
            scene.nodes.push(Node::boxed(i as u32, [x, -(span.ilog2() as f32) * 1.3], span as f32 - 0.08, self.sums[i].to_string(), role).tagged(format!("T{i}")));
        }
        scene.nodes.extend(row(&self.values, 1.6, |i| cells.filter(|(from, to, _)| (*from..*to).contains(&i)).map_or(Role::Plain, |c| c.2)));
        scene
    }

    fn show(&mut self, note: impl Into<String>, marks: &[(usize, Role)], cells: Option<(usize, usize, Role)>) {
        let scene = self.picture(marks, cells);
        self.film.add(scene, note);
    }

    fn add(&mut self, at: usize, delta: i32) {
        self.values[at] += delta;
        let mut i = at + 1;
        let mut path = Vec::new();
        while i <= self.values.len() {
            self.sums[i] += delta;
            path.push((i, Role::Best));
            self.show(format!("T{i} 包含下标 {at}，加上 {delta}；下一个是 {i} + {} = {}", low_bit(i), i + low_bit(i)), &path, Some((at, at + 1, Role::Active)));
            i += low_bit(i);
        }
    }

    fn prefix(&mut self, end: usize) -> i32 {
        let (mut i, mut sum) = (end, 0);
        let mut path = Vec::new();
        while i > 0 {
            sum += self.sums[i];
            path.push((i, Role::Done));
            self.show(format!("加上 T{i} = {}，和是 {sum}；下一个是 {i} − {} = {}", self.sums[i], low_bit(i), i - low_bit(i)), &path, Some((i - low_bit(i), end, Role::Done)));
            i -= low_bit(i);
        }
        sum
    }
}

impl Structure for FenwickTree {
    fn legend(&self) -> Legend {
        &[(Role::Active, "修改的位置"), (Role::Best, "更新的节点"), (Role::Done, "计入答案")]
    }

    fn commands(&self) -> &'static [Command] {
        const { &[
            Command::new("build", "建立", "1–16 个整数"),
            Command::new("prefix", "前缀和", "一个下标：从开头加到它（包含，从 0 开始）"),
            Command::new("add", "单点增加", "两个整数：下标 增量"),
        ] }
    }

    fn demos(&self) -> &'static [Demo] {
        const { &[Demo::new("示例", &[("build", EXAMPLE)]), Demo::new("前缀和", &[("build", EXAMPLE), ("prefix", "6")]), Demo::new("单点增加", &[("build", EXAMPLE), ("add", "2 5")])] }
    }

    fn run(&mut self, command: &str, argument: &str) -> Result<Vec<Frame>, String> {
        let n = self.values.len();
        match command {
            "build" => {
                let values = read(argument)?;
                (self.values, self.sums) = (vec![0; values.len()], vec![0; values.len() + 1]);
                self.show("从全 0 开始，把每个数加进去", &[], None);
                values.into_iter().enumerate().for_each(|(i, v)| self.add(i, v));
            }
            "prefix" => {
                let at = index(number(argument, "下标", -999..=999)?, n)?;
                let sum = self.prefix(at + 1);
                self.show(format!("[0–{at}] 的和是 {sum}"), &[], Some((0, at + 1, Role::Done)));
            }
            "add" => {
                let parts = numbers(argument, "下标和增量", 2..=2, -999..=999)?;
                self.add(index(parts[0], n)?, parts[1]);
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
        self.picture(&[], None)
    }

    fn summary(&self) -> String {
        format!("数组：{}", if self.values.is_empty() { "空".to_string() } else { join(&self.values) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_agree_with_adding_everything_up() {
        let mut rng = algo_steps::Rng::new(1);
        for n in 1..=16 {
            let mut values: Vec<i32> = (0..n).map(|_| rng.below(40) as i32 - 20).collect();
            let (mut segments, mut fenwick) = (SegmentTree::new(), FenwickTree::new());
            segments.run("build", &join(&values)).unwrap();
            fenwick.run("build", &join(&values)).unwrap();
            for _ in 0..20 {
                let (at, delta) = (rng.below(n), rng.below(9) as i32 - 4);
                values[at] += delta;
                segments.run("set", &format!("{at} {}", values[at])).unwrap();
                fenwick.run("add", &format!("{at} {delta}")).unwrap();
                let (a, b) = (rng.below(n), rng.below(n));
                let (low, high) = (a.min(b), a.max(b));
                assert_eq!(segments.sum((1, 0, n), low, high + 1, &mut Vec::new()), values[low..=high].iter().sum::<i32>());
                assert_eq!(fenwick.prefix(high + 1), values[..=high].iter().sum::<i32>());
                (segments.film, fenwick.film) = Default::default();
            }
        }
        assert!(SegmentTree::new().run("sum", "0 0").is_err());
    }
}
