//! Fractals drawn point by point by a random walk.

use crate::palette::Palette;
use crate::{Canvas, Picture, Projection, View};
use rayon::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

#[derive(Debug, Clone, Copy)]
pub enum Cloud {
    Fern,
    Chaos,
}

const WALKERS: u64 = 32;

/// Small and fast; each walker has its own.
struct Random(u64);

impl Random {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Barnsley's fern: share of the steps, and the map x' = ax + by + e, y' = cx + dy + f. y points up here.
const FERN: [(f64, [f64; 6]); 4] = [
    (0.01, [0., 0., 0., 0.16, 0., 0.]),
    (0.86, [0.85, 0.04, -0.04, 0.85, 0., 1.6]),
    (0.93, [0.2, -0.26, 0.23, 0.22, 0., 1.6]),
    (1., [-0.15, 0.28, 0.26, 0.24, 0., 0.44]),
];

fn walk(cloud: Cloud, params: &[f64], at: &mut [f64; 2], random: &mut Random) {
    let choice = random.next();
    match cloud {
        Cloud::Fern => {
            let [a, b, c, d, e, f] = FERN.iter().find(|(share, _)| choice < *share).map_or(FERN[1].1, |m| m.1);
            *at = [a * at[0] + b * at[1] + e, c * at[0] + d * at[1] + f];
        }
        Cloud::Chaos => {
            let corners = params[0];
            let angle = (choice * corners).floor() / corners * std::f64::consts::TAU + std::f64::consts::FRAC_PI_2;
            let corner = [angle.cos(), angle.sin()];
            *at = [0, 1].map(|i| at[i] + (corner[i] - at[i]) * params[1]);
        }
    }
}

pub fn render(cloud: Cloud, params: &[f64], view: View, canvas: &Canvas, palette: &Palette, cancel: &AtomicBool) -> Option<Picture> {
    let (low, high, points) = match cloud {
        Cloud::Fern => ([-2.2, -10.], [2.7, 0.], params[0]),
        Cloud::Chaos => ([-1., -1.], [1., 1.], params[2]),
    };
    let projection = Projection::new(low, high, view, canvas);
    // Most points fall outside a zoomed view.
    let per_walker = (points * 10_000. * view.zoom.clamp(1., 8.)) as u64 / WALKERS;
    let (width, height) = (canvas.width as usize, canvas.height as usize);
    let hits: Vec<AtomicU32> = (0..width * height).map(|_| AtomicU32::new(0)).collect();
    (0..WALKERS).into_par_iter().for_each(|walker| {
        let mut random = Random(0x9E37_79B9_7F4A_7C15u64.wrapping_mul(walker + 1));
        let mut at = [0.; 2];
        for i in 0..per_walker + 20 {
            if i % 65_536 == 0 && cancel.load(Ordering::Relaxed) {
                return;
            }
            walk(cloud, params, &mut at, &mut random);
            if i < 20 {
                continue;
            }
            let [x, y] = projection.to_pixel([at[0], -at[1]]);
            if x >= 0. && y >= 0. && x < width as f64 && y < height as f64 {
                hits[y as usize * width + x as usize].fetch_add(1, Ordering::Relaxed);
            }
        }
    });
    if cancel.load(Ordering::Relaxed) {
        return None;
    }
    // The brightest pixels are few; what counts as full is what most of the drawing reaches.
    let hits: Vec<u32> = hits.into_iter().map(AtomicU32::into_inner).collect();
    let (sum, count) = hits.iter().filter(|h| **h > 0).fold((0u64, 0u64), |(sum, count), h| (sum + u64::from(*h), count + 1));
    let full = (sum as f64 / count.max(1) as f64 * 1.5 + 1.).ln().max(1e-9);
    let mut pixels = vec![255; width * height * 4];
    pixels.par_chunks_mut(width * 4).enumerate().for_each(|(row, line)| {
        for (column, pixel) in line.chunks_exact_mut(4).enumerate() {
            let hit = hits[row * width + column];
            let share = (f64::from(hit + 1).ln() / full).min(1.);
            let tint = palette.at(1. - row as f64 / height as f64);
            for i in 0..3 {
                let back = f64::from(canvas.background[2 - i]);
                pixel[i] = (back + (f64::from(tint[2 - i]) - back) * share).round() as u8;
            }
        }
    });
    Some(Picture { pixels, width: canvas.width, height: canvas.height, fit: projection.fit })
}
