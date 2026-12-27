//! What an algorithm did, step by step, so that it can be played forwards and backwards.
//!
//! [`trace`] records changes of cells (arrays, tables, boards); [`scene`] holds pictures of nodes and edges (trees,
//! lists, points). Neither knows how it is drawn. [`input`] reads what the user typed for an algorithm.

pub mod input;
pub mod rng;
pub mod scene;
pub mod trace;

pub use rng::Rng;

/// What a highlighted thing means. The app gives each a color; what it stands for is up to each algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Role {
    Plain,
    /// The part of the data that is being worked on.
    Range,
    Active,
    Other,
    Pivot,
    Low,
    High,
    Best,
    Done,
    Path,
    Fail,
    Faint,
    /// Nodes of a red-black tree.
    Red,
    Black,
}

/// The highlights an algorithm uses, in the order they are explained.
pub type Legend = &'static [(Role, &'static str)];
