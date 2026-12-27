//! Points in the plane: convex hulls and the closest pair.

use algo_steps::scene::{Edge, Frame, Node, Scene};
use algo_steps::{Legend, Rng, Role};

pub const MAX_POINTS: usize = 60;
/// Points lie between 0 and this, in units of a scene.
pub const SIZE: [f32; 2] = [14., 8.];
/// Ids of the ends of the dividing line.
const LINE: u32 = 1000;

pub struct Algorithm {
    pub id: &'static str,
    pub legend: Legend,
    run: fn(&mut Film) -> String,
}

const HULL: Legend = &[(Role::Active, "正在考虑"), (Role::Other, "上一个边界点"), (Role::Path, "目前的边界"), (Role::Best, "目前最外侧的点"), (Role::Fail, "凹进去，去掉"), (Role::Done, "凸包")];

pub const ALGORITHMS: &[Algorithm] = &[
    Algorithm { id: "plane.hull-andrew", legend: HULL, run: andrew },
    Algorithm { id: "plane.hull-jarvis", legend: HULL, run: jarvis },
    Algorithm {
        id: "plane.closest-pair",
        legend: &[(Role::Range, "当前部分"), (Role::Active, "正在比较"), (Role::Best, "目前最近的一对"), (Role::Pivot, "分割线"), (Role::Other, "分割线附近的点"), (Role::Done, "最近点对")],
        run: closest_pair,
    },
];

pub fn find(id: &str) -> Option<&'static Algorithm> {
    ALGORITHMS.iter().find(|a| a.id == id)
}

/// Points that are not too close to each other.
pub fn random(count: usize, seed: u64) -> Vec<[f32; 2]> {
    let mut rng = Rng::new(seed);
    let mut points: Vec<[f32; 2]> = Vec::new();
    for _ in 0..count.min(MAX_POINTS) * 30 {
        if points.len() >= count.min(MAX_POINTS) {
            break;
        }
        let point = SIZE.map(|s| (rng.unit() as f32 * s * 100.).round() / 100.);
        if points.iter().all(|p| (p[0] - point[0]).hypot(p[1] - point[1]) > 0.35) {
            points.push(point);
        }
    }
    points
}

pub struct Film {
    points: Vec<[f32; 2]>,
    frames: Vec<Frame>,
}

pub fn scene(points: &[[f32; 2]]) -> Scene {
    Scene { nodes: points.iter().enumerate().map(|(i, p)| dot(i as u32, *p, Role::Plain)).collect(), edges: Vec::new() }
}

fn dot(id: u32, at: [f32; 2], role: Role) -> Node {
    Node { width: 0.26, ..Node::circle(id, at, "", role) }
}

impl Algorithm {
    pub fn run(&self, points: &[[f32; 2]]) -> Result<(Vec<Frame>, String), String> {
        if !(3..=MAX_POINTS).contains(&points.len()) {
            return Err(format!("需要 3–{MAX_POINTS} 个点，现在有 {} 个", points.len()));
        }
        let mut points = points.to_vec();
        points.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
        points.dedup();
        let mut film = Film { points, frames: Vec::new() };
        film.show("按横坐标排好所有的点", &[], &[]);
        let result = (self.run)(&mut film);
        Ok((film.frames, result))
    }
}

impl Film {
    fn show(&mut self, note: impl Into<String>, marks: &[(usize, Role)], lines: &[(usize, usize, Role)]) {
        let mut scene = scene(&self.points);
        marks.iter().for_each(|(i, role)| scene.nodes[*i].role = *role);
        scene.edges = lines.iter().map(|(a, b, role)| Edge::new(*a as u32, *b as u32).role(*role)).collect();
        self.frames.push(Frame { scene, note: note.into() });
    }

    /// Draws the dividing line into the last frame.
    fn add_line(&mut self, x: f32) {
        if let Some(frame) = self.frames.last_mut() {
            for (i, y) in [0., SIZE[1]].into_iter().enumerate() {
                frame.scene.nodes.push(Node { width: 0., ..Node::circle(LINE + i as u32, [x, y], "", Role::Pivot) });
            }
            frame.scene.edges.push(Edge::new(LINE, LINE + 1).role(Role::Pivot).dashed());
        }
    }

