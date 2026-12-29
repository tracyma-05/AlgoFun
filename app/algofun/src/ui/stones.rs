//! The board and the stones of five in a row and Go.

use super::cells::tint;
use super::grid::{Grid, disc, ring};
use super::roles;
use crate::theme::Palette;
use algo_steps::Role as Mark;
use gpui_kit::*;

/// How wide a stone is, in cells.
const STONE: f32 = 0.86;

/// Lines that cross in the middle of the cells. `stars` are rows and columns of the marked ones.
pub fn board(grid: &Grid, side: usize, stars: &[usize], p: &Palette, window: &mut Window) {
    let cell = grid.cell;
    let center = |at: usize| grid.place(at).center();
    let ground = Bounds::from_corners(grid.place(0).origin, grid.place(side * side - 1).bottom_right());
    window.paint_quad(fill(ground, tint(p.surface, roles::color(Mark::Best, p.dark), 0.35)).corner_radii(px(6.)));
    let length = px(cell * (side - 1) as f32);
    for i in 0..side {
        window.paint_quad(fill(Bounds::new(center(i * side), size(length, px(1.))), p.muted));
        window.paint_quad(fill(Bounds::new(center(i), size(px(1.), length)), p.muted));
    }
    stars.iter().for_each(|at| window.paint_quad(disc(center(*at), (cell * 0.16).max(3.), p.muted)));
}

/// Black has 0, white 1. A faded stone is one that was taken off at the end.
pub fn stone(grid: &Grid, at: usize, player: usize, is_faded: bool, p: &Palette, window: &mut Window) {
    let ink = [roles::color(Mark::Black, false), roles::on(Mark::Black, false)][player];
    let ink = if is_faded { ink.opacity(0.35) } else { ink };
    window.paint_quad(quad(around(grid, at), px(grid.cell * STONE / 2.), ink, px(1.), p.muted, BorderStyle::default()));
}

/// Marks the last stone.
pub fn last(grid: &Grid, at: usize, player: usize, window: &mut Window) {
    window.paint_quad(disc(grid.place(at).center(), grid.cell * 0.24, roles::color(Mark::Active, player == 0)));
}

/// Marks a stone that won.
pub fn winner(grid: &Grid, at: usize, p: &Palette, window: &mut Window) {
    window.paint_quad(ring(around(grid, at), grid.cell * STONE / 2., (grid.cell * 0.1).max(2.), roles::color(Mark::Done, p.dark)));
}

/// Marks a cell that the computer thought about.
pub fn thought(grid: &Grid, at: usize, p: &Palette, window: &mut Window) {
    window.paint_quad(disc(grid.place(at).center(), grid.cell * 0.32, roles::color(Mark::Range, p.dark)));
}

fn around(grid: &Grid, at: usize) -> Bounds<Pixels> {
    Bounds::centered_at(grid.place(at).center(), size(px(grid.cell * STONE), px(grid.cell * STONE)))
}
