//! Stack, ring queue and linked list.

use crate::film::{Film, join, unknown};
use crate::{Command, Demo, Structure};
use algo_steps::input::{number, numbers};
use algo_steps::scene::{Edge, Frame, Node, Scene};
use algo_steps::{Legend, Role};

const WIDE: f32 = 1.4;

#[derive(Default)]
pub struct Stack {
    items: Vec<i32>,
    film: Film,
}

const STACK_SIZE: usize = 12;

impl Stack {
    /// `marked` is highlighted; `leaving` is drawn above the stack.
    fn picture(&self, marked: Option<(usize, Role)>, leaving: Option<i32>) -> Scene {
        let mut scene = Scene::default();
        let height = |i: usize| -(i as f32) * 0.84;
        for (i, value) in self.items.iter().enumerate() {
            let role = marked.filter(|(j, _)| *j == i).map_or(Role::Plain, |m| m.1);
            let tag = if i + 1 == self.items.len() { "栈顶" } else if i == 0 { "栈底" } else { "" };
            scene.nodes.push(Node::boxed(i as u32, [0., height(i)], 2.4, value.to_string(), role).tagged(tag));
        }
        if let Some(value) = leaving {
            let i = self.items.len();
            scene.nodes.push(Node::boxed(i as u32, [0., height(i) - 0.6], 2.4, value.to_string(), Role::Fail));
        }
        scene
    }

    fn show(&mut self, note: impl Into<String>, marked: Option<(usize, Role)>, leaving: Option<i32>) {
        let scene = self.picture(marked, leaving);
        self.film.add(scene, note);
    }
}

impl Structure for Stack {
    fn legend(&self) -> Legend {
        &[(Role::Best, "刚入栈"), (Role::Active, "栈顶"), (Role::Fail, "出栈")]
    }

    fn commands(&self) -> &'static [Command] {
        const { &[Command::new("push", "入栈", "一个或多个整数，用空格分隔"), Command::new("pop", "出栈", ""), Command::new("peek", "看栈顶", "")] }
    }

    fn demos(&self) -> &'static [Demo] {
        const { &[Demo::new("示例", &[("push", "10 20 30 40 50")]), Demo::new("后进先出", &[("push", "1 2 3"), ("pop", ""), ("push", "4"), ("pop", ""), ("pop", "")])] }
    }

    fn run(&mut self, command: &str, argument: &str) -> Result<Vec<Frame>, String> {
        match command {
            "push" => {
                let values = numbers(argument, "入栈", 1..=STACK_SIZE, -9999..=9999)?;
                if self.items.len() + values.len() > STACK_SIZE {
                    return Err(format!("栈溢出：最多放 {STACK_SIZE} 个，现在有 {} 个", self.items.len()));
                }
                for value in values {
                    self.items.push(value);
                    self.show(format!("{value} 入栈，成为新的栈顶"), Some((self.items.len() - 1, Role::Best)), None);
                }
            }
            "pop" => match self.items.pop() {
                Some(value) => {
                    self.show(format!("{value} 出栈"), None, Some(value));
                    let now = self.items.last().map_or("栈空了".to_string(), |top| format!("新的栈顶是 {top}"));
                    self.show(format!("{value} 已出栈，{now}"), None, None);
                }
                None => self.show("栈是空的，没有东西可以出栈", None, None),
            },
            "peek" => match self.items.last().copied() {
                Some(top) => self.show(format!("栈顶是 {top}，不取出"), Some((self.items.len() - 1, Role::Active)), None),
                None => self.show("栈是空的", None, None),
            },
            _ => return Err(unknown()),
        }
        let rest = self.scene();
        Ok(self.film.finish(rest))
    }

    fn clear(&mut self) {
        *self = Self::default();
    }

    fn scene(&self) -> Scene {
        self.picture(None, None)
    }

    fn summary(&self) -> String {
        format!("{} / {STACK_SIZE} 个", self.items.len())
    }
}

