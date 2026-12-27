//! Paints scenes of nodes and edges, and moves them from one scene to the next.

use super::cells::tint;
use super::paint::{Align, Lines, Pen, Stroke};
use super::roles;
use crate::theme::Palette;
use algo_steps::Role;
use algo_steps::scene::{Edge, Node, Scene, Shape};
use gpui_kit::*;
use std::collections::{HashMap, HashSet};
use std::time::Duration;

const MARGIN: f32 = 34.;
/// Pixels per unit.
const LARGEST_UNIT: f32 = 64.;
const NODE_HALF: f32 = 0.4;
const MOVE: Duration = Duration::from_millis(280);
const ZOOM: std::ops::RangeInclusive<f32> = 0.5..=8.;

type Rect = ([f32; 2], [f32; 2]);

/// Scale and shift from units to pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Fit {
    unit: f32,
    /// Where the origin is, from the left top of the picture.
    origin: [f32; 2],
}

impl Fit {
    fn between(self, to: Fit, t: f32) -> Fit {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Fit { unit: mix(self.unit, to.unit), origin: [0, 1].map(|i| mix(self.origin[i], to.origin[i])) }
    }
}

pub struct Nodes {
    scene: Scene,
    /// What has to be in the picture.
    world: Option<Rect>,
    /// Where nodes and view come from while they move.
    before: HashMap<u32, [f32; 2]>,
    fit_before: Option<Fit>,
    started: Option<std::time::Instant>,
    lasting: Duration,
    /// As painted last.
    fit: Option<Fit>,
    bounds: Bounds<Pixels>,
    zoom: f32,
    pan: [f32; 2],
}

fn smooth(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}

pub fn around(scenes: impl IntoIterator<Item = Option<Rect>>) -> Option<Rect> {
    scenes.into_iter().flatten().reduce(|a, b| ([0, 1].map(|i| a.0[i].min(b.0[i])), [0, 1].map(|i| a.1[i].max(b.1[i]))))
}

impl Nodes {
    pub fn new() -> Self {
        Self {
            scene: Scene::default(),
            world: None,
            before: HashMap::new(),
            fit_before: None,
            started: None,
            lasting: Duration::ZERO,
            fit: None,
            bounds: Bounds::default(),
            zoom: 1.,
            pan: [0.; 2],
        }
    }

    pub fn set_world(&mut self, world: Option<Rect>) {
        self.world = world;
    }

    /// `pace` is the time until the next scene comes. No time means no movement.
    pub fn show(&mut self, scene: Scene, pace: Duration, now: std::time::Instant) {
        if self.scene == scene {
            return;
        }
        let t = self.progress(now);
        self.before = self.scene.nodes.iter().map(|n| (n.id, self.place(n, t))).collect();
        self.fit_before = self.fit;
        self.scene = scene;
        self.lasting = MOVE.min(pace.mul_f32(0.6));
        // Steps that come in quick succession do not need it, and could not be followed.
        self.started = (self.lasting > Duration::from_millis(40)).then_some(now);
    }

    fn progress(&self, now: std::time::Instant) -> f32 {
        self.started.map_or(1., |s| smooth((now.duration_since(s).as_secs_f32() / self.lasting.as_secs_f32()).min(1.)))
    }

    fn place(&self, node: &Node, t: f32) -> [f32; 2] {
        match self.before.get(&node.id) {
            Some(from) if t < 1. => [0, 1].map(|i| from[i] + (node.at[i] - from[i]) * t),
            _ => node.at,
        }
    }

    fn fitted(&self, [w, h]: [f32; 2]) -> Option<Fit> {
        let (min, max) = self.world.or_else(|| self.scene.bounds())?;
        let (wide, tall) = ((max[0] - min[0]).max(0.8), (max[1] - min[1]).max(0.8));
        let unit = ((w - 2. * MARGIN) / wide).min((h - 2. * MARGIN) / tall).clamp(4., LARGEST_UNIT) * self.zoom;
        Some(Fit { unit, origin: [(w - (min[0] + max[0]) * unit) / 2. + self.pan[0], (h - (min[1] + max[1]) * unit) / 2. + self.pan[1]] })
    }

