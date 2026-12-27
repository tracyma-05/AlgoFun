//! Binary search trees. All kinds share finding, attaching and unlinking; they differ in how they balance.

use crate::film::{Film, join, unknown};
use crate::layout::tidy;
use crate::{Command, Demo, Structure};
use algo_steps::input::{number, numbers};
use algo_steps::scene::{Edge, Frame, Node, Scene};
use algo_steps::{Legend, Rng, Role};

const MAX_KEYS: usize = 63;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Plain,
    Avl,
    RedBlack,
    Splay,
    Treap,
}

/// Place 0 of the nodes: black, height 0, and never a real node.
const NIL: usize = 0;

#[derive(Debug, Clone, Copy, Default)]
struct Branch {
    id: u32,
    key: i32,
    /// Left and right.
    children: [usize; 2],
    parent: usize,
    height: i32,
    red: bool,
    priority: u32,
}

pub struct SearchTree {
    kind: Kind,
    nodes: Vec<Branch>,
    free: Vec<usize>,
    root: usize,
    next_id: u32,
    film: Film,
    rng: Rng,
}

const LEFT: usize = 0;
const RIGHT: usize = 1;

const COMMANDS: &[Command] = &[
    Command::new("insert", "插入", "一个或多个整数，用空格分隔"),
    Command::new("delete", "删除", "一个或多个整数"),
    Command::new("find", "查找", "一个整数"),
    Command::new("preorder", "先序遍历", ""),
    Command::new("inorder", "中序遍历", ""),
    Command::new("postorder", "后序遍历", ""),
    Command::new("levels", "层序遍历", ""),
];

const LEGEND: Legend = &[(Role::Active, "正在访问"), (Role::Best, "刚插入或顶替的节点"), (Role::Pivot, "失衡或旋转的节点"), (Role::Fail, "要删除的节点"), (Role::Done, "找到或已输出")];
const RED_BLACK: Legend = &[
    (Role::Red, "红色节点"),
    (Role::Black, "黑色节点"),
    (Role::Active, "外圈：正在访问"),
    (Role::Best, "外圈：刚插入或顶替的节点"),
    (Role::Pivot, "外圈：违反规则或旋转的节点"),
    (Role::Fail, "外圈：要删除的节点"),
    (Role::Done, "外圈：找到或已输出"),
];

impl SearchTree {
    pub fn new(kind: Kind) -> Self {
        Self { kind, nodes: vec![Branch::default()], free: Vec::new(), root: NIL, next_id: 1, film: Film::default(), rng: Rng::new(7) }
    }

    fn len(&self) -> usize {
        self.nodes.len() - 1 - self.free.len()
    }

    fn child(&self, node: usize, side: usize) -> usize {
        self.nodes[node].children[side]
    }

    fn side_of(&self, node: usize) -> usize {
        let parent = self.nodes[node].parent;
        if self.child(parent, RIGHT) == node { RIGHT } else { LEFT }
    }

    fn key(&self, node: usize) -> i32 {
        self.nodes[node].key
    }

    fn picture(&self, marks: &[(usize, Role)]) -> Scene {
        if self.root == NIL {
            return Scene::default();
        }
        let children = |n: usize| self.nodes[n].children.map(|c| (c != NIL).then_some(c)).to_vec();
        let mut scene = Scene::default();
        for (n, at) in tidy(self.root, &children, &|_| 0.8) {
            let node = &self.nodes[n];
            let mark = marks.iter().rev().find(|(m, _)| *m == n).map_or(Role::Plain, |m| m.1);
            let tag = match self.kind {
                Kind::Avl => (self.nodes[node.children[LEFT]].height - self.nodes[node.children[RIGHT]].height).to_string(),
                Kind::Treap => format!("p{}", node.priority),
                _ => String::new(),
            };
            let picture = if self.kind == Kind::RedBlack {
                Node::circle(node.id, at, node.key.to_string(), if node.red { Role::Red } else { Role::Black }).ringed(mark)
            } else {
                Node::circle(node.id, at, node.key.to_string(), mark)
            };
            scene.nodes.push(picture.tagged(tag));
            scene.edges.extend(node.children.into_iter().filter(|c| *c != NIL).map(|c| Edge::new(node.id, self.nodes[c].id)));
        }
        scene
    }

    fn show(&mut self, note: impl Into<String>, marks: &[(usize, Role)]) {
        let scene = self.picture(marks);
        self.film.add(scene, note);
    }

