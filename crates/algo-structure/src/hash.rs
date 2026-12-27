//! Hash tables with chains and with open addressing.

use crate::film::{Film, unknown};
use crate::{Command, Demo, Structure};
use algo_steps::input::{number, numbers};
use algo_steps::scene::{Edge, Frame, Node, Scene};
use algo_steps::{Legend, Role};

const MAX_KEYS: usize = 30;
const COMMANDS: &[Command] = &[
    Command::new("insert", "插入", "一个或多个整数，用空格分隔"),
    Command::new("delete", "删除", "一个或多个整数"),
    Command::new("find", "查找", "一个整数"),
];
const LEGEND: Legend = &[
    (Role::Active, "正在检查"),
    (Role::Pivot, "哈希到的桶"),
    (Role::Best, "刚放入"),
    (Role::Fail, "要删除"),
    (Role::Done, "找到"),
    (Role::Faint, "空位或已删除的标记"),
];

fn slot(key: i32, size: usize) -> usize {
    key.rem_euclid(size as i32) as usize
}

/// Ids of the keys lie above those of the slots.
fn key_id(key: i32) -> u32 {
    (1 << 20) + (key + 1000) as u32
}

fn read(argument: &str, now: usize) -> Result<Vec<i32>, String> {
    let keys = numbers(argument, "插入", 1..=MAX_KEYS, -999..=9999)?;
    if now + keys.len() > MAX_KEYS { Err(format!("最多放 {MAX_KEYS} 个数，现在有 {now} 个")) } else { Ok(keys) }
}

pub struct Chained {
    buckets: Vec<Vec<i32>>,
    film: Film,
}

const CHAINED_SIZES: [usize; 3] = [7, 17, 37];

impl Chained {
    pub fn new() -> Self {
        Self { buckets: vec![Vec::new(); CHAINED_SIZES[0]], film: Film::default() }
    }

    fn len(&self) -> usize {
        self.buckets.iter().map(Vec::len).sum()
    }

    fn picture(&self, bucket: Option<usize>, keys: &[(i32, Role)]) -> Scene {
        let mut scene = Scene::default();
        // Side by side, so that a table with many buckets stays readable.
        let rows = self.buckets.len().min(10);
        for (i, chain) in self.buckets.iter().enumerate() {
            let (x, y) = ((i / rows) as f32 * 7.5, (i % rows) as f32);
            let role = if bucket == Some(i) { Role::Pivot } else if chain.is_empty() { Role::Faint } else { Role::Plain };
            scene.nodes.push(Node::boxed(i as u32, [x, y], 0.8, i.to_string(), role));
            let mut before = i as u32;
            for (k, key) in chain.iter().enumerate() {
                let role = keys.iter().rev().find(|(other, _)| other == key).map_or(Role::Plain, |m| m.1);
                scene.nodes.push(Node::boxed(key_id(*key), [x + 1.4 + k as f32 * 1.4, y], 1., key.to_string(), role));
                scene.edges.push(Edge::new(before, key_id(*key)).arrow());
                before = key_id(*key);
            }
        }
        scene
    }

    fn show(&mut self, note: impl Into<String>, bucket: Option<usize>, keys: &[(i32, Role)]) {
        let scene = self.picture(bucket, keys);
        self.film.add(scene, note);
    }

    fn find(&mut self, key: i32) -> (usize, Option<usize>) {
        let size = self.buckets.len();
        let b = slot(key, size);
        self.show(format!("{key} mod {size} = {b}，去第 {b} 个桶"), Some(b), &[]);
        for i in 0..self.buckets[b].len() {
            let here = self.buckets[b][i];
            if here == key {
                self.show(format!("链上第 {} 个就是 {key}", i + 1), Some(b), &[(key, Role::Done)]);
                return (b, Some(i));
            }
            self.show(format!("链上第 {} 个是 {here}，看下一个", i + 1), Some(b), &[(here, Role::Active)]);
        }
        (b, None)
    }

