//! 2-3 trees, B trees and B+ trees: pages with several keys, split when they are too full and refilled from their
//! neighbors when they are too empty.

use crate::film::{Film, join, unknown};
use crate::layout::tidy;
use crate::{Command, Demo, Structure};
use algo_steps::input::{number, numbers};
use algo_steps::scene::{Edge, Frame, Node, Scene};
use algo_steps::{Legend, Role};

const MAX_KEYS: usize = 63;
const KEY_WIDTH: f32 = 0.75;
/// Ids of keys start here, those of pages below.
const FIRST_KEY_ID: u32 = 1 << 20;

#[derive(Debug, Clone, Default)]
struct Page {
    id: u32,
    keys: Vec<i32>,
    /// Empty for a leaf, else one more than the keys.
    children: Vec<usize>,
}

pub struct MultiwayTree {
    /// The most children of a page.
    order: usize,
    /// Whether all keys are in the leaves, and the pages above only guide the way.
    plus: bool,
    pages: Vec<Page>,
    free: Vec<usize>,
    root: Option<usize>,
    next_id: u32,
    film: Film,
}

/// The pages from the root to one of them, with the child taken from each page above.
type Way = Vec<(usize, usize)>;

const COMMANDS: &[Command] = &[
    Command::new("insert", "插入", "一个或多个整数，用空格分隔"),
    Command::new("delete", "删除", "一个或多个整数"),
    Command::new("find", "查找", "一个整数"),
    Command::new("inorder", "顺序遍历", ""),
];
const PLUS_COMMANDS: &[Command] = &[COMMANDS[0], COMMANDS[1], COMMANDS[2], Command::new("range", "范围查询", "两个整数：下限 上限"), COMMANDS[3]];

const LEGEND: Legend = &[
    (Role::Active, "正在访问的节点"),
    (Role::Best, "刚写入或移动的键"),
    (Role::Pivot, "太满或太空的节点"),
    (Role::Other, "参与借用或合并的兄弟"),
    (Role::Fail, "要删除的键"),
    (Role::Done, "找到或已输出"),
];

impl MultiwayTree {
    pub fn new(order: usize, plus: bool) -> Self {
        Self { order, plus, pages: Vec::new(), free: Vec::new(), root: None, next_id: 1, film: Film::default() }
    }

    fn is_leaf(&self, page: usize) -> bool {
        self.pages[page].children.is_empty()
    }

    fn least_keys(&self, leaf: bool) -> usize {
        if self.plus && leaf { self.order / 2 } else { self.order.div_ceil(2) - 1 }
    }

    fn add_page(&mut self, keys: Vec<i32>, children: Vec<usize>) -> usize {
        let page = Page { id: self.next_id, keys, children };
        self.next_id += 1;
        match self.free.pop() {
            Some(at) => {
                self.pages[at] = page;
                at
            }
            None => {
                self.pages.push(page);
                self.pages.len() - 1
            }
        }
    }

    fn leaves(&self) -> Vec<usize> {
        fn collect(tree: &MultiwayTree, page: usize, out: &mut Vec<usize>) {
            if tree.is_leaf(page) {
                out.push(page);
            }
            tree.pages[page].children.iter().for_each(|c| collect(tree, *c, out));
        }
        let mut leaves = Vec::new();
        self.root.iter().for_each(|r| collect(self, *r, &mut leaves));
        leaves
    }

    /// All keys in order; those that only guide the way are left out.
    fn keys(&self) -> Vec<i32> {
        fn collect(tree: &MultiwayTree, page: usize, out: &mut Vec<i32>) {
            let Page { keys, children, .. } = &tree.pages[page];
            for (i, child) in children.iter().enumerate() {
                collect(tree, *child, out);
                out.extend(keys.get(i).filter(|_| !tree.plus));
            }
            if children.is_empty() {
                out.extend(keys);
            }
        }
        let mut keys = Vec::new();
        self.root.iter().for_each(|r| collect(self, *r, &mut keys));
        keys
    }

    fn width(&self, page: usize) -> f32 {
        self.pages[page].keys.len().max(1) as f32 * KEY_WIDTH
    }