    /// Keeps the place under `at` where it is.
    pub fn zoom(&mut self, factor: f32, at: Option<Point<Pixels>>) {
        let zoom = (self.zoom * factor).clamp(*ZOOM.start(), *ZOOM.end());
        let factor = zoom / self.zoom;
        let center = self.bounds.center();
        let from_center = at.map_or([0.; 2], |at| [f32::from(at.x - center.x), f32::from(at.y - center.y)]);
        self.pan = [0, 1].map(|i| from_center[i] + (self.pan[i] - from_center[i]) * factor);
        self.zoom = zoom;
        self.started = None;
    }

    pub fn pan(&mut self, by: Point<Pixels>) {
        self.pan = [self.pan[0] + f32::from(by.x), self.pan[1] + f32::from(by.y)];
        self.started = None;
    }

    pub fn reset_view(&mut self) {
        (self.zoom, self.pan) = (1., [0.; 2]);
    }

    pub fn is_view_moved(&self) -> bool {
        self.zoom != 1. || self.pan != [0.; 2]
    }

    /// The place in units under a point of the window.
    pub fn units(&self, at: Point<Pixels>) -> Option<[f32; 2]> {
        let fit = self.fit?;
        let from = at - self.bounds.origin;
        Some([(f32::from(from.x) - fit.origin[0]) / fit.unit, (f32::from(from.y) - fit.origin[1]) / fit.unit])
    }

    pub fn node_at(&self, at: Point<Pixels>) -> Option<u32> {
        let at = self.units(at)?;
        let slack = 6. / self.fit?.unit;
        let distance = |n: &Node| (n.at[0] - at[0]).hypot(n.at[1] - at[1]);
        self.scene.nodes.iter().filter(|n| distance(n) <= n.width / 2. + slack).min_by(|a, b| distance(a).total_cmp(&distance(b))).map(|n| n.id)
    }

    /// Returns whether it still moves and has to be painted again.
    pub fn paint(&mut self, bounds: Bounds<Pixels>, p: &Palette, window: &mut Window, cx: &mut App) -> bool {
        self.bounds = bounds;
        let t = self.progress(cx.background_executor().now());
        if t >= 1. {
            self.started = None;
        }
        let Some(target) = self.fitted([bounds.size.width, bounds.size.height].map(f32::from)) else { return false };
        let fit = self.fit_before.filter(|_| t < 1.).map_or(target, |from| from.between(target, t));
        self.fit = Some(fit);
        let mut pen = Pen { window, cx };
        let on_screen = |at: [f32; 2]| bounds.origin + point(px(fit.origin[0] + at[0] * fit.unit), px(fit.origin[1] + at[1] * fit.unit));
        let places: HashMap<u32, (&Node, [f32; 2])> = self.scene.nodes.iter().map(|n| (n.id, (n, self.place(n, t)))).collect();
        let pairs: HashSet<(u32, u32)> = self.scene.edges.iter().filter(|e| e.arrow).map(|e| (e.from, e.to)).collect();
        let mut lines = Lines::default();
        let mut labels = Vec::new();
        for edge in &self.scene.edges {
            let (Some(from), Some(to)) = (places.get(&edge.from), places.get(&edge.to)) else { continue };
            let Some((a, b)) = ends(edge, *from, *to, pairs.contains(&(edge.to, edge.from))) else { continue };
            let marked = edge.role != Role::Plain;
            let color = if marked { roles::color(edge.role, p.dark) } else { p.muted };
            let stroke = Stroke { color, width: if marked && edge.role != Role::Faint { 3. } else { 1.5 }, dashed: edge.dashed };
            let (from, to) = (on_screen(a), on_screen(b));
            if edge.arrow { lines.arrow(stroke, from, to, (fit.unit * 0.2).clamp(5., 11.)) } else { lines.add(stroke, &[from, to]) }
            if !edge.text.is_empty() {
                labels.push((&edge.text, point((from.x + to.x) / 2., (from.y + to.y) / 2.), if marked { color } else { p.text }));
            }
        }
        lines.paint(pen.window);
        let small = (fit.unit * 0.27).clamp(10., 13.);
        for (text, at, color) in labels {
            let width = pen.width(text, small) + 6.;
            pen.window.paint_quad(fill(Bounds::centered_at(at, size(px(width), px(small * 1.35))), p.surface).corner_radii(px(3.)));
            pen.text(text, small, color, at, Align::Center, f32::MAX);
        }
        for node in &self.scene.nodes {
            let appears = if self.before.contains_key(&node.id) || self.started.is_none() { 1. } else { t };
            paint_node(node, on_screen(self.place(node, t)), fit.unit, appears, p, &mut pen);
        }
        self.started.is_some()
    }
}

