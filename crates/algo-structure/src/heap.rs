//! Binary heaps, as a tree and as the array it is kept in.

use crate::film::{Film, join, unknown};
use crate::layout::tidy;
use crate::{Command, Demo, Structure};
use algo_steps::input::numbers;
use algo_steps::scene::{Edge, Frame, Node, Scene};
use algo_steps::{Legend, Role};

const MAX_VALUES: usize = 31;
/// Ids of the cells of the array.
const FIRST_CELL_ID: u32 = 1 << 20;

pub struct Heap {
    max: bool,
    /// Values with the id of their node.
    items: Vec<(u32, i32)>,
    next_id: u32,
    film: Film,
}

const COMMANDS: &[Command] = &[
    Command::new("insert", "插入", "一个或多个整数，用空格分隔"),
    Command::new("pop", "取出堆顶", ""),
    Command::new("build", "建堆", "一组整数：代替现有内容，自下而上建堆"),
    Command::new("sort", "依次取空", ""),
];
const LEGEND: Legend = &[(Role::Active, "正在上浮或下沉"), (Role::Other, "比较的另一方"), (Role::Best, "刚放入"), (Role::Done, "堆顶"), (Role::Fail, "取出")];

impl Heap {
    pub fn new(max: bool) -> Self {
        Self { max, items: Vec::new(), next_id: 1, film: Film::default() }
    }

    fn value(&self, i: usize) -> i32 {
        self.items[i].1
    }

    /// Whether the value at `i` belongs above the one at `j`.
    fn before(&self, i: usize, j: usize) -> bool {
        if self.max { self.value(i) > self.value(j) } else { self.value(i) < self.value(j) }
    }

    fn picture(&self, marks: &[(usize, Role)]) -> Scene {
        let n = self.items.len();
        let mut scene = Scene::default();
        if n == 0 {
            return scene;
        }
        let role = |i: usize| marks.iter().rev().find(|(j, _)| *j == i).map_or(Role::Plain, |m| m.1);
        let mut bottom = 0f32;
        for (i, at) in tidy(0, &|i| [2 * i + 1, 2 * i + 2].map(|c| (c < n).then_some(c)).to_vec(), &|_| 0.8) {
            let (id, value) = self.items[i];
            bottom = bottom.max(at[1]);
            scene.nodes.push(Node::circle(id, at, value.to_string(), role(i)).tagged(i.to_string()));
            scene.edges.extend([2 * i + 1, 2 * i + 2].into_iter().filter(|c| *c < n).map(|c| Edge::new(id, self.items[c].0)));
        }
        for i in 0..n {
            let x = i as f32 - (n - 1) as f32 / 2.;
            scene.nodes.push(Node::boxed(FIRST_CELL_ID + i as u32, [x, bottom + 1.6], 0.96, self.value(i).to_string(), role(i)).tagged(i.to_string()));
        }
        scene
    }

    fn show(&mut self, note: impl Into<String>, marks: &[(usize, Role)]) {
        let scene = self.picture(marks);
        self.film.add(scene, note);
    }

    fn push(&mut self, value: i32) {
        self.items.push((self.next_id, value));
        self.next_id += 1;
    }

    fn sift_up(&mut self, mut i: usize) {
        while i > 0 {
            let parent = (i - 1) / 2;
            let (value, above) = (self.value(i), self.value(parent));
            if !self.before(i, parent) {
                self.show(format!("{value} 不用超过父节点 {above}，停下"), &[(parent, Role::Other), (i, Role::Active)]);
                return;
            }
            self.show(format!("{value} 应在父节点 {above} 上面，交换"), &[(parent, Role::Other), (i, Role::Active)]);
            self.items.swap(i, parent);
            i = parent;
            self.show(format!("{value} 上浮到 [{i}]"), &[(i, Role::Active)]);
        }
    }

    fn sift_down(&mut self, mut i: usize) {
        loop {
            let (left, right) = (2 * i + 1, 2 * i + 2);
            if left >= self.items.len() {
                return;
            }
            let child = if right < self.items.len() && self.before(right, left) { right } else { left };
            let (value, below) = (self.value(i), self.value(child));
            let marks = [(left, Role::Other), (if right < self.items.len() { right } else { left }, Role::Other), (i, Role::Active)];
            if !self.before(child, i) {
                self.show(format!("{value} 已经在孩子上面，停下"), &marks);
                return;
            }
            self.show(format!("孩子 {below} 应在 {value} 上面，交换"), &marks);
            self.items.swap(i, child);
            i = child;
            self.show(format!("{value} 下沉到 [{i}]"), &[(i, Role::Active)]);
        }
    }

