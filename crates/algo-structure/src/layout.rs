//! Places the nodes of a tree: parents over the middle of their children, subtrees as close as they fit.

const GAP: f32 = 0.2;
/// Between a node and its child.
const LEVEL: f32 = 1.3;

/// How far a subtree reaches to both sides, for each level.
type Outline = Vec<(f32, f32)>;

/// `children` gives the places below a node; an empty place keeps an only child on its side.
pub fn tidy(root: usize, children: &impl Fn(usize) -> Vec<Option<usize>>, width: &impl Fn(usize) -> f32) -> Vec<(usize, [f32; 2])> {
    let mut placed = Vec::new();
    place(root, 0, children, width, &mut placed);
    placed
}

/// Adds the subtree with its root at x = 0.
fn place(node: usize, depth: usize, children: &impl Fn(usize) -> Vec<Option<usize>>, width: &impl Fn(usize) -> f32, placed: &mut Vec<(usize, [f32; 2])>) -> Outline {
    let half = width(node) / 2.;
    placed.push((node, [0., depth as f32 * LEVEL]));
    let slots = children(node);
    if slots.iter().all(Option::is_none) {
        return vec![(-half, half)];
    }
    let first = placed.len();
    let mut together: Outline = Vec::new();
    // Where each child starts in `placed`, and how far right it goes.
    let mut shifts: Vec<(usize, f32)> = Vec::new();
    for child in slots {
        let start = placed.len();
        let outline = child.map_or(vec![(0., 0.)], |c| place(c, depth + 1, children, width, placed));
        let shift = together.iter().zip(&outline).map(|(a, b)| a.1 - b.0 + GAP).fold(f32::NEG_INFINITY, f32::max);
        let shift = if shift.is_finite() { shift } else { 0. };
        shifts.push((start, shift));
        for (level, (left, right)) in outline.into_iter().enumerate() {
            match together.get_mut(level) {
                Some(row) => row.1 = right + shift,
                None => together.push((left + shift, right + shift)),
            }
        }
    }
    let middle = shifts.last().map_or(0., |s| s.1) / 2.;
    for i in (first..placed.len()).rev() {
        let shift = shifts.iter().rev().find(|(start, _)| *start <= i).map_or(0., |s| s.1);
        placed[i].1[0] += shift - middle;
    }
    let below = together.into_iter().map(|(left, right)| (left - middle, right - middle));
    std::iter::once((-half, half)).chain(below).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_overlaps_and_parents_are_centered() {
        // A complete tree with three children per node.
        let children = |n: usize| if n < 13 { (1..=3).map(|i| Some(3 * n + i)).collect() } else { Vec::new() };
        let placed = tidy(0, &children, &|_| 0.8);
        assert_eq!(placed.len(), 40);
        let at = |n: usize| placed.iter().find(|p| p.0 == n).unwrap().1;
        for (n, [x, y]) in &placed {
            assert!(placed.iter().all(|(m, [u, v])| m == n || v != y || (x - u).abs() > 0.99));
            if *n < 13 {
                assert!((at(3 * n + 2)[0] - x).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn an_only_child_stays_on_its_side() {
        let placed = tidy(0, &|n| if n == 0 { vec![Some(1), None] } else { Vec::new() }, &|_| 0.8);
        assert!(placed[1].1[0] < placed[0].1[0]);
        let placed = tidy(0, &|n| if n == 0 { vec![None, Some(1)] } else { Vec::new() }, &|_| 0.8);
        assert!(placed[1].1[0] > placed[0].1[0]);
    }
}
