//! A skip list: a sorted list with express lanes above it.

use crate::film::{Film, unknown};
use crate::{Command, Demo, Structure};
use algo_steps::input::{number, numbers};
use algo_steps::scene::{Edge, Frame, Node, Scene};
use algo_steps::{Legend, Rng, Role};

const MAX_KEYS: usize = 24;
const LEVELS: usize = 5;
/// Of the column at the start; keys have their own.
const HEAD: u32 = 0;

#[derive(Debug, Clone, Copy)]
struct Tower {
    id: u32,
    key: i32,
    height: usize,
}

pub struct SkipList {
    /// In order of their keys.
    towers: Vec<Tower>,
    next_id: u32,
    film: Film,
    rng: Rng,
}

/// A place on the way: a column (0 is the head) and a level (0 is the bottom).
type Place = (usize, usize);

impl SkipList {
    pub fn new() -> Self {
        Self { towers: Vec::new(), next_id: HEAD + 1, film: Film::default(), rng: Rng::new(5) }
    }

    fn top(&self) -> usize {
        self.towers.iter().map(|t| t.height).max().unwrap_or(1)
    }

    fn picture(&self, marks: &[(Place, Role)]) -> Scene {
        let mut scene = Scene::default();
        let top = self.top();
        let node_id = |id: u32, level: usize| id * LEVELS as u32 + level as u32;
        let role = |place: Place| marks.iter().rev().find(|(p, _)| *p == place).map_or(Role::Plain, |m| m.1);
        let at = |column: usize, level: usize| [column as f32 * 1.3, -(level as f32)];
        for level in 0..top {
            let mark = role((0, level));
            scene.nodes.push(Node::boxed(node_id(HEAD, level), at(0, level), 0.9, format!("L{level}"), if mark == Role::Plain { Role::Faint } else { mark }));
            let mut before = node_id(HEAD, level);
            for (i, tower) in self.towers.iter().enumerate().filter(|(_, t)| t.height > level) {
                let id = node_id(tower.id, level);
                scene.nodes.push(Node::boxed(id, at(i + 1, level), 0.9, tower.key.to_string(), role((i + 1, level))));
                scene.edges.push(Edge::new(before, id).arrow());
                before = id;
            }
        }
        scene
    }

    fn show(&mut self, note: impl Into<String>, marks: &[(Place, Role)]) {
        let scene = self.picture(marks);
        self.film.add(scene, note);
    }

    /// Walks right and down. Returns the index of the first tower that is not smaller.
    fn descend(&mut self, key: i32) -> usize {
        let mut column = 0;
        let mut path: Vec<(Place, Role)> = Vec::new();
        for level in (0..self.top()).rev() {
            loop {
                path.push(((column, level), Role::Path));
                let next = self.towers[column..].iter().position(|t| t.height > level).map(|i| column + i + 1);
                let mut marks = path.clone();
                marks.push(((column, level), Role::Active));
                let Some(next) = next else {
                    self.show(format!("第 {level} 层右边没有了，下一层"), &marks);
                    break;
                };
                marks.push(((next, level), Role::Other));
                let right = self.towers[next - 1].key;
                if right >= key {
                    self.show(format!("第 {level} 层右边是 {right}，不小于 {key}，下一层"), &marks);
                    break;
                }
                self.show(format!("第 {level} 层右边是 {right} < {key}，往右"), &marks);
                column = next;
            }
        }
        column
    }

    fn holds(&self, at: usize, key: i32) -> bool {
        self.towers.get(at).is_some_and(|t| t.key == key)
    }

    fn column(&self, at: usize, role: Role) -> Vec<(Place, Role)> {
        (0..self.towers[at].height).map(|level| ((at + 1, level), role)).collect()
    }

    fn insert(&mut self, key: i32) {
        let at = self.descend(key);
        if self.holds(at, key) {
            let marks = self.column(at, Role::Done);
            self.show(format!("{key} 已经在表里，不重复插入"), &marks);
            return;
        }
        let mut height = 1;
        while height < LEVELS && self.rng.below(2) == 0 {
            height += 1;
        }
        self.towers.insert(at, Tower { id: self.next_id, key, height });
        self.next_id += 1;
        let marks = self.column(at, Role::Best);
        self.show(format!("抛硬币得到高度 {height}，把 {key} 接进下面 {height} 层"), &marks);
    }

    fn delete(&mut self, key: i32) {
        let at = self.descend(key);
        if !self.holds(at, key) {
            self.show(format!("{key} 不在表里"), &[]);
            return;
        }
        let marks = self.column(at, Role::Fail);
        self.show(format!("在每一层让前面的节点跳过 {key}"), &marks);
        self.towers.remove(at);
        self.show(format!("{key} 已删除"), &[]);
    }
}

impl Structure for SkipList {
    fn legend(&self) -> Legend {
        &[(Role::Active, "当前位置"), (Role::Other, "右边的节点"), (Role::Path, "走过的路"), (Role::Best, "刚插入"), (Role::Fail, "要删除"), (Role::Done, "找到"), (Role::Faint, "每层的头")]
    }

    fn commands(&self) -> &'static [Command] {
        const { &[Command::new("insert", "插入", "一个或多个整数，用空格分隔"), Command::new("delete", "删除", "一个或多个整数"), Command::new("find", "查找", "一个整数")] }
    }

    fn demos(&self) -> &'static [Demo] {
        const { &[
            Demo::new("示例", &[("insert", "30 10 50 20 70 40 60 90 80 35 55 25")]),
            Demo::new("查找会跳过很多节点", &[("insert", "5 10 15 20 25 30 35 40 45 50 55 60 65 70"), ("find", "65")]),
        ] }
    }

    fn run(&mut self, command: &str, argument: &str) -> Result<Vec<Frame>, String> {
        match command {
            "insert" => {
                let keys = numbers(argument, "插入", 1..=MAX_KEYS, -999..=9999)?;
                if self.towers.len() + keys.len() > MAX_KEYS {
                    return Err(format!("最多放 {MAX_KEYS} 个数，现在有 {} 个", self.towers.len()));
                }
                keys.into_iter().for_each(|k| self.insert(k));
            }
            "delete" => numbers(argument, "删除", 1..=MAX_KEYS, -999..=9999)?.into_iter().for_each(|k| self.delete(k)),
            "find" => {
                let key = number(argument, "查找", -999..=9999)?;
                let at = self.descend(key);
                if self.holds(at, key) {
                    let marks = self.column(at, Role::Done);
                    self.show(format!("找到 {key}"), &marks);
                } else {
                    self.show(format!("到底层了，{key} 不在表里"), &[]);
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
        format!("{} 个数，{} 层", self.towers.len(), self.top())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn a_skip_list_agrees_with_a_set() {
        let mut rng = Rng::new(1);
        let mut list = SkipList::new();
        let mut set = BTreeSet::new();
        for _ in 0..600 {
            let key = rng.below(40) as i32;
            let grow = set.len() < 3 || (set.len() < 20 && rng.below(2) == 0);
            list.run(if grow { "insert" } else { "delete" }, &key.to_string()).unwrap();
            if grow {
                set.insert(key);
            } else {
                set.remove(&key);
            }
            assert_eq!(list.towers.iter().map(|t| t.key).collect::<Vec<_>>(), set.iter().copied().collect::<Vec<_>>());
        }
    }
}