    fn insert(&mut self, key: i32) {
        let (b, found) = self.find(key);
        if found.is_some() {
            self.show(format!("{key} 已经在表里，不重复插入"), Some(b), &[(key, Role::Done)]);
            return;
        }
        self.buckets[b].push(key);
        self.show(format!("{key} 接到第 {b} 个桶的链尾"), Some(b), &[(key, Role::Best)]);
        let larger = CHAINED_SIZES.into_iter().find(|s| *s > self.buckets.len());
        if let Some(size) = larger.filter(|_| self.len() > self.buckets.len()) {
            let old = std::mem::replace(&mut self.buckets, vec![Vec::new(); size]);
            old.into_iter().flatten().for_each(|k| self.buckets[slot(k, size)].push(k));
            self.show(format!("平均每桶超过 1 个：扩到 {size} 个桶，所有数重新散列"), None, &[]);
        }
    }

    fn delete(&mut self, key: i32) {
        let (b, Some(at)) = self.find(key) else {
            self.show(format!("链走完了，{key} 不在表里"), None, &[]);
            return;
        };
        self.show(format!("从链上摘下 {key}"), Some(b), &[(key, Role::Fail)]);
        self.buckets[b].remove(at);
        self.show(format!("{key} 已删除"), Some(b), &[]);
    }
}

impl Structure for Chained {
    fn legend(&self) -> Legend {
        LEGEND
    }