    /// `pages` highlights whole pages, `keys` single keys wherever they are.
    fn picture(&self, pages: &[(usize, Role)], keys: &[(i32, Role)]) -> Scene {
        let mut scene = Scene::default();
        let Some(root) = self.root else { return scene };
        let children = |p: usize| self.pages[p].children.iter().map(|c| Some(*c)).collect();
        for (p, [x, y]) in tidy(root, &children, &|p| self.width(p)) {
            let page = &self.pages[p];
            let role = pages.iter().rev().find(|(q, _)| *q == p).map_or(Role::Plain, |m| m.1);
            let width = self.width(p);
            scene.nodes.push(Node::boxed(page.id, [x, y], width, "", role));
            for (i, key) in page.keys.iter().enumerate() {
                let guide = self.plus && !page.children.is_empty();
                let id = FIRST_KEY_ID + ((key + 1000) as u32) * 2 + u32::from(guide);
                let role = keys.iter().rev().find(|(k, _)| k == key).map_or(Role::Plain, |m| m.1);
                let left = x - width / 2. + KEY_WIDTH / 2.;
                scene.nodes.push(Node::cell(id, [left + i as f32 * KEY_WIDTH, y], KEY_WIDTH, key.to_string(), role));
            }
            let gap = |i: usize| i as f32 * KEY_WIDTH - width / 2.;
            scene.edges.extend(page.children.iter().enumerate().map(|(i, c)| Edge::new(page.id, self.pages[*c].id).offset(gap(i))));
        }
        if self.plus {
            for pair in self.leaves().windows(2) {
                scene.edges.push(Edge::new(self.pages[pair[0]].id, self.pages[pair[1]].id).arrow().dashed());
            }
        }
        scene
    }

    fn show(&mut self, note: impl Into<String>, pages: &[(usize, Role)], keys: &[(i32, Role)]) {
        let scene = self.picture(pages, keys);
        self.film.add(scene, note);
    }

    /// Goes down to the page that has the key, or to the leaf it belongs in.
    fn descend(&mut self, key: i32) -> Option<(Way, bool)> {
        let mut page = self.root?;
        let mut way = Vec::new();
        loop {
            let leaf = self.is_leaf(page);
            let here = &self.pages[page].keys;
            let found = here.contains(&key) && (leaf || !self.plus);
            // A key equal to a guide is right of it.
            let next = here.partition_point(|k| if self.plus && !leaf { *k <= key } else { *k < key });
            let list = join(here);
            way.push((page, next));
            if found {
                self.show(format!("在节点 [{list}] 里找到 {key}"), &[(page, Role::Active)], &[(key, Role::Done)]);
                return Some((way, true));
            }
            if leaf {
                self.show(format!("到了叶子 [{list}]，没有 {key}"), &[(page, Role::Active)], &[]);
                return Some((way, false));
            }
            self.show(format!("节点 [{list}]：{key} 走第 {} 个孩子", next + 1), &[(page, Role::Active)], &[]);
            page = self.pages[page].children[next];
        }
    }

    fn insert(&mut self, key: i32) {
        let Some((mut way, found)) = self.descend(key) else {
            self.root = Some(self.add_page(vec![key], Vec::new()));
            self.show(format!("树是空的，{key} 放进新的根"), &[], &[(key, Role::Best)]);
            return;
        };
        if found {
            self.show(format!("{key} 已经在树里，不重复插入"), &[], &[(key, Role::Done)]);
            return;
        }
        let Some((leaf, at)) = way.pop() else { return };
        self.pages[leaf].keys.insert(at, key);
        self.show(format!("把 {key} 放进叶子"), &[(leaf, Role::Active)], &[(key, Role::Best)]);
        let mut page = leaf;
        while self.pages[page].keys.len() >= self.order {
            let most = self.order - 1;
            self.show(format!("节点里有 {} 个键，最多 {most} 个：要分裂", most + 1), &[(page, Role::Pivot)], &[]);
            let (middle, right) = self.split(page);
            match way.pop() {
                Some((parent, at)) => {
                    self.pages[parent].keys.insert(at, middle);
                    self.pages[parent].children.insert(at + 1, right);
                    self.show(format!("分裂，{middle} 上移到父节点"), &[(page, Role::Active), (right, Role::Active)], &[(middle, Role::Best)]);
                    page = parent;
                }
                None => {
                    let root = self.add_page(vec![middle], vec![page, right]);
                    self.root = Some(root);
                    self.show(format!("根分裂，{middle} 成为新的根，树长高一层"), &[(page, Role::Active), (right, Role::Active)], &[(middle, Role::Best)]);
                }
            }
        }
    }

    /// Cuts a page in two. Returns the key between them and the new right page.
    fn split(&mut self, page: usize) -> (i32, usize) {
        let half = self.pages[page].keys.len() / 2;
        let leaf = self.is_leaf(page);
        let mut keys = self.pages[page].keys.split_off(half);
        // In a B+ tree the leaf keeps its key, only a copy goes up.
        let middle = if leaf && self.plus { keys[0] } else { keys.remove(0) };
        let children = if leaf { Vec::new() } else { self.pages[page].children.split_off(half + 1) };
        (middle, self.add_page(keys, children))
    }

