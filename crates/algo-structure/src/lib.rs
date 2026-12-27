//! Data structures. Every command returns pictures of what it did, one per step.

mod film;
mod hash;
mod heap;
mod layout;
mod linear;
mod multiway;
mod range;
mod search_tree;
mod skip_list;
mod trie;
mod union_find;

use algo_steps::Legend;
use algo_steps::scene::{Frame, Scene};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Command {
    pub id: &'static str,
    pub label: &'static str,
    /// What the argument is; empty when there is none.
    pub hint: &'static str,
}

impl Command {
    const fn new(id: &'static str, label: &'static str, hint: &'static str) -> Self {
        Self { id, label, hint }
    }
}

/// Commands to run on the empty structure, with their arguments.
#[derive(Debug, Clone, Copy)]
pub struct Demo {
    pub label: &'static str,
    pub script: &'static [(&'static str, &'static str)],
}

impl Demo {
    const fn new(label: &'static str, script: &'static [(&'static str, &'static str)]) -> Self {
        Self { label, script }
    }
}

pub trait Structure: Send {
    fn legend(&self) -> Legend;
    fn commands(&self) -> &'static [Command];
    /// The first one is what a page starts with.
    fn demos(&self) -> &'static [Demo];
    /// At least one frame; the last shows the structure at rest. On an error nothing has changed.
    fn run(&mut self, command: &str, argument: &str) -> Result<Vec<Frame>, String>;
    fn clear(&mut self);
    fn scene(&self) -> Scene;
    /// Size and similar, in a few words.
    fn summary(&self) -> String;
}

/// Clears the structure and plays a demo on it.
pub fn play(structure: &mut dyn Structure, demo: &Demo) -> Result<Vec<Frame>, String> {
    structure.clear();
    let mut frames = Vec::new();
    for (command, argument) in demo.script {
        frames.extend(structure.run(command, argument)?);
    }
    Ok(frames)
}

type Create = fn() -> Box<dyn Structure>;

const STRUCTURES: &[(&str, Create)] = &[
    ("structure.stack", || Box::new(linear::Stack::default())),
    ("structure.queue", || Box::new(linear::Queue::default())),
    ("structure.linked-list", || Box::new(linear::LinkedList::default())),
    ("structure.skip-list", || Box::new(skip_list::SkipList::new())),
    ("structure.hash-chained", || Box::new(hash::Chained::new())),
    ("structure.hash-open", || Box::new(hash::Open::new())),
    ("structure.bst", || Box::new(search_tree::SearchTree::new(search_tree::Kind::Plain))),
    ("structure.avl", || Box::new(search_tree::SearchTree::new(search_tree::Kind::Avl))),
    ("structure.red-black", || Box::new(search_tree::SearchTree::new(search_tree::Kind::RedBlack))),
    ("structure.splay", || Box::new(search_tree::SearchTree::new(search_tree::Kind::Splay))),
    ("structure.treap", || Box::new(search_tree::SearchTree::new(search_tree::Kind::Treap))),
    ("structure.two-three", || Box::new(multiway::MultiwayTree::new(3, false))),
    ("structure.b-tree", || Box::new(multiway::MultiwayTree::new(5, false))),
    ("structure.b-plus", || Box::new(multiway::MultiwayTree::new(3, true))),
    ("structure.max-heap", || Box::new(heap::Heap::new(true))),
    ("structure.min-heap", || Box::new(heap::Heap::new(false))),
    ("structure.trie", || Box::new(trie::Trie::new())),
    ("structure.segment-tree", || Box::new(range::SegmentTree::new())),
    ("structure.fenwick-tree", || Box::new(range::FenwickTree::new())),
    ("structure.union-find", || Box::new(union_find::UnionFind::new())),
];

pub fn ids() -> impl Iterator<Item = &'static str> {
    STRUCTURES.iter().map(|(id, _)| *id)
}

pub fn create(id: &str) -> Option<Box<dyn Structure>> {
    STRUCTURES.iter().find(|(name, _)| *name == id).map(|(_, create)| create())
}

#[cfg(test)]
mod tests {
    use super::*;
    use algo_steps::Role;
    use std::collections::HashSet;

    pub fn check(id: &str, structure: &dyn Structure, frames: &[Frame]) {
        assert!(!frames.is_empty(), "{id}");
        for frame in frames {
            let ids: HashSet<u32> = frame.scene.nodes.iter().map(|n| n.id).collect();
            assert_eq!(ids.len(), frame.scene.nodes.len(), "{id} uses an id twice: {}", frame.note);
            for edge in &frame.scene.edges {
                assert!(ids.contains(&edge.from) && ids.contains(&edge.to), "{id} {edge:?}: {}", frame.note);
            }
            let roles = frame.scene.nodes.iter().flat_map(|n| [n.role, n.ring]).chain(frame.scene.edges.iter().map(|e| e.role));
            for role in roles.filter(|r| *r != Role::Plain) {
                assert!(structure.legend().iter().any(|(r, _)| *r == role), "{id} does not explain {role:?}: {}", frame.note);
            }
        }
        assert_eq!(frames.last().unwrap().scene, structure.scene(), "{id} does not end at rest");
    }

    #[test]
    fn every_demo_plays() {
        for id in ids() {
            let mut structure = create(id).unwrap();
            for demo in structure.demos() {
                let frames = play(&mut *structure, demo).unwrap_or_else(|e| panic!("{id} {}: {e}", demo.label));
                check(id, &*structure, &frames);
            }
            assert!(!structure.summary().is_empty() && !structure.demos().is_empty());
        }
    }

    #[test]
    fn nonsense_changes_nothing_and_does_not_panic() {
        for id in ids() {
            let mut structure = create(id).unwrap();
            let first = structure.demos()[0];
            play(&mut *structure, &first).unwrap();
            for command in structure.commands() {
                for argument in ["", "x", "-5", "99999999", "0 0 0", "5 1", "1 99", "a-b", "😀"] {
                    let before = structure.scene();
                    match structure.run(command.id, argument) {
                        Ok(frames) => check(id, &*structure, &frames),
                        Err(e) => assert!(!e.is_empty() && structure.scene() == before, "{id} {} {argument}", command.id),
                    }
                }
            }
            assert!(structure.run("no such command", "1").is_err());
            structure.clear();
            for command in structure.commands() {
                if let Ok(frames) = structure.run(command.id, "3") {
                    check(id, &*structure, &frames);
                }
            }
        }
    }
}
