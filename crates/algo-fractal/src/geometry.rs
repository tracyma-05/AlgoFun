//! Fractals made of lines and filled shapes. y points down.

use crate::palette::Palette;
use crate::{Canvas, Picture, Projection, View};
use rayon::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};
use tiny_skia::{Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tint {
    /// A place in the palette.
    At(f32),
    /// By how much has been drawn before.
    Along,
    /// Takes away what is there.
    Background,
}

#[derive(Debug, Clone, Copy)]
pub enum Piece {
    /// `width` in world units; at least about a pixel is drawn.
    Line { from: usize, to: usize, width: f32, tint: Tint },
    Fill { from: usize, to: usize, tint: Tint },
}

#[derive(Default)]
pub struct Drawing {
    pub points: Vec<[f32; 2]>,
    pub pieces: Vec<Piece>,
}

impl Drawing {
    fn line(&mut self, a: [f32; 2], b: [f32; 2], width: f32, tint: Tint) {
        let from = self.points.len();
        self.points.extend([a, b]);
        self.pieces.push(Piece::Line { from, to: from + 2, width, tint });
    }

    fn fill<const N: usize>(&mut self, points: [[f32; 2]; N], tint: Tint) {
        let from = self.points.len();
        self.points.extend(points);
        self.pieces.push(Piece::Fill { from, to: from + N, tint });
    }

    fn bounds(&self) -> ([f64; 2], [f64; 2]) {
        let start = ([f32::MAX; 2], [f32::MIN; 2]);
        let (low, high) = self.points.iter().fold(start, |(low, high), p| ([low[0].min(p[0]), low[1].min(p[1])], [high[0].max(p[0]), high[1].max(p[1])]));
        (low.map(f64::from), high.map(f64::from))
    }
}

pub fn tree(p: &[f64]) -> Drawing {
    struct Tree {
        depth: usize,
        spread: f32,
        ratio: f32,
        drawing: Drawing,
    }
    impl Tree {
        fn grow(&mut self, at: [f32; 2], angle: f32, length: f32, level: usize) {
            let end = [at[0] + angle.cos() * length, at[1] - angle.sin() * length];
            self.drawing.line(at, end, length * 0.09, Tint::At(level as f32 / self.depth.max(2) as f32));
            if level + 1 < self.depth {
                self.grow(end, angle + self.spread, length * self.ratio, level + 1);
                self.grow(end, angle - self.spread, length * self.ratio, level + 1);
            }
        }
    }
    let mut tree = Tree { depth: p[0] as usize, spread: p[1].to_radians() as f32, ratio: p[2] as f32, drawing: Drawing::default() };
    tree.grow([0.; 2], std::f32::consts::FRAC_PI_2, 1., 0);
    tree.drawing
}

pub fn pythagoras(p: &[f64]) -> Drawing {
    fn grow(drawing: &mut Drawing, a: [f32; 2], b: [f32; 2], angle: f32, level: usize, depth: usize) {
        // The square stands on a → b, up is left of that direction.
        let side = [b[0] - a[0], b[1] - a[1]];
        let up = [side[1], -side[0]];
        let (c, d) = ([b[0] + up[0], b[1] + up[1]], [a[0] + up[0], a[1] + up[1]]);
        drawing.fill([a, b, c, d], Tint::At(level as f32 / depth.max(2) as f32));
        if level + 1 < depth {
            let along = angle.cos() * angle.cos();
            let height = angle.cos() * angle.sin();
            let top = [d[0] + side[0] * along + up[0] * height, d[1] + side[1] * along + up[1] * height];
            grow(drawing, d, top, angle, level + 1, depth);
            grow(drawing, top, c, angle, level + 1, depth);
        }
    }
    let mut drawing = Drawing::default();
    grow(&mut drawing, [0., 0.], [1., 0.], p[1].to_radians() as f32, 0, p[0] as usize);
    drawing
}

pub fn cantor(p: &[f64]) -> Drawing {
    fn cut(drawing: &mut Drawing, x: f32, width: f32, level: usize, depth: usize) {
        const ROW: f32 = 0.09;
        let (top, bottom) = (level as f32 * ROW, level as f32 * ROW + ROW * 0.55);
        drawing.fill([[x, top], [x + width, top], [x + width, bottom], [x, bottom]], Tint::At(level as f32 / 8.));
        if level + 1 < depth {
            cut(drawing, x, width / 3., level + 1, depth);
            cut(drawing, x + width * 2. / 3., width / 3., level + 1, depth);
        }
    }
    let mut drawing = Drawing::default();
    cut(&mut drawing, 0., 1., 0, p[0] as usize);
    drawing
}

pub fn triangle(p: &[f64]) -> Drawing {
    fn cut(drawing: &mut Drawing, corners: [[f32; 2]; 3], depth: usize) {
        if depth == 0 {
            // By height, so that neighbors have similar colors.
            drawing.fill(corners, Tint::At(1. + corners[0][1] / 0.866));
            return;
        }
        let middle = |a: [f32; 2], b: [f32; 2]| [a[0].midpoint(b[0]), a[1].midpoint(b[1])];
        let [a, b, c] = corners;
        cut(drawing, [a, middle(a, b), middle(a, c)], depth - 1);
        cut(drawing, [middle(a, b), b, middle(b, c)], depth - 1);
        cut(drawing, [middle(a, c), middle(b, c), c], depth - 1);
    }
    let mut drawing = Drawing::default();
    cut(&mut drawing, [[0.5, -0.866_025_4], [0., 0.], [1., 0.]], p[0] as usize);
    drawing
}

/// Takes the holes out of one square: that is far fewer shapes than what is left, and leaves no seams.
pub fn carpet(p: &[f64]) -> Drawing {
    fn cut(drawing: &mut Drawing, x: f32, y: f32, size: f32, depth: usize) {
        if depth == 0 {
            return;
        }
        let third = size / 3.;
        drawing.fill(square(x + third, y + third, third), Tint::Background);
        for i in (0..9).filter(|i| *i != 4) {
            cut(drawing, x + (i % 3) as f32 * third, y + (i / 3) as f32 * third, third, depth - 1);
        }
    }
    let mut drawing = Drawing::default();
    drawing.fill(square(0., 0., 1.), Tint::At(0.));
    cut(&mut drawing, 0., 0., 1., p[0] as usize);
    drawing
}

fn square(x: f32, y: f32, size: f32) -> [[f32; 2]; 4] {
    [[x, y], [x + size, y], [x + size, y + size], [x, y + size]]
}

/// Lines are drawn in parts of this many points, so that their color can change and hidden parts are skipped.
const PART: usize = 128;

struct Part {
    piece: Piece,
    color: [u8; 3],
    /// Top and bottom in pixels.
    reach: (f32, f32),
}

pub fn render(drawing: &Drawing, view: View, canvas: &Canvas, palette: &Palette, cancel: &AtomicBool) -> Option<Picture> {
    let (low, high) = drawing.bounds();
    let projection = Projection::new(low, high, view, canvas);
    let points: Vec<[f32; 2]> = drawing.points.par_iter().map(|p| projection.to_pixel(p.map(f64::from)).map(|v| v as f32)).collect();
    let parts = visible_parts(drawing, &points, projection.scale as f32, canvas, palette);
    let [r, g, b] = canvas.background;
    let bands = (rayon::current_num_threads() as u32 * 2).clamp(1, canvas.height);
    let band_height = canvas.height.div_ceil(bands);
    let stride = canvas.width as usize * 4;
    let mut pixels = vec![0; stride * canvas.height as usize];
    let done = pixels.par_chunks_mut(stride * band_height as usize).enumerate().map(|(i, out)| {
        let top = i as f32 * band_height as f32;
        let mut pixmap = Pixmap::new(canvas.width, (out.len() / stride) as u32)?;
        pixmap.fill(Color::from_rgba8(r, g, b, 255));
        let bottom = top + pixmap.height() as f32;
        for part in parts.iter().filter(|p| p.reach.1 >= top && p.reach.0 <= bottom) {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            draw_part(&mut pixmap, part, &points, projection.scale as f32, top);
        }
        // tiny-skia keeps red first.
        for (to, from) in out.chunks_exact_mut(4).zip(pixmap.data().chunks_exact(4)) {
            to.copy_from_slice(&[from[2], from[1], from[0], 255]);
        }
        Some(())
    });
    done.collect::<Option<Vec<()>>>()?;
    (!cancel.load(Ordering::Relaxed)).then_some(Picture { pixels, width: canvas.width, height: canvas.height, fit: projection.fit })
}

fn visible_parts(drawing: &Drawing, points: &[[f32; 2]], scale: f32, canvas: &Canvas, palette: &Palette) -> Vec<Part> {
    let mut parts = Vec::new();
    let all = points.len().max(2) as f64;
    let mut add = |piece: Piece, from: usize, to: usize, tint: Tint, extra: f32| {
        let start = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        let (left, top, right, bottom) = points[from..to].iter().fold(start, |b, p| (b.0.min(p[0]), b.1.min(p[1]), b.2.max(p[0]), b.3.max(p[1])));
        if right + extra < 0. || bottom + extra < 0. || left - extra > canvas.width as f32 || top - extra > canvas.height as f32 {
            return;
        }
        let color = match tint {
            Tint::At(t) => palette.at(t.into()),
            Tint::Along => palette.at(from as f64 / all),
            Tint::Background => canvas.background,
        };
        parts.push(Part { piece, color, reach: (top - extra, bottom + extra) });
    };
    for piece in &drawing.pieces {
        match *piece {
            Piece::Fill { from, to, tint } => add(*piece, from, to, tint, 1.),
            Piece::Line { from, to, width, tint } => {
                let mut start = from;
                while start + 1 < to {
                    let end = (start + PART + 1).min(to);
                    add(Piece::Line { from: start, to: end, width, tint }, start, end, tint, width * scale / 2. + 1.);
                    start = end - 1;
                }
            }
        }
    }
    parts
}

fn draw_part(pixmap: &mut Pixmap, part: &Part, points: &[[f32; 2]], scale: f32, top: f32) {
    let [r, g, b] = part.color;
    let mut paint = Paint { anti_alias: true, ..Paint::default() };
    paint.set_color_rgba8(r, g, b, 255);
    let (from, to) = match part.piece {
        Piece::Line { from, to, .. } | Piece::Fill { from, to, .. } => (from, to),
    };
    let mut path = PathBuilder::with_capacity(to - from + 2, to - from + 1);
    path.move_to(points[from][0], points[from][1] - top);
    points[from + 1..to].iter().for_each(|p| path.line_to(p[0], p[1] - top));
    if let Piece::Line { width, .. } = part.piece {
        let Some(path) = path.finish() else { return };
        // Hairlines when the steps get close to each other, or the curve turns into a solid area.
        let step = (points[from + 1][0] - points[from][0]).hypot(points[from + 1][1] - points[from][1]);
        let width = if width > 0. { (width * scale).max(0.6) } else { (step * 0.25).clamp(0.8, 3.) };
        let stroke = Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    } else {
        path.close();
        let Some(path) = path.finish() else { return };
        pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_are_counted() {
        assert_eq!(tree(&[5., 25., 0.7]).pieces.len(), 31);
        assert_eq!(pythagoras(&[5., 45.]).pieces.len(), 31);
        assert_eq!(cantor(&[4.]).pieces.len(), 15);
        assert_eq!(triangle(&[4.]).pieces.len(), 81);
        assert_eq!(carpet(&[3.]).pieces.len(), 1 + 1 + 8 + 64);
    }

    #[test]
    fn the_squares_of_a_pythagoras_tree_meet() {
        let drawing = pythagoras(&[2., 45.]);
        let square = |i: usize| &drawing.points[i * 4..i * 4 + 4];
        let area = |s: &[[f32; 2]]| (s[1][0] - s[0][0]).powi(2) + (s[1][1] - s[0][1]).powi(2);
        assert!((area(square(1)) + area(square(2)) - area(square(0))).abs() < 1e-5);
        assert_eq!((square(1)[0], square(2)[1]), (square(0)[3], square(0)[2]));
    }
}