    fn delete(&mut self, key: i32) {
        let Some((mut way, found)) = self.descend(key) else {
            self.show(format!("树是空的，没有 {key}"), &[], &[]);
            return;
        };
        if !found {
            self.show(format!("{key} 不在树里"), &[], &[]);
            return;
        }
        let Some((holder, at)) = way.last().copied() else { return };
        let leaf = if self.is_leaf(holder) {
            holder
        } else {
            // The largest key left of it takes its place, and is removed from its leaf instead.
            let mut page = self.pages[holder].children[at];
            loop {
                way.push((page, self.pages[page].keys.len()));
                match self.pages[page].children.last() {
                    Some(last) => page = *last,
                    None => break,
                }
            }
            let last = self.pages[page].keys.last().copied().unwrap_or(key);
            self.show(format!("{key} 在内部节点，用左边最大的 {last} 顶替"), &[(holder, Role::Active)], &[(key, Role::Fail), (last, Role::Best)]);
            self.pages[holder].keys[at] = last;
            page
        };
        if leaf == holder {
            self.show(format!("从叶子删除 {key}"), &[(leaf, Role::Active)], &[(key, Role::Fail)]);
            self.pages[leaf].keys.retain(|k| *k != key);
        } else {
            self.pages[leaf].keys.pop();
        }
        self.show(format!("{key} 已删除"), &[(leaf, Role::Active)], &[]);
        way.pop();
        self.refill(leaf, way);
        if self.plus {
            self.renew_guide(key);
        }
    }

    /// Fills up a page that has too few keys, then those above it.
    fn refill(&mut self, mut page: usize, mut way: Way) {
        while let Some((parent, at)) = way.pop() {
            let leaf = self.is_leaf(page);
            let least = self.least_keys(leaf);
            if self.pages[page].keys.len() >= least {
                return;
            }
            let left = at.checked_sub(1).map(|i| self.pages[parent].children[i]);
            let right = self.pages[parent].children.get(at + 1).copied();
            self.show(format!("节点只剩 {} 个键，至少要 {least} 个", self.pages[page].keys.len()), &[(page, Role::Pivot)], &[]);
            let can_lend = |p: &usize| self.pages[*p].keys.len() > least;
            if let Some(left) = left.filter(can_lend) {
                self.borrow_left(parent, at, left, page);
                return;
            }
            if let Some(right) = right.filter(can_lend) {
                self.borrow_right(parent, at, page, right);
                return;
            }
            match (left, right) {
                (Some(left), _) => self.merge(parent, at - 1, left, page),
                (None, Some(right)) => self.merge(parent, at, page, right),
                (None, None) => return,
            }
            page = parent;
        }
        if self.pages[page].keys.is_empty() {
            self.free.push(page);
            self.root = self.pages[page].children.first().copied();
            let note = if self.root.is_some() { "根空了，唯一的孩子成为新的根，树矮了一层" } else { "树空了" };
            self.show(note, &[], &[]);
        }
    }

    fn borrow_left(&mut self, parent: usize, at: usize, left: usize, page: usize) {
        let Some(last) = self.pages[left].keys.pop() else { return };
        let guide = self.pages[parent].keys[at - 1];
        let into = if self.plus && self.is_leaf(page) { last } else { guide };
        self.pages[page].keys.insert(0, into);
        self.pages[parent].keys[at - 1] = last;
        if let Some(child) = self.pages[left].children.pop() {
            self.pages[page].children.insert(0, child);
        }
        self.show(format!("向左兄弟借：{last} 上去，{into} 下来"), &[(page, Role::Active), (left, Role::Other)], &[(last, Role::Best), (into, Role::Best)]);
    }

    fn borrow_right(&mut self, parent: usize, at: usize, page: usize, right: usize) {
        let first = self.pages[right].keys.remove(0);
        let guide = self.pages[parent].keys[at];
        let leaf = self.is_leaf(page);
        let into = if self.plus && leaf { first } else { guide };
        self.pages[page].keys.push(into);
        let up = if self.plus && leaf { self.pages[right].keys[0] } else { first };
        self.pages[parent].keys[at] = up;
        if !leaf {
            let child = self.pages[right].children.remove(0);
            self.pages[page].children.push(child);
        }
        self.show(format!("向右兄弟借：{up} 上去，{into} 下来"), &[(page, Role::Active), (right, Role::Other)], &[(up, Role::Best), (into, Role::Best)]);
    }