/// Where an edge begins and ends: at the outlines of its nodes, not in their middle.
fn ends(edge: &Edge, (from, a): (&Node, [f32; 2]), (to, b): (&Node, [f32; 2]), has_return: bool) -> Option<([f32; 2], [f32; 2])> {
    let mut start = [a[0] + edge.offset, a[1]];
    let mut end = b;
    let (dx, dy) = (end[0] - start[0], end[1] - start[1]);
    let length = dx.hypot(dy);
    if length < 1e-3 {
        return None;
    }
    if has_return {
        // Two arrows side by side.
        let side = [-dy / length * 0.11, dx / length * 0.11];
        start = [start[0] + side[0], start[1] + side[1]];
        end = [end[0] + side[0], end[1] + side[1]];
    }
    let (x, y) = (dx / length, dy / length);
    let reach = |node: &Node, offset: f32| match node.shape {
        Shape::Circle => node.width / 2.,
        Shape::Box | Shape::Cell => {
            let sideways = if x.abs() < 1e-6 { f32::MAX } else { (node.width / 2. - offset * x.signum()).max(0.) / x.abs() };
            let upright = if y.abs() < 1e-6 { f32::MAX } else { NODE_HALF / y.abs() };
            sideways.min(upright)
        }
    };
    let (first, last) = (reach(from, edge.offset), reach(to, 0.));
    (first + last < length).then(|| ([start[0] + x * first, start[1] + y * first], [end[0] - x * last, end[1] - y * last]))
}

