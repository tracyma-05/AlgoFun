//! Pictures of nodes and edges. Positions are in units of one node distance; the app scales them to fit.

use crate::Role;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Shape {
    #[default]
    Circle,
    Box,
    /// A part of the box behind it: only its text and highlight are drawn.
    Cell,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    /// The same node keeps its id from frame to frame, so that it can be seen to move.
    pub id: u32,
    pub at: [f32; 2],
    pub shape: Shape,
    /// Of a box, in units.
    pub width: f32,
    pub text: String,
    /// Small, next to the node.
    pub tag: String,
    pub role: Role,
    /// A second highlight around the node, for nodes whose own color already means something. `Plain` is none.
    pub ring: Role,
}

impl Node {
    pub fn circle(id: u32, at: [f32; 2], text: impl Into<String>, role: Role) -> Self {
        Self { id, at, shape: Shape::Circle, width: 0.8, text: text.into(), tag: String::new(), role, ring: Role::Plain }
    }

    pub fn boxed(id: u32, at: [f32; 2], width: f32, text: impl Into<String>, role: Role) -> Self {
        Self { id, at, shape: Shape::Box, width, text: text.into(), tag: String::new(), role, ring: Role::Plain }
    }

    pub fn cell(id: u32, at: [f32; 2], width: f32, text: impl Into<String>, role: Role) -> Self {
        Self { shape: Shape::Cell, ..Self::boxed(id, at, width, text, role) }
    }

    pub fn ringed(mut self, ring: Role) -> Self {
        self.ring = ring;
        self
    }

    pub fn tagged(mut self, tag: impl Into<String>) -> Self {
        self.tag = tag.into();
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Edge {
    pub from: u32,
    pub to: u32,
    pub text: String,
    pub role: Role,
    pub arrow: bool,
    pub dashed: bool,
    /// How far right of the middle of `from` it starts, in units.
    pub offset: f32,
}

impl Edge {
    pub fn new(from: u32, to: u32) -> Self {
        Self { from, to, text: String::new(), role: Role::Plain, arrow: false, dashed: false, offset: 0. }
    }

    pub fn arrow(mut self) -> Self {
        self.arrow = true;
        self
    }

    pub fn dashed(mut self) -> Self {
        self.dashed = true;
        self
    }

    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = offset;
        self
    }

    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Frame {
    pub scene: Scene,
    pub note: String,
}

impl Scene {
    /// Left top and right bottom of everything, with the size of the nodes.
    pub fn bounds(&self) -> Option<([f32; 2], [f32; 2])> {
        let first = self.nodes.first()?;
        let mut bounds = (first.at, first.at);
        for node in &self.nodes {
            let half = [node.width / 2., 0.4];
            for i in 0..2 {
                bounds.0[i] = bounds.0[i].min(node.at[i] - half[i]);
                bounds.1[i] = bounds.1[i].max(node.at[i] + half[i]);
            }
        }
        Some(bounds)
    }

    pub fn node(&self, id: u32) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }
}
