//! Paints the panels of a trace: bars, tables, boards and mazes.

use super::paint::{Align, Pen};
use super::roles;
use crate::theme::Palette;
use algo_game::maze::tile;
use algo_steps::Role;
use algo_steps::trace::{Cell, Look, Panel, Playback};
use gpui_kit::{App, Bounds, Hsla, Pixels, Window, fill, point, px, size, transparent_black};

const MARGIN: f32 = 16.;
const GAP: f32 = 14.;
const TITLE: f32 = 22.;
const HEADS: f32 = 18.;
const LARGEST_CELL: f32 = 44.;
const TEXT: f32 = 15.;
const SMALL_TEXT: f32 = 12.;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Values,
    /// The numbers are the ones of [`tile`].
    Maze,
}

/// How large the cells of all tables are, and how much room the bars get.
#[derive(Debug, PartialEq)]
struct Layout {
    cell: f32,
    /// In front of every row.
    heads: f32,
    bars: f32,
}

/// `tables` are the rows and columns, `fixed` is the height of titles and gaps.
fn layout([w, h]: [f32; 2], tables: &[(usize, usize)], bars: usize, heads: f32, fixed: f32) -> Layout {
    let columns = tables.iter().map(|t| t.1).max().unwrap_or(1).max(1);
    let rows = tables.iter().map(|t| t.0).sum::<usize>().max(1);
    let free = (h - fixed).max(0.);
    // Next to bars, tables are secondary.
    let share = if bars > 0 { 0.45 } else { 1. };
    let cell = ((w - heads) / columns as f32).min(free * share / rows as f32).clamp(1., LARGEST_CELL);
    let used = if tables.is_empty() { 0. } else { cell * rows as f32 };
    Layout { cell, heads, bars: if bars == 0 { 0. } else { (free - used) / bars as f32 } }
}

pub fn paint(playback: &Playback, kind: Kind, bounds: Bounds<Pixels>, p: &Palette, window: &mut Window, cx: &mut App) {
    let trace = playback.trace().clone();
    let mut pen = Pen { window, cx };
    let area = [bounds.size.width, bounds.size.height].map(|s| f32::from(s) - 2. * MARGIN);
    if area[0] < 20. || area[1] < 20. {
        return;
    }
    let is_titled = kind == Kind::Values && (trace.panels.len() > 1 || trace.panels.iter().any(|panel| panel.look == Look::Grid));
    let title = |text: &str| if is_titled && !text.is_empty() { TITLE } else { 0. };
    let mut fixed = GAP * (trace.panels.len() - 1) as f32;
    let (mut tables, mut heads, mut bars) = (Vec::new(), 0f32, 0);
    for panel in &trace.panels {
        fixed += title(panel.title);
        match panel.look {
            Look::Bars => bars += 1,
            Look::Grid => {
                tables.push((panel.rows(), panel.columns));
                fixed += if panel.column_heads.is_empty() { 0. } else { HEADS };
                heads = panel.row_heads.iter().fold(heads, |most, head| most.max(pen.width(head, SMALL_TEXT) + 10.));
            }
        }
    }
    let layout = layout(area, &tables, bars, heads.min(area[0] * 0.4), fixed);
    let widest = tables.iter().map(|t| t.1 as f32 * layout.cell).fold(0., f32::max) + layout.heads;
    let left = if bars > 0 { bounds.left() + px(MARGIN) } else { bounds.left() + px(MARGIN + (area[0] - widest) / 2.) };
    let tall = fixed + tables.iter().map(|t| t.0 as f32 * layout.cell).sum::<f32>() + layout.bars * bars as f32;
    let mut top = bounds.top() + px(MARGIN + ((area[1] - tall) / 2.).max(0.));
    let highest = trace.panels.iter().take(1).flat_map(|panel| &panel.cells).map(number).fold(1, i32::max);
    let marks = trace.marks(playback.at());
    for (i, panel) in trace.panels.iter().enumerate() {
        let cells = playback.cells(i);
        let mut roles = vec![Role::Plain; cells.len()];
        for mark in marks.iter().filter(|m| m.panel as usize == i) {
            let to = (mark.to as usize).min(roles.len());
            roles[(mark.from as usize).min(to)..to].fill(mark.role);
        }
        if title(panel.title) > 0. {
            pen.text(panel.title, 13., p.muted, point(left, top + px(TITLE / 2. - 3.)), Align::Left, area[0]);
            top += px(TITLE);
        }
        match (panel.look, kind) {
            (Look::Bars, _) => {
                let place = Bounds::new(point(bounds.left() + px(MARGIN), top), size(px(area[0]), px(layout.bars)));
                paint_bars(cells, &roles, highest, place, p, &mut pen);
                top += px(layout.bars);
            }
            (Look::Grid, Kind::Maze) => {
                paint_maze(cells, &roles, panel.columns, point(left, top), layout.cell, p, &mut pen);
                top += px(panel.rows() as f32 * layout.cell);
            }
            (Look::Grid, Kind::Values) => {
                let origin = point(left + px(layout.heads), top + px(if panel.column_heads.is_empty() { 0. } else { HEADS }));
                let cell = layout.cell;
                for (c, head) in panel.column_heads.iter().enumerate() {
                    pen.text(head, SMALL_TEXT, p.muted, point(origin.x + px((c as f32 + 0.5) * cell), top + px(HEADS / 2.)), Align::Center, cell - 1.);
                }
                for (r, head) in panel.row_heads.iter().enumerate() {
                    pen.text(head, SMALL_TEXT, p.muted, point(origin.x - px(8.), origin.y + px((r as f32 + 0.5) * cell)), Align::Right, layout.heads - 8.);
                }
                paint_table(panel, cells, &roles, origin, cell, p, &mut pen);
                top = origin.y + px(panel.rows() as f32 * cell);
            }
        }
        top += px(GAP);
    }
}