fn paint_node(node: &Node, at: Point<Pixels>, unit: f32, appears: f32, p: &Palette, pen: &mut Pen) {
    let height = if node.shape == Shape::Circle { node.width } else { 2. * NODE_HALF };
    let room = size(px(node.width * unit), px(height * unit));
    let inset = if node.shape == Shape::Cell { px(unit * 0.05) } else { px(0.) };
    let place = Bounds::centered_at(at, room).inset(inset);
    let radius = match node.shape {
        Shape::Circle => room.width / 2.,
        Shape::Box => px((unit * 0.12).min(7.)),
        Shape::Cell => px((unit * 0.08).min(5.)),
    };
    let color = roles::color(node.role, p.dark);
    let is_dot = node.width < 0.5;
    let (ground, border, ink) = match node.role {
        Role::Plain if is_dot => (p.muted, p.surface, p.text),
        Role::Plain if node.shape == Shape::Cell => (transparent_black(), transparent_black(), p.text),
        Role::Plain => (p.surface, p.muted, p.text),
        Role::Faint => (p.surface_alt, p.border_strong, p.muted),
        Role::Range => (tint(p.surface, color, 0.25), color, p.text),
        Role::Black => (color, p.muted, roles::on(node.role, p.dark)),
        role => (color, color, roles::on(role, p.dark)),
    };
    if node.ring != Role::Plain {
        let ring = place.dilate(px(4.));
        pen.window.paint_quad(quad(ring, radius + px(4.), roles::color(node.ring, p.dark).opacity(appears), px(0.), transparent_black(), BorderStyle::default()));
        pen.window.paint_quad(quad(place.dilate(px(1.5)), radius + px(1.5), p.surface.opacity(appears), px(0.), transparent_black(), BorderStyle::default()));
    }
    pen.window.paint_quad(quad(place, radius, ground.opacity(ground.a * appears), px(1.5), border.opacity(border.a * appears), BorderStyle::default()));
    let text = (unit * 0.32).min(16.);
    pen.text(&node.text, text, ink.opacity(appears), at, Align::Center, node.width * unit * if node.shape == Shape::Circle { 0.82 } else { 0.92 });
    if !node.tag.is_empty() {
        let small = (unit * 0.27).clamp(10., 13.);
        let (at, align) = match node.shape {
            Shape::Circle => (place.top_right() + point(px(-unit * 0.06), px(small * 0.1)), Align::Left),
            Shape::Box | Shape::Cell => (point(at.x, place.top() - px(small * 0.75)), Align::Center),
        };
        pen.text(&node.tag, small, p.muted.opacity(appears), at, align, f32::MAX);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` has a macro of the same name.
    use std::prelude::v1::test;

    #[test]
    fn edges_stop_at_the_outline() {
        let (a, b) = (Node::circle(0, [0., 0.], "", Role::Plain), Node::boxed(1, [4., 0.], 2., "", Role::Plain));
        let near = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-5;
        let (from, to) = ends(&Edge::new(0, 1), (&a, a.at), (&b, b.at), false).unwrap();
        assert!(near(from, [0.4, 0.]) && near(to, [3., 0.]));
        let (from, to) = ends(&Edge::new(1, 0).offset(-0.5), (&b, [0., 0.]), (&a, [-0.5, 2.]), false).unwrap();
        assert!(near(from, [-0.5, 0.4]) && near(to, [-0.5, 1.6]));
        assert!(ends(&Edge::new(0, 1), (&a, [0., 0.]), (&a, [0.5, 0.]), false).is_none());
        let up = ends(&Edge::new(0, 1), (&a, [0., 0.]), (&a, [3., 0.]), true).unwrap();
        let back = ends(&Edge::new(1, 0), (&a, [3., 0.]), (&a, [0., 0.]), true).unwrap();
        assert!(up.0[1] * back.0[1] < 0.);
    }

    #[test]
    fn nodes_move_to_their_new_place() {
        let scene = |x: f32| Scene { nodes: vec![Node::circle(1, [x, 0.], "", Role::Plain)], edges: Vec::new() };
        let start = std::time::Instant::now();
        let mut nodes = Nodes::new();
        nodes.show(scene(0.), Duration::from_secs(1), start);
        nodes.show(scene(10.), Duration::from_secs(1), start + Duration::from_secs(5));
        let at = |n: &Nodes, ms: u64| n.place(&n.scene.nodes[0], n.progress(start + Duration::from_millis(5000 + ms)))[0];
        assert_eq!((at(&nodes, 0), at(&nodes, 140), at(&nodes, 280)), (0., 5., 10.));
        // Turned around half way, it goes on from there.
        nodes.show(scene(0.), Duration::from_secs(1), start + Duration::from_millis(5140));
        assert_eq!(at(&nodes, 140), 5.);
        nodes.show(scene(3.), Duration::ZERO, start + Duration::from_millis(5150));
        assert_eq!(at(&nodes, 150), 3.);
    }

    #[test]
    fn zooming_keeps_the_place_under_the_mouse() {
        let mut nodes = Nodes::new();
        nodes.set_world(Some(([0., 0.], [10., 5.])));
        nodes.bounds = Bounds::new(point(px(100.), px(50.)), size(px(800.), px(600.)));
        let at = point(px(300.), px(200.));
        nodes.fit = nodes.fitted([800., 600.]);
        let before = nodes.units(at).unwrap();
        nodes.zoom(2., Some(at));
        nodes.fit = nodes.fitted([800., 600.]);
        let after = nodes.units(at).unwrap();
        assert!((before[0] - after[0]).abs() < 1e-3 && (before[1] - after[1]).abs() < 1e-3 && nodes.is_view_moved());
    }
}
