//! A prefix tree of words.

use crate::film::{Film, unknown};
use crate::layout::tidy;
use crate::{Command, Demo, Structure};
use algo_steps::input::words;
use algo_steps::scene::{Edge, Frame, Node, Scene};
use algo_steps::{Legend, Role};
use std::collections::BTreeMap;

const MAX_NODES: usize = 90;
const MAX_WORDS: usize = 20;
const MAX_LENGTH: usize = 12;

#[derive(Default)]
struct Letter {
    letter: char,
    is_end: bool,
    parent: usize,
    children: BTreeMap<char, usize>,
}

pub struct Trie {
    /// The root is at 0. Removed ones stay empty until the next clear; ids are never used twice.
    nodes: Vec<Letter>,
    film: Film,
}

impl Trie {
    pub fn new() -> Self {
        Self { nodes: vec![Letter::default()], film: Film::default() }
    }

    fn picture(&self, marks: &[(usize, Role)]) -> Scene {
        let mut scene = Scene::default();
        for (n, at) in tidy(0, &|n| self.nodes[n].children.values().map(|c| Some(*c)).collect(), &|_| 0.8) {
            let node = &self.nodes[n];
            let mark = marks.iter().rev().find(|(m, _)| *m == n).map(|m| m.1);
            let text = if n == 0 { "根".to_string() } else { node.letter.to_string() };
            let picture = Node::circle(n as u32, at, text, mark.unwrap_or(if node.is_end { Role::Done } else { Role::Plain }));
            scene.nodes.push(picture.tagged(if node.is_end { "词" } else { "" }));
            scene.edges.extend(node.children.values().map(|c| Edge::new(n as u32, *c as u32)));
        }
        scene
    }

    fn show(&mut self, note: impl Into<String>, marks: &[(usize, Role)]) {
        let scene = self.picture(marks);
        self.film.add(scene, note);
    }

    fn path(&self, mut node: usize) -> Vec<(usize, Role)> {
        let mut path = vec![(node, Role::Active)];
        while node != 0 {
            node = self.nodes[node].parent;
            path.insert(0, (node, Role::Path));
        }
        path
    }

    /// The node of the last letter, if the whole text is in the tree.
    fn follow(&mut self, text: &str) -> Option<usize> {
        let mut node = 0;
        for c in text.chars() {
            let Some(next) = self.nodes[node].children.get(&c).copied() else {
                let path = self.path(node);
                self.show(format!("这里没有字母 “{c}”，“{text}”不在树里"), &path);
                return None;
            };
            node = next;
            let path = self.path(node);
            self.show(format!("沿 “{c}” 往下"), &path);
        }
        Some(node)
    }

    fn insert(&mut self, word: &str) {
        let mut node = 0;
        for c in word.chars() {
            if let Some(next) = self.nodes[node].children.get(&c).copied() {
                node = next;
                let path = self.path(node);
                self.show(format!("“{word}”：“{c}” 已有，共用"), &path);
                continue;
            }
            let new = self.nodes.len();
            self.nodes.push(Letter { letter: c, parent: node, ..Letter::default() });
            self.nodes[node].children.insert(c, new);
            node = new;
            let mut path = self.path(node);
            path.push((node, Role::Best));
            self.show(format!("“{word}”：新建 “{c}”"), &path);
        }
        let again = self.nodes[node].is_end;
        self.nodes[node].is_end = true;
        let path = self.path(node);
        self.show(if again { format!("“{word}”已经在树里") } else { format!("标记“{word}”到此结束") }, &path);
    }

    fn delete(&mut self, word: &str) {
        let Some(mut node) = self.follow(word) else { return };
        if !self.nodes[node].is_end {
            self.show(format!("“{word}”只是前缀，不是词"), &[(node, Role::Fail)]);
            return;
        }
        self.nodes[node].is_end = false;
        self.show(format!("去掉“{word}”的结束标记"), &[(node, Role::Fail)]);
        while node != 0 && self.nodes[node].children.is_empty() && !self.nodes[node].is_end {
            let (parent, letter) = (self.nodes[node].parent, self.nodes[node].letter);
            self.show(format!("“{letter}” 不再属于任何词，删掉"), &[(node, Role::Fail)]);
            self.nodes[parent].children.remove(&letter);
            node = parent;
        }
        self.show(format!("“{word}”已删除"), &[]);
    }