fn number(cell: &Cell) -> i32 {
    if let Cell::Num(n) = cell { *n } else { 0 }
}

fn paint_bars(cells: &[Cell], roles: &[Role], highest: i32, bounds: Bounds<Pixels>, p: &Palette, pen: &mut Pen) {
    let highest = cells.iter().map(number).fold(highest, i32::max) as f32;
    let step = f32::from(bounds.size.width) / cells.len().max(1) as f32;
    let step = step.min(60.);
    let left = bounds.left() + (bounds.size.width - px(step * cells.len() as f32)) / 2.;
    let gap = if step >= 5. { (step * 0.18).min(5.) } else { 0. };
    let numbers = step >= 18.;
    let room = f32::from(bounds.size.height) - if numbers { 18. } else { 0. };
    for (i, (cell, role)) in cells.iter().zip(roles).enumerate() {
        let value = number(cell);
        if matches!(cell, Cell::Empty) {
            continue;
        }
        let height = (value.max(0) as f32 / highest * room).max(1.);
        let bar = Bounds::new(point(left + px(i as f32 * step + gap / 2.), bounds.bottom() - px(height)), size(px(step - gap), px(height)));
        let radius = if step >= 8. { px(2.) } else { px(0.) };
        pen.window.paint_quad(fill(bar, roles::color(*role, p.dark)).corner_radii(radius));
        if numbers {
            pen.text(&value.to_string(), SMALL_TEXT, p.muted, point(bar.center().x, bar.top() - px(9.)), Align::Center, step - 1.);
        }
    }
}