    fn update_height(&mut self, node: usize) {
        let [left, right] = self.nodes[node].children.map(|c| self.nodes[c].height);
        self.nodes[node].height = 1 + left.max(right);
    }

    fn set_child(&mut self, node: usize, side: usize, child: usize) {
        self.nodes[node].children[side] = child;
        if child != NIL {
            self.nodes[child].parent = node;
        }
    }

    /// Puts `new` where `old` hangs.
    fn replace(&mut self, old: usize, new: usize) {
        let parent = self.nodes[old].parent;
        if parent == NIL {
            self.root = new;
        } else {
            let side = self.side_of(old);
            self.nodes[parent].children[side] = new;
        }
        if new != NIL {
            self.nodes[new].parent = parent;
        }
    }

    /// Rotates a node over its parent.
    fn rotate_up(&mut self, node: usize) {
        let parent = self.nodes[node].parent;
        let side = self.side_of(node);
        let inner = self.child(node, 1 - side);
        self.replace(parent, node);
        self.set_child(parent, side, inner);
        self.set_child(node, 1 - side, parent);
        self.update_height(parent);
        self.update_height(node);
    }

    fn rotate_and_show(&mut self, node: usize, name: &str) {
        let parent = self.nodes[node].parent;
        let direction = if self.side_of(node) == LEFT { "右旋" } else { "左旋" };
        let (top, up) = (self.key(parent), self.key(node));
        self.rotate_up(node);
        self.show(format!("{name}对 {top} {direction}，{up} 上升"), &[(parent, Role::Pivot), (node, Role::Pivot)]);
    }

    /// The node with the key, or the last one on the way to where it would be.
    fn descend(&mut self, key: i32) -> Option<(usize, std::cmp::Ordering)> {
        let mut node = self.root;
        let mut last = None;
        while node != NIL {
            let order = key.cmp(&self.key(node));
            let here = self.key(node);
            let note = match order {
                std::cmp::Ordering::Less => format!("{key} < {here}，往左"),
                std::cmp::Ordering::Greater => format!("{key} > {here}，往右"),
                std::cmp::Ordering::Equal => format!("{key} = {here}，找到了"),
            };
            self.show(note, &[(node, if order.is_eq() { Role::Done } else { Role::Active })]);
            last = Some((node, order));
            node = match order {
                std::cmp::Ordering::Less => self.child(node, LEFT),
                std::cmp::Ordering::Greater => self.child(node, RIGHT),
                std::cmp::Ordering::Equal => break,
            };
        }
        last
    }

    fn insert(&mut self, key: i32) {
        let place = self.descend(key);
        if let Some((node, std::cmp::Ordering::Equal)) = place {
            self.show(format!("{key} 已经在树里，不重复插入"), &[(node, Role::Done)]);
            if self.kind == Kind::Splay {
                self.splay(node);
            }
            return;
        }
        let id = self.next_id;
        self.next_id += 1;
        let branch = Branch { id, key, height: 1, red: self.kind == Kind::RedBlack, priority: 1 + self.rng.below(99) as u32, ..Branch::default() };
        let node = self.free.pop().unwrap_or(self.nodes.len());
        if node == self.nodes.len() {
            self.nodes.push(branch);
        } else {
            self.nodes[node] = branch;
        }
        match place {
            None => {
                self.root = node;
                self.show(format!("树是空的，{key} 成为根"), &[(node, Role::Best)]);
            }
            Some((parent, order)) => {
                let side = if order.is_lt() { LEFT } else { RIGHT };
                self.set_child(parent, side, node);
                let side = if side == LEFT { "左" } else { "右" };
                self.show(format!("把 {key} 挂到 {} 的{side}边", self.key(parent)), &[(parent, Role::Active), (node, Role::Best)]);
            }
        }
        match self.kind {
            Kind::Plain => self.refresh_heights(node),
            Kind::Avl => self.rebalance(node),
            Kind::RedBlack => {
                self.fix_two_reds(node);
                self.refresh_heights(node);
            }
            Kind::Splay => self.splay(node),
            Kind::Treap => {
                while self.nodes[node].parent != NIL && self.nodes[node].priority > self.nodes[self.nodes[node].parent].priority {
                    self.rotate_and_show(node, "优先级比父节点高，");
                }
                self.refresh_heights(node);
            }
        }
    }

    fn refresh_heights(&mut self, mut node: usize) {
        while node != NIL {
            self.update_height(node);
            node = self.nodes[node].parent;
        }
    }

