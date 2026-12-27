//! Fractals that color every point of the plane by how long a formula takes to leave (or to settle).

use crate::palette::Palette;
use crate::{Canvas, Picture, Projection, View};
use rayon::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Copy)]
pub enum Escape {
    Mandelbrot,
    Julia,
    BurningShip,
    Newton,
}

/// Far beyond 2, where every point leaves, so that the smooth count has no visible steps.
const FAR: f64 = 1e4;
const INSIDE: [f64; 3] = [6., 6., 10.];

/// Repeats z² + c. `None` if the point never leaves, else a count without steps.
fn count(mut x: f64, mut y: f64, cx: f64, cy: f64, most: u32, fold: bool) -> Option<f64> {
    // A point that comes back to where it was will never leave.
    let (mut old_x, mut old_y) = (x, y);
    let mut check = 8;
    for i in 0..most {
        if fold {
            (x, y) = (x.abs(), y.abs());
        }
        let (xx, yy) = (x * x, y * y);
        if xx + yy > FAR {
            return Some(f64::from(i) + 1. - ((xx + yy).ln() * 0.5).log2());
        }
        (x, y) = (xx - yy + cx, 2. * x * y + cy);
        if x == old_x && y == old_y {
            return None;
        }
        if i == check {
            (old_x, old_y) = (x, y);
            check *= 2;
        }
    }
    None
}

/// Points in the two largest parts of the Mandelbrot set never leave; they would take the longest to find out.
fn in_main_parts(x: f64, y: f64) -> bool {
    let q = (x - 0.25).powi(2) + y * y;
    q * (q + (x - 0.25)) <= 0.25 * y * y || (x + 1.).powi(2) + y * y <= 0.0625
}

fn newton(mut x: f64, mut y: f64, degree: i32) -> Option<(usize, u32)> {
    const MOST: u32 = 60;
    let n = f64::from(degree);
    for i in 0..MOST {
        if x * x + y * y < 1e-24 {
            return None;
        }
        // zⁿ⁻¹ by multiplication: with angles and radii it took many times as long.
        let (mut power_x, mut power_y) = (x, y);
        for _ in 2..degree {
            (power_x, power_y) = (power_x * x - power_y * y, power_x * y + power_y * x);
        }
        let size = power_x * power_x + power_y * power_y;
        // z − (zⁿ − 1) / (n zⁿ⁻¹) = ((n − 1) z + 1 / zⁿ⁻¹) / n
        let (new_x, new_y) = (((n - 1.) * x + power_x / size) / n, ((n - 1.) * y - power_y / size) / n);
        let moved = (new_x - x).powi(2) + (new_y - y).powi(2);
        (x, y) = (new_x, new_y);
        if moved < 1e-10 {
            let root = (y.atan2(x) / std::f64::consts::TAU * n).round().rem_euclid(n);
            return Some((root as usize, i));
        }
    }
    None
}

fn color(escape: Escape, params: &[f64], [x, y]: [f64; 2], palette: &Palette) -> [f64; 3] {
    let bands = |count: Option<f64>| count.map_or(INSIDE, |n| palette.around(n.max(0.).sqrt() * 0.11).map(f64::from));
    // y points down in pictures, but up in the plane.
    match escape {
        Escape::Mandelbrot => {
            if in_main_parts(x, y) {
                return INSIDE;
            }
            bands(count(0., 0., x, -y, params[0] as u32, false))
        }
        Escape::Julia => bands(count(x, -y, params[0], params[1], params[2] as u32, false)),
        // Conventionally shown with the ship upright, which is with y pointing down.
        Escape::BurningShip => bands(count(0., 0., x, y, params[0] as u32, true)),
        Escape::Newton => newton(x, -y, params[0] as i32).map_or(INSIDE, |(root, steps)| {
            let shade = 1. / (1. + f64::from(steps) * 0.09);
            palette.around(root as f64 / params[0]).map(|c| (f64::from(c) * 0.9 + 25.) * shade.max(0.2))
        }),
    }
}

pub fn render(escape: Escape, params: &[f64], view: View, canvas: &Canvas, palette: &Palette, cancel: &AtomicBool) -> Option<Picture> {
    let (low, high) = match escape {
        Escape::Mandelbrot => ([-2.1, -1.2], [0.7, 1.2]),
        Escape::Julia => ([-1.7, -1.2], [1.7, 1.2]),
        Escape::BurningShip => ([-2.3, -1.9], [1.5, 0.7]),
        Escape::Newton => ([-2., -1.5], [2., 1.5]),
    };
    let projection = Projection::new(low, high, view, canvas);
    let samples = canvas.samples.clamp(1, 4);
    let width = canvas.width as usize;
    let mut pixels = vec![255; width * canvas.height as usize * 4];
    pixels.par_chunks_mut(width * 4).enumerate().for_each(|(row, line)| {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        for (column, pixel) in line.chunks_exact_mut(4).enumerate() {
            let mut sum = [0.; 3];
            for sample in 0..samples * samples {
                let inside = |i: u32| (f64::from(i) + 0.5) / f64::from(samples);
                let at = projection.to_world([column as f64 + inside(sample % samples), row as f64 + inside(sample / samples)]);
                let color = color(escape, params, at, palette);
                (0..3).for_each(|i| sum[i] += color[i]);
            }
            let [r, g, b] = sum.map(|s| (s / f64::from(samples * samples)).round().clamp(0., 255.) as u8);
            pixel[..3].copy_from_slice(&[b, g, r]);
        }
    });
    (!cancel.load(Ordering::Relaxed)).then_some(Picture { pixels, width: canvas.width, height: canvas.height, fit: projection.fit })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_points_are_inside_or_outside() {
        let inside = |x, y| count(0., 0., x, y, 5000, false).is_none();
        assert!(inside(0., 0.) && inside(-1., 0.) && inside(-0.1, 0.75) && inside(-2., 0.));
        assert!(!inside(0.3, 0.) && !inside(1., 1.) && !inside(-2.01, 0.));
        for (x, y) in [(0.24, 0.), (-0.7, 0.1), (-1.1, 0.1), (0.26, 0.), (-0.7, 0.4)] {
            assert!(!in_main_parts(x, y) || inside(x, y));
        }
    }

    #[test]
    fn newton_settles_on_the_nearest_root() {
        for degree in 3..=8 {
            for root in 0..degree {
                let angle = f64::from(root) / f64::from(degree) * std::f64::consts::TAU;
                assert_eq!(newton(angle.cos() * 1.1, angle.sin() * 1.1, degree).map(|r| r.0), Some(root as usize));
            }
        }
        assert_eq!(newton(0., 0., 3), None);
    }
}