fn paint_table(panel: &Panel, cells: &[Cell], roles: &[Role], origin: gpui_kit::Point<Pixels>, cell: f32, p: &Palette, pen: &mut Pen) {
    let columns = panel.columns.max(1);
    let rows = cells.len().div_ceil(columns);
    let text = (cell * 0.42).min(TEXT);
    // Lines between small cells would cover them.
    let line = if cell >= 7. { 1. } else { 0. };
    if line > 0. {
        let ground = Bounds::new(origin - point(px(1.), px(1.)), size(px(columns as f32 * cell + 1.), px(rows as f32 * cell + 1.)));
        pen.rect(ground, p.border);
    }
    for (i, (value, role)) in cells.iter().zip(roles).enumerate() {
        let (r, c) = (i / columns, i % columns);
        let place = Bounds::new(origin + point(px(c as f32 * cell), px(r as f32 * cell)), size(px(cell - line), px(cell - line)));
        let color = roles::color(*role, p.dark);
        let (ground, ink) = match role {
            Role::Plain => (p.surface, p.text),
            Role::Faint => (p.surface_alt, p.faint),
            Role::Range => (tint(p.surface, color, 0.3), p.text),
            _ => (color, roles::on(*role, p.dark)),
        };
        pen.rect(place, ground);
        if text >= 5.5 && *value != Cell::Empty {
            pen.text(&value.to_string(), if matches!(value, Cell::Char('♛')) { cell * 0.7 } else { text }, ink, place.center(), Align::Center, cell - 4.);
        }
    }
    if panel.block > 0 {
        let [wide, tall] = [columns, rows].map(|n| px(n as f32 * cell + 1.));
        let at = |i: usize| px(i as f32 * cell - 1.5);
        for c in (0..=columns).step_by(panel.block) {
            pen.rect(Bounds::new(origin + point(at(c), px(-1.)), size(px(2.), tall)), p.muted);
        }
        for r in (0..=rows).step_by(panel.block) {
            pen.rect(Bounds::new(origin + point(px(-1.), at(r)), size(wide, px(2.))), p.muted);
        }
    }
}

pub fn tint(ground: Hsla, color: Hsla, share: f32) -> Hsla {
    ground.blend(color.opacity(share))
}

fn maze_color(code: i32, p: &Palette) -> Hsla {
    match code {
        tile::WALL => tint(p.surface, p.text, 0.62),
        tile::ROAD => p.surface_alt,
        tile::SEEN => tint(p.surface, roles::color(Role::Range, p.dark), 0.5),
        tile::PATH => roles::color(Role::Best, p.dark),
        tile::FOG => tint(p.surface, p.text, 0.2),
        _ => transparent_black(),
    }
}

/// Neighbors of the same color are one rectangle: a large maze has ten thousand cells.
fn paint_maze(cells: &[Cell], roles: &[Role], columns: usize, origin: gpui_kit::Point<Pixels>, cell: f32, p: &Palette, pen: &mut Pen) {
    let columns = columns.max(1);
    for (r, (row, roles)) in cells.chunks(columns).zip(roles.chunks(columns)).enumerate() {
        let looks: Vec<(i32, Role)> = row.iter().map(number).zip(roles.iter().copied()).collect();
        let mut from = 0;
        for run in looks.chunk_by(|a, b| a == b) {
            let (code, role) = run[0];
            let color = if role == Role::Plain { maze_color(code, p) } else { roles::color(role, p.dark) };
            if color.a > 0. {
                let place = Bounds::new(origin + point(px(from as f32 * cell), px(r as f32 * cell)), size(px(run.len() as f32 * cell), px(cell)));
                pen.rect(place, color);
            }
            from += run.len();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_fits() {
        for (tables, bars) in [(vec![(9, 9)], 0), (vec![(1, 40), (3, 12)], 0), (vec![(101, 101)], 0), (vec![(2, 20)], 1), (vec![], 2)] {
            let l = layout([900., 500.], &tables, bars, 40., 60.);
            let height: f32 = tables.iter().map(|t| t.0 as f32 * l.cell).sum::<f32>() + bars as f32 * l.bars;
            assert!(height <= 440.01 && l.cell <= LARGEST_CELL, "{tables:?} {l:?}");
            assert!(tables.iter().all(|t| t.1 as f32 * l.cell + 40. <= 900.01), "{tables:?} {l:?}");
        }
        assert_eq!(layout([900., 500.], &[(9, 9)], 0, 0., 0.).cell, LARGEST_CELL);
    }
}