    /// Restores the AVL rule from a node up to the root.
    fn rebalance(&mut self, mut node: usize) {
        while node != NIL {
            self.update_height(node);
            let [left, right] = self.nodes[node].children.map(|c| self.nodes[c].height);
            if (left - right).abs() > 1 {
                let heavy = if left > right { LEFT } else { RIGHT };
                let child = self.child(node, heavy);
                let inner = self.child(child, 1 - heavy);
                let bent = self.nodes[inner].height > self.nodes[self.child(child, heavy)].height;
                let shape = match (heavy, bent) {
                    (LEFT, false) => "LL",
                    (LEFT, true) => "LR",
                    (_, false) => "RR",
                    (_, true) => "RL",
                };
                self.show(format!("{} 的平衡因子是 {}，{shape} 型失衡", self.key(node), left - right), &[(node, Role::Pivot), (child, Role::Active)]);
                let top = if bent {
                    self.rotate_and_show(inner, &format!("{shape} 第一步："));
                    self.rotate_and_show(inner, &format!("{shape} 第二步："));
                    inner
                } else {
                    self.rotate_and_show(child, &format!("{shape}："));
                    child
                };
                node = top;
            }
            node = self.nodes[node].parent;
        }
    }

    fn is_red(&self, node: usize) -> bool {
        self.nodes[node].red
    }

    fn fix_two_reds(&mut self, mut node: usize) {
        while self.is_red(self.nodes[node].parent) {
            let parent = self.nodes[node].parent;
            let grand = self.nodes[parent].parent;
            let side = self.side_of(parent);
            let uncle = self.child(grand, 1 - side);
            if self.is_red(uncle) {
                self.show(format!("{} 和父节点 {} 都是红色，叔节点 {} 也是红色", self.key(node), self.key(parent), self.key(uncle)), &[(node, Role::Pivot), (parent, Role::Pivot), (uncle, Role::Active)]);
                self.nodes[parent].red = false;
                self.nodes[uncle].red = false;
                self.nodes[grand].red = true;
                self.show(format!("父、叔变黑，祖父 {} 变红，再看祖父", self.key(grand)), &[(grand, Role::Pivot)]);
                node = grand;
                continue;
            }
            self.show(format!("{} 和父节点 {} 都是红色，叔节点是黑色", self.key(node), self.key(parent)), &[(node, Role::Pivot), (parent, Role::Pivot)]);
            let mut top = parent;
            if self.side_of(node) != side {
                self.rotate_and_show(node, "先拉直：");
                top = node;
                node = parent;
            }
            self.nodes[top].red = false;
            self.nodes[grand].red = true;
            self.rotate_and_show(top, "父变黑、祖父变红，再");
        }
        if self.is_red(self.root) {
            self.nodes[self.root].red = false;
            self.show("根必须是黑色", &[(self.root, Role::Pivot)]);
        }
    }

    fn splay(&mut self, node: usize) {
        while self.nodes[node].parent != NIL {
            let parent = self.nodes[node].parent;
            if self.nodes[parent].parent == NIL {
                self.rotate_and_show(node, "zig：");
            } else if self.side_of(node) == self.side_of(parent) {
                self.rotate_and_show(parent, "zig-zig 第一步：");
                self.rotate_and_show(node, "zig-zig 第二步：");
            } else {
                self.rotate_and_show(node, "zig-zag 第一步：");
                self.rotate_and_show(node, "zig-zag 第二步：");
            }
        }
    }

    fn delete(&mut self, key: i32) {
        let found = self.descend(key);
        let Some((node, std::cmp::Ordering::Equal)) = found else {
            self.show(format!("{key} 不在树里"), &[]);
            if let (Kind::Splay, Some((last, _))) = (self.kind, found) {
                self.splay(last);
            }
            return;
        };
        match self.kind {
            Kind::Splay => {
                self.splay(node);
                self.show(format!("{key} 已到根，删除它，留下左右两棵子树"), &[(node, Role::Fail)]);
                self.split_root(node);
            }
            Kind::Treap => {
                while self.nodes[node].children != [NIL, NIL] {
                    let [left, right] = self.nodes[node].children;
                    let up = if right == NIL || (left != NIL && self.nodes[left].priority > self.nodes[right].priority) { left } else { right };
                    self.rotate_and_show(up, "把要删除的节点往下转：");
                }
                self.show(format!("{key} 成了叶子，直接删除"), &[(node, Role::Fail)]);
                let parent = self.nodes[node].parent;
                self.replace(node, NIL);
                self.refresh_heights(parent);
            }
            _ => self.unlink(node),
        }
        self.free.push(node);
        self.show(format!("{key} 已删除"), &[]);
    }