    /// Above 0 if a → b → c turns left, as seen with y pointing down.
    fn turn(&self, a: usize, b: usize, c: usize) -> f32 {
        let [a, b, c] = [a, b, c].map(|i| self.points[i]);
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    }

    fn distance(&self, a: usize, b: usize) -> f32 {
        let (a, b) = (self.points[a], self.points[b]);
        (a[0] - b[0]).hypot(a[1] - b[1])
    }

    fn finish_hull(&mut self, hull: &[usize]) -> String {
        let marks: Vec<_> = hull.iter().map(|i| (*i, Role::Done)).collect();
        let lines: Vec<_> = (0..hull.len()).map(|i| (hull[i], hull[(i + 1) % hull.len()], Role::Done)).collect();
        let result = format!("凸包有 {} 个顶点，里面有 {} 个点", hull.len(), self.points.len() - hull.len());
        self.show(result.clone(), &marks, &lines);
        result
    }
}

fn chain(hull: &[usize]) -> Vec<(usize, usize, Role)> {
    hull.windows(2).map(|w| (w[0], w[1], Role::Path)).collect()
}

fn andrew(film: &mut Film) -> String {
    let n = film.points.len();
    let mut hull: Vec<usize> = Vec::new();
    for (half, order) in [("上", (0..n).collect::<Vec<_>>()), ("下", (0..n).rev().collect())] {
        let start = hull.len();
        for i in order {
            while hull.len() >= start + 2 && film.turn(hull[hull.len() - 2], hull[hull.len() - 1], i) <= 0. {
                let last = hull[hull.len() - 1];
                let mut lines = chain(&hull);
                lines.push((last, i, Role::Active));
                film.show(format!("{half}半部分：到新点要往里拐，去掉中间的点"), &[(last, Role::Fail), (i, Role::Active)], &lines);
                hull.pop();
            }
            hull.push(i);
            film.show(format!("{half}半部分：加入下一个点"), &[(i, Role::Active)], &chain(&hull));
        }
        // The last point starts the other half.
        hull.pop();
    }
    film.finish_hull(&hull)
}

fn jarvis(film: &mut Film) -> String {
    let n = film.points.len();
    let mut hull = vec![0];
    loop {
        let last = hull[hull.len() - 1];
        let mut best = (last + 1) % n;
        for i in 0..n {
            if i == last || i == best {
                continue;
            }
            let turn = film.turn(last, best, i);
            let outer = turn < 0. || (turn == 0. && film.distance(last, i) > film.distance(last, best));
            let mut lines = chain(&hull);
            lines.extend([(last, best, Role::Best), (last, i, Role::Active)]);
            let note = if outer { "这个点更靠外，换成它" } else { "这个点在里侧" };
            film.show(note, &[(last, Role::Other), (best, Role::Best), (i, Role::Active)], &lines);
            if outer {
                best = i;
            }
        }
        if best == hull[0] || hull.len() == n {
            break;
        }
        hull.push(best);
        film.show(format!("最外侧的点就是下一个顶点，已有 {} 个", hull.len()), &[(best, Role::Best)], &chain(&hull));
    }
    film.finish_hull(&hull)
}

struct Closest<'a> {
    film: &'a mut Film,
    best: (usize, usize),
}