const RING: usize = 10;

/// A queue in a ring of fixed size: nothing is moved when the front leaves.
#[derive(Default)]
pub struct Queue {
    cells: [Option<i32>; RING],
    front: usize,
    len: usize,
    film: Film,
}

impl Queue {
    fn picture(&self, marked: Option<(usize, Role)>) -> Scene {
        let mut scene = Scene::default();
        for (i, value) in self.cells.iter().enumerate() {
            let role = marked.filter(|(j, _)| *j == i).map_or(if value.is_none() { Role::Faint } else { Role::Plain }, |m| m.1);
            let back = (self.front + self.len) % RING;
            let tag = match (i == self.front && self.len > 0, i == back && self.len < RING) {
                (true, _) => "队首".to_string(),
                (_, true) => "下一个空位".to_string(),
                _ => i.to_string(),
            };
            let angle = i as f32 / RING as f32 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
            let at = [angle.cos() * 3.4, angle.sin() * 2.2];
            scene.nodes.push(Node::boxed(i as u32, at, WIDE, value.map_or(String::new(), |v| v.to_string()), role).tagged(tag));
        }
        scene.edges = (0..RING as u32).map(|i| Edge::new(i, (i + 1) % RING as u32).arrow().role(Role::Faint)).collect();
        scene
    }

    fn show(&mut self, note: impl Into<String>, marked: Option<(usize, Role)>) {
        let scene = self.picture(marked);
        self.film.add(scene, note);
    }
}

impl Structure for Queue {
    fn legend(&self) -> Legend {
        &[(Role::Best, "刚入队"), (Role::Active, "队首"), (Role::Fail, "出队"), (Role::Faint, "空位")]
    }

    fn commands(&self) -> &'static [Command] {
        const { &[Command::new("push", "入队", "一个或多个整数，用空格分隔"), Command::new("pop", "出队", ""), Command::new("peek", "看队首", "")] }
    }

    fn demos(&self) -> &'static [Demo] {
        const { &[
            Demo::new("示例", &[("push", "10 20 30 40 50")]),
            Demo::new("绕回开头", &[("push", "1 2 3 4 5 6 7 8"), ("pop", ""), ("pop", ""), ("pop", ""), ("push", "9 10 11 12")]),
        ] }
    }

    fn run(&mut self, command: &str, argument: &str) -> Result<Vec<Frame>, String> {
        match command {
            "push" => {
                let values = numbers(argument, "入队", 1..=RING, -9999..=9999)?;
                if self.len + values.len() > RING {
                    return Err(format!("队列满了：最多放 {RING} 个，现在有 {} 个", self.len));
                }
                for value in values {
                    let at = (self.front + self.len) % RING;
                    self.cells[at] = Some(value);
                    self.len += 1;
                    self.show(format!("{value} 放到 [{at}]，队尾后移一格"), Some((at, Role::Best)));
                }
            }
            "pop" => match self.cells[self.front] {
                Some(value) => {
                    self.show(format!("队首 {value} 出队"), Some((self.front, Role::Fail)));
                    self.cells[self.front] = None;
                    self.front = (self.front + 1) % RING;
                    self.len -= 1;
                    self.show(format!("{value} 已出队，队首移到 [{}]，别的数都不用动", self.front), None);
                }
                None => self.show("队列是空的，没有东西可以出队", None),
            },
            "peek" => match self.cells[self.front] {
                Some(value) => self.show(format!("队首是 {value}，不取出"), Some((self.front, Role::Active))),
                None => self.show("队列是空的", None),
            },
            _ => return Err(unknown()),
        }
        let rest = self.scene();
        Ok(self.film.finish(rest))
    }

    fn clear(&mut self) {
        *self = Self::default();
    }

    fn scene(&self) -> Scene {
        self.picture(None)
    }

    fn summary(&self) -> String {
        format!("{} / {RING} 个", self.len)
    }
}