    fn commands(&self) -> &'static [Command] {
        COMMANDS
    }

    fn demos(&self) -> &'static [Demo] {
        const { &[
            Demo::new("示例", &[("insert", "15 11 27 8 22 4")]),
            Demo::new("全部冲突在一个桶", &[("insert", "7 14 21 28 35"), ("find", "35")]),
            Demo::new("装满后扩容", &[("insert", "15 11 27 8 22 4 19 33")]),
        ] }
    }

    fn run(&mut self, command: &str, argument: &str) -> Result<Vec<Frame>, String> {
        match command {
            "insert" => read(argument, self.len())?.into_iter().for_each(|k| self.insert(k)),
            "delete" => numbers(argument, "删除", 1..=MAX_KEYS, -999..=9999)?.into_iter().for_each(|k| self.delete(k)),
            "find" => {
                let key = number(argument, "查找", -999..=9999)?;
                if self.find(key).1.is_none() {
                    self.show(format!("链走完了，{key} 不在表里"), None, &[]);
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
        self.picture(None, &[])
    }

    fn summary(&self) -> String {
        let longest = self.buckets.iter().map(Vec::len).max().unwrap_or(0);
        format!("{} 个数，{} 个桶，最长的链 {longest}", self.len(), self.buckets.len())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Slot {
    Free,
    /// Was used. A search has to go on behind it.
    Deleted,
    Key(i32),
}

pub struct Open {
    slots: Vec<Slot>,
    film: Film,
}

const OPEN_SIZES: [usize; 3] = [11, 23, 47];

impl Open {
    pub fn new() -> Self {
        Self { slots: vec![Slot::Free; OPEN_SIZES[0]], film: Film::default() }
    }

    fn len(&self) -> usize {
        self.slots.iter().filter(|s| matches!(s, Slot::Key(_))).count()
    }

    fn picture(&self, marks: &[(usize, Role)]) -> Scene {
        let mut scene = Scene::default();
        for (i, slot) in self.slots.iter().enumerate() {
            let at = [(i % 12) as f32 * 1.1, (i / 12) as f32 * 1.5];
            let mark = marks.iter().rev().find(|(j, _)| *j == i).map(|m| m.1);
            let (text, role) = match slot {
                Slot::Free => (String::new(), Role::Faint),
                Slot::Deleted => ("✕".to_string(), Role::Faint),
                Slot::Key(key) => (key.to_string(), Role::Plain),
            };
            scene.nodes.push(Node::boxed(i as u32, at, 1., text, mark.unwrap_or(role)).tagged(i.to_string()));
        }
        scene
    }

    fn show(&mut self, note: impl Into<String>, marks: &[(usize, Role)]) {
        let scene = self.picture(marks);
        self.film.add(scene, note);
    }

    /// Where the key is, or else the first place it could go to.
    fn probe(&mut self, key: i32) -> Result<usize, usize> {
        let size = self.slots.len();
        let start = slot(key, size);
        let mut room = None;
        for step in 0..size {
            let at = (start + step) % size;
            let marks = [(start, Role::Pivot), (at, Role::Active)];
            let place = if step == 0 { format!("{key} mod {size} = {at}：") } else { format!("往后一格到 [{at}]：") };
            match self.slots[at] {
                Slot::Key(k) if k == key => {
                    self.show(format!("{place}就是 {key}"), &[(at, Role::Done)]);
                    return Ok(at);
                }
                Slot::Key(k) => self.show(format!("{place}已被 {k} 占用"), &marks),
                Slot::Deleted => {
                    room = room.or(Some(at));
                    self.show(format!("{place}是删除标记，还要继续找"), &marks);
                }
                Slot::Free => {
                    self.show(format!("{place}是空位"), &marks);
                    return Err(room.unwrap_or(at));
                }
            }
        }
        Err(room.unwrap_or(start))
    }

    fn insert(&mut self, key: i32) {
        match self.probe(key) {
            Ok(at) => self.show(format!("{key} 已经在表里，不重复插入"), &[(at, Role::Done)]),
            Err(at) => {
                self.slots[at] = Slot::Key(key);
                self.show(format!("把 {key} 放在 [{at}]"), &[(at, Role::Best)]);
            }
        }
        let used = self.slots.iter().filter(|s| **s != Slot::Free).count();
        if used * 10 > self.slots.len() * 7 {
            let keys: Vec<i32> = self.slots.iter().filter_map(|s| if let Slot::Key(k) = s { Some(*k) } else { None }).collect();
            let size = OPEN_SIZES.into_iter().find(|s| keys.len() * 2 < *s).unwrap_or(OPEN_SIZES[2]);
            self.slots = vec![Slot::Free; size];
            for key in keys {
                let start = slot(key, size);
                if let Some(at) = (0..size).map(|i| (start + i) % size).find(|at| self.slots[*at] == Slot::Free) {
                    self.slots[at] = Slot::Key(key);
                }
            }
            self.show(format!("占用超过 70%：重建为 {size} 格，删除标记也清掉"), &[]);
        }
    }

    fn delete(&mut self, key: i32) {
        let Ok(at) = self.probe(key) else {
            self.show(format!("遇到空位，{key} 不在表里"), &[]);
            return;
        };
        self.show(format!("删除 [{at}] 的 {key}"), &[(at, Role::Fail)]);
        self.slots[at] = Slot::Deleted;
        self.show("留下标记，否则后面因冲突挪开的数会找不到", &[]);
    }
}

impl Structure for Open {
    fn legend(&self) -> Legend {
        LEGEND
    }

    fn commands(&self) -> &'static [Command] {
        COMMANDS
    }

    fn demos(&self) -> &'static [Demo] {
        const { &[
            Demo::new("示例", &[("insert", "15 26 8 22 37 4")]),
            Demo::new("删除后还能找到", &[("insert", "4 15 26 37"), ("delete", "15"), ("find", "37")]),
            Demo::new("装满后重建", &[("insert", "1 12 23 34 45 56 67 78")]),
        ] }
    }

    fn run(&mut self, command: &str, argument: &str) -> Result<Vec<Frame>, String> {
        match command {
            "insert" => read(argument, self.len())?.into_iter().for_each(|k| self.insert(k)),
            "delete" => numbers(argument, "删除", 1..=MAX_KEYS, -999..=9999)?.into_iter().for_each(|k| self.delete(k)),
            "find" => {
                let key = number(argument, "查找", -999..=9999)?;
                if self.probe(key).is_err() {
                    self.show(format!("遇到空位，{key} 不在表里"), &[]);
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
        format!("{} 个数，{} 格，占用 {}%", self.len(), self.slots.len(), self.len() * 100 / self.slots.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn tables_agree_with_a_set() {
        let mut rng = algo_steps::Rng::new(6);
        let (mut chained, mut open) = (Chained::new(), Open::new());
        let mut set = BTreeSet::new();
        for _ in 0..1500 {
            let key = rng.below(120) as i32 - 20;
            let grow = set.len() < 3 || (set.len() < 28 && rng.below(2) == 0);
            let command = if grow { "insert" } else { "delete" };
            chained.run(command, &key.to_string()).unwrap();
            open.run(command, &key.to_string()).unwrap();
            if grow {
                set.insert(key);
            } else {
                set.remove(&key);
            }
            let probe = rng.below(120) as i32 - 20;
            assert_eq!((chained.len(), open.len()), (set.len(), set.len()));
            assert_eq!((chained.find(probe).1.is_some(), open.probe(probe).is_ok()), (set.contains(&probe), set.contains(&probe)));
            (chained.film, open.film) = Default::default();
        }
    }
}