    /// Joins the subtrees of a root that is removed: the largest on the left becomes the root.
    fn split_root(&mut self, node: usize) {
        let [left, right] = self.nodes[node].children;
        if left == NIL || right == NIL {
            self.replace(node, if left == NIL { right } else { left });
            return;
        }
        let mut most = left;
        while self.child(most, RIGHT) != NIL {
            most = self.child(most, RIGHT);
        }
        while self.nodes[most].parent != node {
            self.rotate_and_show(most, "左子树最大的节点往上转：");
        }
        self.set_child(most, RIGHT, right);
        self.replace(node, most);
        self.update_height(most);
    }

    fn unlink(&mut self, node: usize) {
        let [left, right] = self.nodes[node].children;
        let key = self.key(node);
        // The place that lost a node: what hangs there now, and its parent.
        let (hole, parent, lost_red);
        if left == NIL || right == NIL {
            let child = if left == NIL { right } else { left };
            let note = if child == NIL { format!("{key} 是叶子，直接删除") } else { format!("{key} 只有一个孩子，由 {} 接上", self.key(child)) };
            self.show(note, &[(node, Role::Fail), (child, Role::Best)]);
            (hole, parent, lost_red) = (child, self.nodes[node].parent, self.is_red(node));
            self.replace(node, child);
        } else {
            let mut next = right;
            while self.child(next, LEFT) != NIL {
                next = self.child(next, LEFT);
            }
            self.show(format!("{key} 有两个孩子，由右子树最小的 {} 顶替", self.key(next)), &[(node, Role::Fail), (next, Role::Best)]);
            lost_red = self.is_red(next);
            hole = self.child(next, RIGHT);
            if self.nodes[next].parent == node {
                parent = next;
            } else {
                parent = self.nodes[next].parent;
                self.replace(next, hole);
                self.set_child(next, RIGHT, right);
            }
            self.replace(node, next);
            self.set_child(next, LEFT, left);
            self.nodes[next].red = self.nodes[node].red;
            self.update_height(next);
            self.show(format!("{} 到了 {key} 的位置", self.key(next)), &[(next, Role::Best)]);
        }
        match self.kind {
            Kind::Avl => self.rebalance(parent),
            Kind::RedBlack => {
                if !lost_red {
                    self.fix_missing_black(hole, parent);
                }
                self.refresh_heights(parent);
            }
            _ => self.refresh_heights(parent),
        }
    }

    /// The paths through `node`, which may be empty, have one black node too few.
    fn fix_missing_black(&mut self, mut node: usize, mut parent: usize) {
        while node != self.root && !self.is_red(node) {
            let side = if self.child(parent, RIGHT) == node { RIGHT } else { LEFT };
            let side_name = if side == LEFT { "左" } else { "右" };
            let mut sibling = self.child(parent, 1 - side);
            if self.is_red(sibling) {
                self.nodes[sibling].red = false;
                self.nodes[parent].red = true;
                self.rotate_and_show(sibling, &format!("{} 的{side_name}边少一个黑色，兄弟是红色：换色后", self.key(parent)));
                sibling = self.child(parent, 1 - side);
            }
            let (outer, inner) = (self.child(sibling, 1 - side), self.child(sibling, side));
            if !self.is_red(outer) && !self.is_red(inner) {
                self.nodes[sibling].red = true;
                self.show(format!("兄弟 {} 没有红色孩子：把它变红，问题上移到 {}", self.key(sibling), self.key(parent)), &[(sibling, Role::Pivot), (parent, Role::Active)]);
                node = parent;
                parent = self.nodes[node].parent;
                continue;
            }
            if !self.is_red(outer) {
                self.nodes[inner].red = false;
                self.nodes[sibling].red = true;
                self.rotate_and_show(inner, "兄弟的近侧孩子是红色：换色后");
                sibling = inner;
            }
            self.nodes[sibling].red = self.nodes[parent].red;
            self.nodes[parent].red = false;
            let outer = self.child(sibling, 1 - side);
            self.nodes[outer].red = false;
            self.rotate_and_show(sibling, "兄弟的远侧孩子是红色：换色后");
            return;
        }
        if node != NIL && self.is_red(node) {
            self.nodes[node].red = false;
            self.show(format!("把 {} 变黑，补上缺少的黑色", self.key(node)), &[(node, Role::Pivot)]);
        }
    }