const LIST_SIZE: usize = 24;
const PER_ROW: usize = 8;
/// The end of the list, drawn as a node.
const NOTHING: u32 = u32::MAX;

#[derive(Default)]
pub struct LinkedList {
    /// Values with the ids of their nodes.
    items: Vec<(u32, i32)>,
    next_id: u32,
    film: Film,
}

impl LinkedList {
    fn place(i: usize) -> [f32; 2] {
        [(i % PER_ROW) as f32 * 2., (i / PER_ROW) as f32 * 1.6]
    }

    fn picture(&self, marks: &[(usize, Role)]) -> Scene {
        let mut scene = Scene::default();
        for (i, (id, value)) in self.items.iter().enumerate() {
            let role = marks.iter().rev().find(|(j, _)| *j == i).map_or(Role::Plain, |m| m.1);
            scene.nodes.push(Node::boxed(*id, Self::place(i), WIDE, value.to_string(), role).tagged(if i == 0 { "头" } else { "" }));
            let next = self.items.get(i + 1).map_or(NOTHING, |(id, _)| *id);
            scene.edges.push(Edge::new(*id, next).arrow());
        }
        scene.nodes.push(Node::boxed(NOTHING, Self::place(self.items.len()), WIDE, "null", Role::Faint));
        scene
    }

    fn show(&mut self, note: impl Into<String>, marks: &[(usize, Role)]) {
        let scene = self.picture(marks);
        self.film.add(scene, note);
    }

    fn add(&mut self, at: usize, value: i32) {
        self.items.insert(at, (self.next_id, value));
        self.next_id += 1;
    }

    /// Walks to the first node with the value.
    fn walk_to(&mut self, value: i32) -> Option<usize> {
        for i in 0..self.items.len() {
            let here = self.items[i].1;
            if here == value {
                self.show(format!("第 {} 个节点就是 {value}", i + 1), &[(i, Role::Done)]);
                return Some(i);
            }
            self.show(format!("第 {} 个节点是 {here}，不是 {value}，看下一个", i + 1), &[(i, Role::Active)]);
        }
        self.show(format!("走到 null，没有 {value}"), &[]);
        None
    }
}

impl Structure for LinkedList {
    fn legend(&self) -> Legend {
        &[(Role::Active, "正在访问"), (Role::Best, "刚插入"), (Role::Fail, "要删除"), (Role::Done, "找到或已反转"), (Role::Faint, "链表末尾")]
    }

