//! Text and lines on a canvas.

use gpui_kit::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

pub struct Pen<'a> {
    pub window: &'a mut Window,
    pub cx: &'a mut App,
}

impl Pen<'_> {
    fn shape(&self, text: &str, size: f32, color: Hsla) -> ShapedLine {
        let run = TextRun { len: text.len(), font: font(".SystemUIFont"), color, background_color: None, underline: None, strikethrough: None };
        self.window.text_system().shape_line(text.to_string().into(), px(size), &[run], None)
    }

    pub fn width(&self, text: &str, size: f32) -> f32 {
        if text.is_empty() { 0. } else { self.shape(text, size, transparent_black()).width.into() }
    }

    /// One line, with its middle at the height of `at`. Text wider than `room` gets smaller.
    pub fn text(&mut self, text: &str, size: f32, color: Hsla, at: Point<Pixels>, align: Align, room: f32) {
        if text.is_empty() {
            return;
        }
        let mut size = size;
        let mut line = self.shape(text, size, color);
        let width = f32::from(line.width);
        if width > room {
            size *= room / width;
            if size < 5. {
                return;
            }
            line = self.shape(text, size, color);
        }
        let height = px(size * 1.3);
        let shift = match align {
            Align::Left => px(0.),
            Align::Center => line.width / 2.,
            Align::Right => line.width,
        };
        let _ = line.paint(at - point(shift, height / 2.), height, TextAlign::Left, None, self.window, self.cx);
    }

    pub fn rect(&mut self, bounds: Bounds<Pixels>, color: Hsla) {
        self.window.paint_quad(fill(bounds, color));
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stroke {
    pub color: Hsla,
    pub width: f32,
    pub dashed: bool,
}

/// Lines of the same look are painted together.
#[derive(Default)]
pub struct Lines {
    strokes: Vec<(Stroke, PathBuilder)>,
    heads: Vec<(Hsla, PathBuilder)>,
}

impl Lines {
    pub fn add(&mut self, stroke: Stroke, points: &[Point<Pixels>]) {
        let i = self.strokes.iter().position(|(s, _)| *s == stroke).unwrap_or_else(|| {
            let path = PathBuilder::stroke(px(stroke.width));
            let path = if stroke.dashed { path.dash_array(&[px(5.), px(4.)]) } else { path };
            self.strokes.push((stroke, path));
            self.strokes.len() - 1
        });
        let path = &mut self.strokes[i].1;
        if let [first, rest @ ..] = points {
            path.move_to(*first);
            rest.iter().for_each(|p| path.line_to(*p));
        }
    }

    /// A line whose end is an arrow head of the given length.
    pub fn arrow(&mut self, stroke: Stroke, from: Point<Pixels>, to: Point<Pixels>, head: f32) {
        let (dx, dy) = (f32::from(to.x - from.x), f32::from(to.y - from.y));
        let length = dx.hypot(dy);
        if length < 0.5 {
            return;
        }
        let head = head.min(length);
        let (x, y) = (dx / length, dy / length);
        let base = to - point(px(x * head), px(y * head));
        self.add(stroke, &[from, base]);
        let side = point(px(-y * head * 0.42), px(x * head * 0.42));
        let i = self.heads.iter().position(|(c, _)| *c == stroke.color).unwrap_or_else(|| {
            self.heads.push((stroke.color, PathBuilder::fill()));
            self.heads.len() - 1
        });
        let path = &mut self.heads[i].1;
        path.move_to(to);
        path.line_to(base + side);
        path.line_to(base - side);
        path.close();
    }

    pub fn paint(self, window: &mut Window) {
        let strokes = self.strokes.into_iter().map(|(s, path)| (s.color, path));
        for (color, path) in strokes.chain(self.heads) {
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        }
    }
}
