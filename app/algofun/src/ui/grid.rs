//! What the games on a board of squares have in common.

use super::stage::toolbar;
use crate::theme::Palette;
use gpui_kit::prelude::*;
use gpui_kit::*;

const MARGIN: f32 = 16.;

/// Where the squares are, for painting and for the mouse.
#[derive(Clone, Copy, Default)]
pub struct Grid {
    origin: Point<Pixels>,
    pub cell: f32,
    rows: usize,
    columns: usize,
}

impl Grid {
    /// As large as there is room for, in the middle.
    pub fn fit(bounds: Bounds<Pixels>, rows: usize, columns: usize, largest: f32) -> Self {
        let [w, h] = [bounds.size.width, bounds.size.height].map(|s| f32::from(s) - 2. * MARGIN);
        let cell = (w / columns as f32).min(h / rows as f32).clamp(1., largest);
        let origin = bounds.center() - point(px(cell * columns as f32 / 2.), px(cell * rows as f32 / 2.));
        Self { origin, cell, rows, columns }
    }

    pub fn place(&self, at: usize) -> Bounds<Pixels> {
        let corner = self.origin + point(px((at % self.columns) as f32 * self.cell), px((at / self.columns) as f32 * self.cell));
        Bounds::new(corner, size(px(self.cell), px(self.cell)))
    }

    pub fn at(&self, place: Point<Pixels>) -> Option<usize> {
        let from = place - self.origin;
        let [column, row] = [from.x, from.y].map(|d| (f32::from(d) / self.cell.max(1.)).floor());
        ((0. ..self.columns as f32).contains(&column) && (0. ..self.rows as f32).contains(&row)).then(|| row as usize * self.columns + column as usize)
    }
}

/// Where an arrow key leads on a square board, or `None` for another key.
pub fn moved(cursor: usize, key: &str, side: usize) -> Option<usize> {
    moved_on(cursor, key, side, side)
}

/// Like [`moved`], for a board that is not square.
pub fn moved_on(cursor: usize, key: &str, rows: usize, columns: usize) -> Option<usize> {
    let (row, column) = (cursor / columns, cursor % columns);
    let (row, column) = match key {
        "left" => (row, column.saturating_sub(1)),
        "right" => (row, (column + 1).min(columns - 1)),
        "up" => (row.saturating_sub(1), column),
        "down" => ((row + 1).min(rows - 1), column),
        _ => return None,
    };
    Some(row * columns + column)
}

pub fn ring(place: Bounds<Pixels>, radius: f32, width: f32, color: Hsla) -> PaintQuad {
    quad(place, px(radius), transparent_black(), px(width), color, BorderStyle::default())
}

pub fn disc(center: Point<Pixels>, diameter: f32, color: Hsla) -> PaintQuad {
    fill(Bounds::centered_at(center, size(px(diameter), px(diameter))), color).corner_radii(px(diameter / 2.))
}

/// The buttons below a board.
pub fn pad(p: &Palette) -> Div {
    toolbar(p).border_b_0().border_t_1().py_2().gap_x_1p5().justify_center()
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` has a macro of the same name.
    use std::prelude::v1::test;

    #[test]
    fn every_square_is_found_where_it_is_painted() {
        let grid = Grid::fit(Bounds::new(point(px(30.), px(10.)), size(px(500.), px(400.))), 9, 7, 60.);
        assert!((0..63).all(|at| grid.at(grid.place(at).center()) == Some(at)));
        assert_eq!(grid.at(point(px(31.), px(11.))), None);
    }

    #[test]
    fn arrows_stay_on_the_board() {
        assert_eq!(["left", "right", "up", "down", "x"].map(|key| moved(0, key, 5)), [Some(0), Some(1), Some(0), Some(5), None]);
        assert_eq!(["left", "right", "up", "down"].map(|key| moved(24, key, 5)), [Some(23), Some(24), Some(19), Some(24)]);
        assert_eq!(["left", "right", "up", "down"].map(|key| moved_on(89, key, 10, 9)), [Some(88), Some(89), Some(80), Some(89)]);
    }
}