    fn commands(&self) -> &'static [Command] {
        const { &[
            Command::new("append", "尾部插入", "一个或多个整数，用空格分隔"),
            Command::new("prepend", "头部插入", "一个或多个整数"),
            Command::new("insert", "按位置插入", "两个整数：位置（从 0 开始） 数值"),
            Command::new("delete", "删除", "一个整数：删除第一个相同的"),
            Command::new("find", "查找", "一个整数"),
            Command::new("reverse", "反转", ""),
        ] }
    }

    fn demos(&self) -> &'static [Demo] {
        const { &[
            Demo::new("示例", &[("append", "10 20 30 40 50")]),
            Demo::new("反转链表", &[("append", "1 2 3 4 5"), ("reverse", "")]),
            Demo::new("在中间插入和删除", &[("append", "1 2 4 5"), ("insert", "2 3"), ("delete", "4")]),
        ] }
    }

    fn run(&mut self, command: &str, argument: &str) -> Result<Vec<Frame>, String> {
        let room = LIST_SIZE - self.items.len();
        let full = || format!("最多放 {LIST_SIZE} 个节点，还能放 {room} 个");
        match command {
            "append" | "prepend" => {
                let values = numbers(argument, "插入", 1..=LIST_SIZE, -9999..=9999)?;
                if values.len() > room {
                    return Err(full());
                }
                for value in values {
                    let at = if command == "append" { self.items.len() } else { 0 };
                    self.add(at, value);
                    let note = if command == "append" { format!("原来的尾节点指向新节点 {value}") } else { format!("新节点 {value} 指向原来的头，成为新的头") };
                    self.show(note, &[(at, Role::Best)]);
                }
            }
            "insert" => {
                let parts = numbers(argument, "位置和数值", 2..=2, -9999..=9999)?;
                let at = usize::try_from(parts[0]).ok().filter(|at| *at <= self.items.len()).ok_or(format!("位置：要在 0–{} 之间", self.items.len()))?;
                if room == 0 {
                    return Err(full());
                }
                for i in 0..at {
                    self.show(format!("走到第 {} 个节点", i + 1), &[(i, Role::Active)]);
                }
                self.add(at, parts[1]);
                let before = at.checked_sub(1).map(|i| (i, Role::Active));
                let marks: Vec<(usize, Role)> = before.into_iter().chain([(at, Role::Best)]).collect();
                self.show(format!("新节点 {} 指向后面，前一个节点指向它：别的节点都不用动", parts[1]), &marks);
            }
            "delete" => {
                let value = number(argument, "删除", -9999..=9999)?;
                if let Some(at) = self.walk_to(value) {
                    self.show(format!("让前一个节点跳过 {value}"), &[(at, Role::Fail)]);
                    self.items.remove(at);
                    self.show(format!("{value} 已删除"), &[]);
                }
            }
            "find" => {
                let value = number(argument, "查找", -9999..=9999)?;
                self.walk_to(value);
            }
            "reverse" => {
                // Taking each node to the front is what turning the pointers one by one amounts to.
                for i in 0..self.items.len() {
                    let item = self.items.remove(i);
                    self.items.insert(0, item);
                    let marks: Vec<(usize, Role)> = (1..=i).map(|j| (j, Role::Done)).chain([(0, Role::Active)]).collect();
                    self.show(format!("{} 改为指向已反转部分的头", item.1), &marks);
                }
                self.show(format!("反转完成：{}", join(self.items.iter().map(|i| i.1))), &[]);
            }
            _ => return Err(unknown()),
        }
        let rest = self.scene();
        Ok(self.film.finish(rest))
    }

    fn clear(&mut self) {
        *self = Self::default();
    }

    fn scene(&self) -> Scene {
        self.picture(&[])
    }

    fn summary(&self) -> String {
        format!("{} 个节点", self.items.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn last(s: &mut dyn Structure, command: &str, argument: &str) -> String {
        s.run(command, argument).unwrap().last().unwrap().note.clone()
    }

    #[test]
    fn a_stack_gives_the_newest_first_and_a_queue_the_oldest() {
        let mut stack = Stack::default();
        stack.run("push", "1 2 3").unwrap();
        assert!(last(&mut stack, "pop", "").starts_with("3 "));
        assert!(stack.run("push", "1 2 3 4 5 6 7 8 9 10 11").is_err() && stack.items == [1, 2]);
        let mut queue = Queue::default();
        for round in 0..30 {
            queue.run("push", &format!("{round} {}", round + 100)).unwrap();
            assert!(last(&mut queue, "pop", "").starts_with(&format!("{round} ")));
            assert!(last(&mut queue, "pop", "").starts_with(&format!("{} ", round + 100)));
        }
        assert_eq!(queue.len, 0);
    }

    #[test]
    fn a_list_changes_where_it_should() {
        let mut list = LinkedList::default();
        list.run("append", "1 2 4").unwrap();
        list.run("insert", "2 3").unwrap();
        list.run("prepend", "0").unwrap();
        let values = |l: &LinkedList| l.items.iter().map(|i| i.1).collect::<Vec<_>>();
        assert_eq!(values(&list), [0, 1, 2, 3, 4]);
        list.run("reverse", "").unwrap();
        list.run("delete", "3").unwrap();
        assert_eq!(values(&list), [4, 2, 1, 0]);
        assert!(list.run("insert", "9 1").is_err());
    }
}