    fn pop(&mut self) -> Option<i32> {
        let last = self.items.len().checked_sub(1)?;
        let top = self.value(0);
        self.show(format!("取出堆顶 {top}"), &[(0, Role::Fail)]);
        self.items.swap(0, last);
        self.items.pop();
        if last > 0 {
            self.show(format!("把最后一个数 {} 放到堆顶", self.value(0)), &[(0, Role::Best)]);
            self.sift_down(0);
        }
        Some(top)
    }

    fn read(argument: &str, now: usize) -> Result<Vec<i32>, String> {
        let values = numbers(argument, "数值", 1..=MAX_VALUES, -999..=9999)?;
        if now + values.len() > MAX_VALUES { Err(format!("最多放 {MAX_VALUES} 个数，现在有 {now} 个")) } else { Ok(values) }
    }
}

impl Structure for Heap {
    fn legend(&self) -> Legend {
        LEGEND
    }

    fn commands(&self) -> &'static [Command] {
        COMMANDS
    }

    fn demos(&self) -> &'static [Demo] {
        const { &[
            Demo::new("示例：自下而上建堆", &[("build", "12 35 7 48 22 90 15 61 3 40")]),
            Demo::new("逐个插入", &[("insert", "12 35 7 48 22 90 15 61")]),
            Demo::new("依次取空：堆排序", &[("build", "12 35 7 48 22 90 15"), ("sort", "")]),
        ] }
    }

    fn run(&mut self, command: &str, argument: &str) -> Result<Vec<Frame>, String> {
        match command {
            "insert" => {
                for value in Self::read(argument, self.items.len())? {
                    self.push(value);
                    let last = self.items.len() - 1;
                    self.show(format!("把 {value} 放到末尾 [{last}]"), &[(last, Role::Best)]);
                    self.sift_up(last);
                }
            }
            "build" => {
                let values = Self::read(argument, 0)?;
                self.items.clear();
                values.into_iter().for_each(|v| self.push(v));
                self.show("按原顺序放好，从最后一个父节点开始下沉", &[]);
                for i in (0..self.items.len() / 2).rev() {
                    self.sift_down(i);
                }
            }
            "pop" => {
                let note = self.pop().map_or("堆是空的".to_string(), |top| format!("取出了 {top}"));
                self.show(note, &[]);
            }
            "sort" => {
                let mut out = Vec::new();
                while let Some(top) = self.pop() {
                    out.push(top);
                    self.show(format!("依次取出：{}", join(&out)), &[]);
                }
                self.show(if out.is_empty() { "堆是空的".to_string() } else { format!("取完了：{}", join(&out)) }, &[]);
            }
            _ => return Err(unknown()),
        }
        if !self.items.is_empty() {
            self.show(format!("堆顶是{} {}", if self.max { "最大的" } else { "最小的" }, self.value(0)), &[(0, Role::Done)]);
        }
        let rest = self.scene();
        Ok(self.film.finish(rest))
    }

    fn clear(&mut self) {
        *self = Self::new(self.max);
    }

    fn scene(&self) -> Scene {
        self.picture(&[])
    }

    fn summary(&self) -> String {
        format!("{} 个数", self.items.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heap_gives_its_values_in_order() {
        let mut rng = algo_steps::Rng::new(3);
        for max in [true, false] {
            for command in ["insert", "build"] {
                let mut values: Vec<i32> = (0..31).map(|_| rng.below(40) as i32).collect();
                let mut heap = Heap::new(max);
                heap.run(command, &join(&values)).unwrap();
                assert!((1..31).all(|i| !heap.before(i, (i - 1) / 2)));
                values.sort_unstable();
                if max {
                    values.reverse();
                }
                assert_eq!(heap.run("sort", "").unwrap().last().unwrap().note, format!("取完了：{}", join(&values)));
            }
        }
    }
}