    fn walk(&self, node: usize, order: &str, out: &mut Vec<usize>) {
        if node == NIL {
            return;
        }
        let [left, right] = self.nodes[node].children;
        if order == "preorder" {
            out.push(node);
        }
        self.walk(left, order, out);
        if order == "inorder" {
            out.push(node);
        }
        self.walk(right, order, out);
        if order == "postorder" {
            out.push(node);
        }
    }

    fn traverse(&mut self, order: &str) {
        let mut nodes = Vec::new();
        if order == "levels" {
            nodes.extend((self.root != NIL).then_some(self.root));
            let mut next = 0;
            while let Some(node) = nodes.get(next).copied() {
                nodes.extend(self.nodes[node].children.into_iter().filter(|c| *c != NIL));
                next += 1;
            }
        } else {
            self.walk(self.root, order, &mut nodes);
        }
        for i in 0..nodes.len() {
            let mut marks: Vec<(usize, Role)> = nodes[..i].iter().map(|n| (*n, Role::Done)).collect();
            marks.push((nodes[i], Role::Active));
            let line = join(nodes[..=i].iter().map(|n| self.key(*n)));
            self.show(format!("输出：{line}"), &marks);
        }
        if nodes.is_empty() {
            self.show("树是空的", &[]);
        }
    }

    #[cfg(test)]
    fn check(&self) -> Vec<i32> {
        let mut order = Vec::new();
        self.walk(self.root, "inorder", &mut order);
        assert_eq!(order.len(), self.len());
        for n in &order {
            let node = &self.nodes[*n];
            for c in node.children.into_iter().filter(|c| *c != NIL) {
                assert_eq!(self.nodes[c].parent, *n);
                assert!(self.kind != Kind::RedBlack || !(node.red && self.is_red(c)), "two reds");
                assert!(self.kind != Kind::Treap || self.nodes[c].priority <= node.priority);
            }
            let [left, right] = node.children.map(|c| self.nodes[c].height);
            assert_eq!(node.height, 1 + left.max(right));
            assert!(self.kind != Kind::Avl || (left - right).abs() <= 1);
        }
        assert!(!self.is_red(self.root) && !self.is_red(NIL) && self.nodes[self.root].parent == NIL);
        if self.kind == Kind::RedBlack {
            self.black_height(self.root);
        }
        order.into_iter().map(|n| self.key(n)).collect()
    }

    #[cfg(test)]
    fn black_height(&self, node: usize) -> usize {
        if node == NIL {
            return 1;
        }
        let [left, right] = self.nodes[node].children.map(|c| self.black_height(c));
        assert_eq!(left, right);
        left + usize::from(!self.is_red(node))
    }
}

impl Structure for SearchTree {
    fn legend(&self) -> Legend {
        if self.kind == Kind::RedBlack { RED_BLACK } else { LEGEND }
    }