    fn collect(&self, node: usize, prefix: &mut String, out: &mut Vec<String>, below: &mut Vec<(usize, Role)>) {
        below.push((node, Role::Best));
        if self.nodes[node].is_end {
            out.push(prefix.clone());
        }
        for (c, child) in &self.nodes[node].children {
            prefix.push(*c);
            self.collect(*child, prefix, out, below);
            prefix.pop();
        }
    }

    fn used(&self) -> usize {
        1 + self.nodes.iter().map(|n| n.children.len()).sum::<usize>()
    }
}

impl Structure for Trie {
    fn legend(&self) -> Legend {
        &[(Role::Active, "当前字母"), (Role::Path, "走过的前缀"), (Role::Best, "新建或匹配的部分"), (Role::Done, "一个词的结尾"), (Role::Fail, "要删除")]
    }

    fn commands(&self) -> &'static [Command] {
        const { &[
            Command::new("insert", "插入", "一个或多个词，用空格分隔"),
            Command::new("find", "查找", "一个词"),
            Command::new("prefix", "前缀查询", "一个前缀：列出以它开头的词"),
            Command::new("delete", "删除", "一个或多个词"),
        ] }
    }

    fn demos(&self) -> &'static [Demo] {
        const { &[
            Demo::new("示例", &[("insert", "car card care cat dog do dot")]),
            Demo::new("前缀查询", &[("insert", "team tea ten test text toast"), ("prefix", "te")]),
            Demo::new("删除不影响别的词", &[("insert", "car card care"), ("delete", "care car")]),
        ] }
    }

    fn run(&mut self, command: &str, argument: &str) -> Result<Vec<Frame>, String> {
        let one = |label: &str| words(argument, label, 1..=1, 1..=MAX_LENGTH).map(|w| w[0].clone());
        match command {
            "insert" => {
                let list = words(argument, "插入", 1..=MAX_WORDS, 1..=MAX_LENGTH)?;
                if self.used() + list.iter().map(|w| w.chars().count()).sum::<usize>() > MAX_NODES {
                    return Err(format!("字母太多，树里最多放 {MAX_NODES} 个节点"));
                }
                list.iter().for_each(|w| self.insert(w));
            }
            "delete" => words(argument, "删除", 1..=MAX_WORDS, 1..=MAX_LENGTH)?.iter().for_each(|w| self.delete(w)),
            "find" => {
                let word = one("查找")?;
                if let Some(node) = self.follow(&word) {
                    let found = self.nodes[node].is_end;
                    let note = if found { format!("找到词“{word}”") } else { format!("“{word}”只是前缀，没有结束标记") };
                    self.show(note, &[(node, if found { Role::Done } else { Role::Fail })]);
                }
            }
            "prefix" => {
                let prefix = one("前缀")?;
                if let Some(node) = self.follow(&prefix) {
                    let (mut found, mut below) = (Vec::new(), Vec::new());
                    self.collect(node, &mut prefix.clone(), &mut found, &mut below);
                    self.show(format!("以“{prefix}”开头的有 {} 个：{}", found.len(), found.join("、")), &below);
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
        let count = self.nodes.iter().filter(|n| n.is_end).count();
        format!("{count} 个词，{} 个节点", self.used())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefixes_are_listed_in_order_and_deleting_leaves_the_rest() {
        let mut trie = Trie::new();
        trie.run("insert", "car card care cat dog").unwrap();
        let last = |trie: &mut Trie, command, word| trie.run(command, word).unwrap().last().unwrap().note.clone();
        assert_eq!(last(&mut trie, "prefix", "car"), "以“car”开头的有 3 个：car、card、care");
        assert_eq!(trie.used(), 10);
        trie.run("delete", "care car dog").unwrap();
        assert_eq!(last(&mut trie, "prefix", "c"), "以“c”开头的有 2 个：card、cat");
        assert_eq!((last(&mut trie, "find", "car").contains("只是前缀"), trie.used()), (true, 6));
        assert!(last(&mut trie, "find", "dog").contains("不在树里"));
    }
}
