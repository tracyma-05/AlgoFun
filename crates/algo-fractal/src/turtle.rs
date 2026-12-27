//! Lindenmayer systems: rules that replace letters, and a turtle that draws the result.

use crate::geometry::{Drawing, Piece, Tint};

pub struct System {
    start: &'static str,
    rules: &'static [(char, &'static str)],
    /// In degrees.
    angle: f64,
    /// Where the turtle looks at first, in degrees from the right, upwards.
    heading: f64,
    /// Letters that draw a line; other letters only guide the rules.
    draws: &'static str,
    /// How much shorter a step is one level deeper.
    shrink: f64,
}

pub const KOCH_CURVE: System = System { start: "F", rules: &[('F', "F+F--F+F")], angle: 60., heading: 0., draws: "F", shrink: 1. / 3. };
pub const KOCH_SNOWFLAKE: System = System { start: "F--F--F", ..KOCH_CURVE };
pub const HILBERT: System = System { start: "A", rules: &[('A', "+BF-AFA-FB+"), ('B', "-AF+BFB+FA-")], angle: 90., heading: 0., draws: "F", shrink: 0.5 };
pub const PEANO: System = System {
    start: "X",
    rules: &[('X', "XFYFX+F+YFXFY-F-XFYFX"), ('Y', "YFXFY-F-XFYFX+F+YFXFY")],
    angle: 90.,
    heading: 90.,
    draws: "F",
    shrink: 1. / 3.,
};
pub const GOSPER: System = System { start: "A", rules: &[('A', "A-B--B+A++AA+B-"), ('B', "+A-BB--B-A++A+B")], angle: 60., heading: 0., draws: "AB", shrink: 0.378 };
pub const DRAGON: System = System { start: "FX", rules: &[('X', "X+YF+"), ('Y', "-FX-Y")], angle: 90., heading: 0., draws: "F", shrink: std::f64::consts::FRAC_1_SQRT_2 };
pub const LEVY: System = System { start: "F", rules: &[('F', "+F--F+")], angle: 45., heading: 0., draws: "F", shrink: std::f64::consts::FRAC_1_SQRT_2 };
pub const PLANT: System = System { start: "X", rules: &[('X', "F+[[X]-X]-F[-FX]+X"), ('F', "FF")], angle: 25., heading: 75., draws: "F", shrink: 0.5 };

struct Turtle<'a> {
    system: &'a System,
    turn: f64,
    step: f64,
    at: [f64; 2],
    heading: f64,
    saved: Vec<([f64; 2], f64)>,
    drawing: Drawing,
    /// The first point of the line being drawn.
    from: usize,
}

impl Turtle<'_> {
    fn end_line(&mut self) {
        let to = self.drawing.points.len();
        if to - self.from > 1 {
            self.drawing.pieces.push(Piece::Line { from: self.from, to, width: 0., tint: Tint::Along });
        } else {
            self.drawing.points.truncate(self.from);
        }
        self.from = self.drawing.points.len();
    }

    fn place(&mut self) {
        self.drawing.points.push(self.at.map(|v| v as f32));
    }

    fn walk(&mut self, letters: &str, depth: usize) {
        for c in letters.chars() {
            let rule = self.system.rules.iter().find(|(letter, _)| *letter == c && depth > 0);
            if let Some((_, rule)) = rule {
                self.walk(rule, depth - 1);
                continue;
            }
            match c {
                '+' => self.heading += self.turn,
                '-' => self.heading -= self.turn,
                '[' => self.saved.push((self.at, self.heading)),
                ']' => {
                    self.end_line();
                    if let Some((at, heading)) = self.saved.pop() {
                        (self.at, self.heading) = (at, heading);
                    }
                    self.place();
                }
                c if self.system.draws.contains(c) => {
                    let (sin, cos) = self.heading.sin_cos();
                    self.at = [self.at[0] + cos * self.step, self.at[1] - sin * self.step];
                    self.place();
                }
                _ => {}
            }
        }
    }
}

pub fn draw(system: &System, depth: f64, angle: Option<f64>) -> Drawing {
    let depth = depth as usize;
    let mut turtle = Turtle {
        system,
        turn: angle.unwrap_or(system.angle).to_radians(),
        step: system.shrink.powi(depth as i32),
        at: [0.; 2],
        heading: system.heading.to_radians(),
        saved: Vec::new(),
        drawing: Drawing::default(),
        from: 0,
    };
    turtle.place();
    turtle.walk(system.start, depth);
    turtle.end_line();
    turtle.drawing
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steps(system: &System, depth: usize) -> usize {
        draw(system, depth as f64, None).pieces.iter().map(|p| if let Piece::Line { from, to, .. } = p { to - from - 1 } else { 0 }).sum()
    }

    #[test]
    fn curves_have_the_expected_number_of_steps() {
        assert_eq!((steps(&KOCH_CURVE, 3), steps(&KOCH_SNOWFLAKE, 3)), (64, 192));
        assert_eq!((steps(&HILBERT, 4), steps(&PEANO, 3)), (255, 728));
        assert_eq!((steps(&GOSPER, 3), steps(&DRAGON, 9), steps(&LEVY, 8)), (343, 512, 256));
    }

    #[test]
    fn space_filling_curves_visit_every_place_once() {
        for (system, depth, side) in [(&HILBERT, 5, 32), (&PEANO, 3, 27)] {
            let drawing = draw(system, depth as f64, None);
            let step = system.shrink.powi(depth) as f32;
            let mut places: Vec<[i32; 2]> = drawing.points.iter().map(|p| p.map(|v| (v / step).round() as i32)).collect();
            places.sort_unstable();
            places.dedup();
            assert_eq!((drawing.points.len(), places.len()), (side * side, side * side));
        }
    }

    #[test]
    fn the_plant_grows_upwards() {
        let drawing = draw(&PLANT, 5., None);
        let (low, high) = drawing.points.iter().fold((0f32, 0f32), |(low, high), p| (low.min(p[1]), high.max(p[1])));
        assert!(-low > 10. * high);
    }
}