    /// Joins two neighbors; the key between them comes down, or goes away above the leaves of a B+ tree.
    fn merge(&mut self, parent: usize, at: usize, left: usize, right: usize) {
        self.show("兄弟也借不出来，两个节点合并", &[(left, Role::Other), (right, Role::Other)], &[]);
        let guide = self.pages[parent].keys.remove(at);
        self.pages[parent].children.remove(at + 1);
        let Page { keys, children, .. } = std::mem::take(&mut self.pages[right]);
        let page = &mut self.pages[left];
        if !(self.plus && page.children.is_empty()) {
            page.keys.push(guide);
        }
        page.keys.extend(keys);
        page.children.extend(children);
        self.free.push(right);
        self.show(format!("合并完成，{guide} 从父节点拿走"), &[(left, Role::Active)], &[]);
    }

    /// A guide that names a deleted key still works, but would be confusing to see.
    fn renew_guide(&mut self, key: i32) {
        let holder = (0..self.pages.len()).find(|p| !self.free.contains(p) && !self.is_leaf(*p) && self.pages[*p].keys.contains(&key));
        let Some(page) = holder else { return };
        let at = self.pages[page].keys.partition_point(|k| *k < key);
        let mut leaf = self.pages[page].children[at + 1];
        while let Some(first) = self.pages[leaf].children.first() {
            leaf = *first;
        }
        let new = self.pages[leaf].keys[0];
        self.pages[page].keys[at] = new;
        self.show(format!("上层的分隔键 {key} 换成右边最小的 {new}"), &[(page, Role::Active)], &[(new, Role::Best)]);
    }

    fn range(&mut self, low: i32, high: i32) {
        let Some((way, _)) = self.descend(low) else {
            self.show("树是空的", &[], &[]);
            return;
        };
        let leaves = self.leaves();
        let start = way.last().and_then(|(page, _)| leaves.iter().position(|l| l == page)).unwrap_or(0);
        let mut found: Vec<i32> = Vec::new();
        for leaf in &leaves[start..] {
            let keys = &self.pages[*leaf].keys;
            let beyond = keys.last().is_some_and(|k| *k > high);
            found.extend(keys.iter().filter(|k| (low..=high).contains(*k)));
            let marks: Vec<(i32, Role)> = found.iter().map(|k| (*k, Role::Done)).collect();
            self.show(format!("沿叶子链表收集：{}", join(&found)), &[(*leaf, Role::Active)], &marks);
            if beyond {
                break;
            }
        }
        self.show(format!("{low}–{high} 之间有 {} 个：{}", found.len(), join(&found)), &[], &found.iter().map(|k| (*k, Role::Done)).collect::<Vec<_>>());
    }

    #[cfg(test)]
    fn check(&self) {
        fn depth(tree: &MultiwayTree, page: usize, low: Option<i32>, high: Option<i32>) -> usize {
            let Page { keys, children, .. } = &tree.pages[page];
            assert!(keys.is_sorted_by(|a, b| a < b) && keys.len() < tree.order && !tree.free.contains(&page));
            assert!(Some(page) == tree.root || keys.len() >= tree.least_keys(children.is_empty()), "{keys:?}");
            assert!(keys.iter().all(|k| low.is_none_or(|l| if tree.plus { *k >= l } else { *k > l }) && high.is_none_or(|h| *k < h)), "{keys:?} not in {low:?}..{high:?}");
            if children.is_empty() {
                return 1;
            }
            assert_eq!(children.len(), keys.len() + 1);
            let depths: Vec<usize> = children.iter().enumerate().map(|(i, c)| depth(tree, *c, if i == 0 { low } else { Some(keys[i - 1]) }, keys.get(i).copied().or(high))).collect();
            assert!(depths.windows(2).all(|d| d[0] == d[1]));
            depths[0] + 1
        }
        self.root.iter().for_each(|r| { depth(self, *r, None, None); });
    }
}

impl Structure for MultiwayTree {
    fn legend(&self) -> Legend {
        LEGEND
    }