impl Closest<'_> {
    fn compare(&mut self, a: usize, b: usize) {
        let better = self.best.0 == self.best.1 || self.film.distance(a, b) < self.film.distance(self.best.0, self.best.1);
        let old = (self.best.0, self.best.1, Role::Best);
        let lines = if self.best.0 == self.best.1 { vec![(a, b, Role::Active)] } else { vec![old, (a, b, Role::Active)] };
        let note = format!("距离 {:.2}{}", self.film.distance(a, b), if better { "，目前最近" } else { "" });
        self.film.show(note, &[(a, Role::Active), (b, Role::Active)], &lines);
        if better {
            self.best = (a, b);
        }
    }

    fn solve(&mut self, from: usize, to: usize) {
        if to - from <= 3 {
            for i in from..to {
                for j in i + 1..to {
                    self.compare(i, j);
                }
            }
            return;
        }
        let middle = from.midpoint(to);
        let x = self.film.points[middle][0];
        let part: Vec<(usize, Role)> = (from..to).map(|i| (i, Role::Range)).collect();
        self.film.show(format!("{} 个点太多，从中间分成两半", to - from), &part, &[]);
        self.film.add_line(x);
        self.solve(from, middle);
        self.solve(middle, to);
        let reach = self.film.distance(self.best.0, self.best.1);
        let mut near: Vec<usize> = (from..to).filter(|i| (self.film.points[*i][0] - x).abs() < reach).collect();
        near.sort_by(|a, b| self.film.points[*a][1].total_cmp(&self.film.points[*b][1]));
        let marks: Vec<(usize, Role)> = near.iter().map(|i| (*i, Role::Other)).collect();
        self.film.show(format!("合并：只需再看离分割线不到 {reach:.2} 的 {} 个点", near.len()), &marks, &[(self.best.0, self.best.1, Role::Best)]);
        self.film.add_line(x);
        for (k, a) in near.iter().enumerate() {
            for b in &near[k + 1..] {
                if self.film.points[*b][1] - self.film.points[*a][1] >= self.film.distance(self.best.0, self.best.1) {
                    break;
                }
                // Both on one side were compared before.
                if (*a < middle) != (*b < middle) {
                    self.compare(*a, *b);
                    self.film.add_line(x);
                }
            }
        }
    }
}

fn closest_pair(film: &mut Film) -> String {
    let n = film.points.len();
    let mut closest = Closest { film, best: (0, 0) };
    closest.solve(0, n);
    let (a, b) = closest.best;
    let result = format!("最近的两个点相距 {:.2}", film.distance(a, b));
    film.show(result.clone(), &[(a, Role::Done), (b, Role::Done)], &[(a, b, Role::Done)]);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(id: &str, points: &[[f32; 2]]) -> (Vec<Frame>, String) {
        let algorithm = find(id).unwrap();
        let (frames, result) = algorithm.run(points).unwrap();
        for frame in &frames {
            let roles = frame.scene.nodes.iter().map(|n| n.role).chain(frame.scene.edges.iter().map(|e| e.role));
            for role in roles.filter(|r| *r != Role::Plain) {
                assert!(algorithm.legend.iter().any(|(r, _)| *r == role), "{id} does not explain {role:?}");
            }
        }
        (frames, result)
    }

    #[test]
    fn both_hulls_agree_and_hold_all_points() {
        for seed in 0..30 {
            let points = random(3 + seed as usize * 2, seed);
            let (frames, result) = run("plane.hull-andrew", &points);
            assert_eq!(run("plane.hull-jarvis", &points).1, result, "{seed}");
            let last = &frames.last().unwrap().scene;
            for e in &last.edges {
                let [a, b] = [e.from, e.to].map(|i| last.node(i).unwrap().at);
                assert!(points.iter().all(|c| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) >= -1e-3));
            }
        }
    }

    #[test]
    fn points_on_a_line_and_equal_points_are_fine() {
        let line: Vec<[f32; 2]> = (0..6).map(|i| [i as f32, 1.]).collect();
        let square = [[0., 0.], [2., 0.], [2., 2.], [0., 2.], [1., 1.], [1., 0.], [1., 1.]];
        for id in ["plane.hull-andrew", "plane.hull-jarvis"] {
            assert_eq!(run(id, &line).1, "凸包有 2 个顶点，里面有 4 个点");
            assert_eq!(run(id, &square).1, "凸包有 4 个顶点，里面有 2 个点");
            run(id, &[[1., 1.]; 3]);
        }
        run("plane.closest-pair", &[[1., 1.]; 3]);
    }

    #[test]
    fn the_closest_pair_is_the_closest() {
        for seed in 0..40 {
            let points = random(3 + seed as usize, seed);
            let least = (0..points.len()).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| (points[i][0] - points[j][0]).hypot(points[i][1] - points[j][1])).fold(f32::MAX, f32::min);
            assert_eq!(run("plane.closest-pair", &points).1, format!("最近的两个点相距 {least:.2}"));
        }
    }
}