    fn commands(&self) -> &'static [Command] {
        COMMANDS
    }

    fn demos(&self) -> &'static [Demo] {
        match self.kind {
            Kind::Plain => const { &[
                Demo::new("示例", &[("insert", "50 30 70 20 40 60 80 35 45 65")]),
                Demo::new("有序插入退化成链", &[("insert", "10 20 30 40 50 60 70")]),
                Demo::new("删除有两个孩子的节点", &[("insert", "50 30 70 20 40 60 80 35"), ("delete", "30")]),
            ] },
            Kind::Avl => const { &[
                Demo::new("示例", &[("insert", "50 30 70 20 40 60 80 35 45 65")]),
                Demo::new("LL 型", &[("insert", "10 9 8")]),
                Demo::new("RR 型", &[("insert", "8 9 10")]),
                Demo::new("LR 型", &[("insert", "15 9 10")]),
                Demo::new("RL 型", &[("insert", "10 15 11")]),
                Demo::new("有序插入仍然平衡", &[("insert", "1 2 3 4 5 6 7 8 9 10 11 12 13 14 15")]),
                Demo::new("删除引起的旋转", &[("insert", "40 20 60 10 30 50 70 5"), ("delete", "50 70 60")]),
            ] },
            Kind::RedBlack => const { &[
                Demo::new("示例", &[("insert", "50 30 70 20 40 60 80 35 45 65")]),
                Demo::new("叔节点是红色：变色", &[("insert", "20 10 30 5")]),
                Demo::new("叔节点是黑色：旋转", &[("insert", "30 20 10")]),
                Demo::new("折线：两次旋转", &[("insert", "30 10 20")]),
                Demo::new("删除黑色节点", &[("insert", "50 30 70 20 40 60 80 10"), ("delete", "80 60 70")]),
            ] },
            Kind::Splay => const { &[
                Demo::new("示例", &[("insert", "50 30 70 20 40 60 80 35")]),
                Demo::new("反复查找同一个数", &[("insert", "10 20 30 40 50 60"), ("find", "10"), ("find", "10")]),
                Demo::new("删除后合并子树", &[("insert", "40 20 60 10 30 50 70"), ("delete", "30")]),
            ] },
            Kind::Treap => const { &[
                Demo::new("示例", &[("insert", "50 30 70 20 40 60 80 35 45 65")]),
                Demo::new("有序插入也不会退化", &[("insert", "1 2 3 4 5 6 7 8 9 10 11 12 13 14 15")]),
                Demo::new("删除时向下旋转", &[("insert", "50 30 70 20 40 60 80"), ("delete", "50 30")]),
            ] },
        }
    }

    fn run(&mut self, command: &str, argument: &str) -> Result<Vec<Frame>, String> {
        match command {
            "insert" => {
                let keys = numbers(argument, "插入", 1..=MAX_KEYS, -999..=9999)?;
                if self.len() + keys.len() > MAX_KEYS {
                    return Err(format!("最多放 {MAX_KEYS} 个数，现在有 {} 个", self.len()));
                }
                keys.into_iter().for_each(|k| self.insert(k));
            }
            "delete" => numbers(argument, "删除", 1..=MAX_KEYS, -999..=9999)?.into_iter().for_each(|k| self.delete(k)),
            "find" => {
                let key = number(argument, "查找", -999..=9999)?;
                let last = self.descend(key);
                if !matches!(last, Some((_, std::cmp::Ordering::Equal))) {
                    self.show(format!("走到空位置，{key} 不在树里"), &[]);
                }
                if let (Kind::Splay, Some((node, _))) = (self.kind, last) {
                    self.splay(node);
                }
            }
            "preorder" | "inorder" | "postorder" | "levels" => self.traverse(command),
            _ => return Err(unknown()),
        }
        let rest = self.scene();
        Ok(self.film.finish(rest))
    }

    fn clear(&mut self) {
        *self = Self::new(self.kind);
    }

    fn scene(&self) -> Scene {
        self.picture(&[])
    }

    fn summary(&self) -> String {
        format!("{} 个节点，高 {}", self.len(), self.nodes[self.root].height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn trees_agree_with_a_set_and_keep_their_rules() {
        for kind in [Kind::Plain, Kind::Avl, Kind::RedBlack, Kind::Splay, Kind::Treap] {
            for seed in 0..12 {
                let mut rng = Rng::new(seed);
                let mut tree = SearchTree::new(kind);
                let mut set = BTreeSet::new();
                for _ in 0..300 {
                    let key = rng.below(80) as i32;
                    let grow = set.len() < 5 || (set.len() < 55 && rng.below(2) == 0);
                    let command = if grow { "insert" } else { "delete" };
                    tree.run(command, &key.to_string()).unwrap();
                    if grow {
                        set.insert(key);
                    } else {
                        set.remove(&key);
                    }
                    assert_eq!(tree.check(), set.iter().copied().collect::<Vec<_>>(), "{kind:?}");
                }
            }
        }
    }

    #[test]
    fn traversals_come_in_their_order() {
        let mut tree = SearchTree::new(Kind::Plain);
        tree.run("insert", "4 2 6 1 3 5 7").unwrap();
        let mut last = |command| tree.run(command, "").unwrap().last().unwrap().note.clone();
        assert_eq!(last("preorder"), "输出：4 2 1 3 6 5 7");
        assert_eq!(last("inorder"), "输出：1 2 3 4 5 6 7");
        assert_eq!(last("postorder"), "输出：1 3 2 5 7 6 4");
        assert_eq!(last("levels"), "输出：4 2 6 1 3 5 7");
    }

    #[test]
    fn balanced_trees_stay_low() {
        for (kind, height) in [(Kind::Plain, 63), (Kind::Avl, 6), (Kind::RedBlack, 11)] {
            let mut tree = SearchTree::new(kind);
            tree.run("insert", &join(1..=63)).unwrap();
            assert!(tree.nodes[tree.root].height <= height, "{kind:?} {}", tree.nodes[tree.root].height);
        }
    }
}