    fn commands(&self) -> &'static [Command] {
        if self.plus { PLUS_COMMANDS } else { COMMANDS }
    }

    fn demos(&self) -> &'static [Demo] {
        const EXAMPLE: Demo = Demo::new("示例", &[("insert", "50 30 70 20 40 60 80 35 45 65")]);
        const RISING: Demo = Demo::new("有序插入仍然平衡", &[("insert", "1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17")]);
        match (self.order, self.plus) {
            (3, false) => const { &[EXAMPLE, RISING, Demo::new("向兄弟借与合并", &[("insert", "50 30 70 20 40 60 80 90"), ("delete", "60 80 20")])] },
            (_, false) => const { &[EXAMPLE, RISING, Demo::new("向兄弟借与合并", &[("insert", "10 20 30 40 50 60 70 80 90"), ("delete", "10 20 30")])] },
            _ => const { &[EXAMPLE, RISING, Demo::new("范围查询", &[("insert", "5 10 15 20 25 30 35 40"), ("range", "12 32")]), Demo::new("删除与合并", &[("insert", "5 10 15 20 25 30 35"), ("delete", "15 20 25")])] },
        }
    }

    fn run(&mut self, command: &str, argument: &str) -> Result<Vec<Frame>, String> {
        match command {
            "insert" => {
                let keys = numbers(argument, "插入", 1..=MAX_KEYS, -999..=9999)?;
                let now = self.keys().len();
                if now + keys.len() > MAX_KEYS {
                    return Err(format!("最多放 {MAX_KEYS} 个数，现在有 {now} 个"));
                }
                keys.into_iter().for_each(|k| self.insert(k));
            }
            "delete" => numbers(argument, "删除", 1..=MAX_KEYS, -999..=9999)?.into_iter().for_each(|k| self.delete(k)),
            "find" => {
                let key = number(argument, "查找", -999..=9999)?;
                if !self.descend(key).is_some_and(|(_, found)| found) {
                    self.show(format!("{key} 不在树里"), &[], &[]);
                }
            }
            "range" if self.plus => {
                let bounds = numbers(argument, "范围", 2..=2, -999..=9999)?;
                if bounds[0] > bounds[1] {
                    return Err("范围：下限不能大于上限".to_string());
                }
                self.range(bounds[0], bounds[1]);
            }
            "inorder" => {
                let keys = self.keys();
                for i in 0..keys.len() {
                    let mut marks: Vec<(i32, Role)> = keys[..i].iter().map(|k| (*k, Role::Done)).collect();
                    marks.push((keys[i], Role::Best));
                    self.show(format!("输出：{}", join(&keys[..=i])), &[], &marks);
                }
                if keys.is_empty() {
                    self.show("树是空的", &[], &[]);
                }
            }
            _ => return Err(unknown()),
        }
        let rest = self.scene();
        Ok(self.film.finish(rest))
    }

    fn clear(&mut self) {
        *self = Self::new(self.order, self.plus);
    }

    fn scene(&self) -> Scene {
        self.picture(&[], &[])
    }

    fn summary(&self) -> String {
        let mut height = 0;
        let mut page = self.root;
        while let Some(p) = page {
            height += 1;
            page = self.pages[p].children.first().copied();
        }
        format!("{} 个键，{} 个节点，高 {height}", self.keys().len(), self.pages.len() - self.free.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use algo_steps::Rng;
    use std::collections::BTreeSet;

    #[test]
    fn trees_agree_with_a_set_and_keep_their_rules() {
        for (order, plus) in [(3, false), (4, false), (5, false), (3, true), (4, true), (5, true)] {
            for seed in 0..12 {
                let mut rng = Rng::new(seed);
                let mut tree = MultiwayTree::new(order, plus);
                let mut set = BTreeSet::new();
                for _ in 0..300 {
                    let key = rng.below(80) as i32;
                    let grow = set.len() < 5 || (set.len() < 55 && rng.below(2) == 0);
                    tree.run(if grow { "insert" } else { "delete" }, &key.to_string()).unwrap();
                    if grow {
                        set.insert(key);
                    } else {
                        set.remove(&key);
                    }
                    tree.check();
                    assert_eq!(tree.keys(), set.iter().copied().collect::<Vec<_>>(), "order {order} plus {plus}");
                    let probe = rng.below(80) as i32;
                    assert_eq!(tree.descend(probe).is_some_and(|(_, found)| found), set.contains(&probe));
                    tree.film = Film::default();
                }
            }
        }
    }

    #[test]
    fn a_range_is_read_from_the_leaves() {
        let mut tree = MultiwayTree::new(3, true);
        tree.run("insert", "5 10 15 20 25 30 35 40").unwrap();
        let note = |tree: &mut MultiwayTree, range| tree.run("range", range).unwrap().last().unwrap().note.clone();
        assert_eq!(note(&mut tree, "12 32"), "12–32 之间有 4 个：15 20 25 30");
        assert_eq!(note(&mut tree, "41 50"), "41–50 之间有 0 个：");
        assert!(tree.run("range", "9 1").is_err());
    }
}
