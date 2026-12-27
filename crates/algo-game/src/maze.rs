//! Mazes in different outlines: how they are made and how a way through is found.

use algo_steps::trace::{Cell, Mark, Panel, Recorder, Trace};
use algo_steps::{Legend, Rng, Role, cells};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

pub const MIN_SIZE: usize = 15;
pub const MAX_SIZE: usize = 101;

/// What the numbers in the cells of a maze mean.
pub mod tile {
    pub const OUTSIDE: i32 = 0;
    pub const WALL: i32 = 1;
    pub const ROAD: i32 = 2;
    pub const SEEN: i32 = 3;
    pub const PATH: i32 = 4;
    /// Not discovered yet.
    pub const FOG: i32 = 5;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Rectangle,
    Circle,
    Diamond,
    Cross,
    Ring,
    Cat,
    Dog,
    Horse,
}

impl Shape {
    pub const ALL: [(Shape, &'static str); 8] = [
        (Shape::Rectangle, "矩形"),
        (Shape::Circle, "圆形"),
        (Shape::Diamond, "菱形"),
        (Shape::Cross, "十字"),
        (Shape::Ring, "圆环"),
        (Shape::Cat, "猫"),
        (Shape::Dog, "狗"),
        (Shape::Horse, "马"),
    ];

    /// Whether a point is inside; both coordinates go from 0 to 1, y points down.
    fn holds(self, x: f32, y: f32) -> bool {
        const CAT: &[[f32; 2]] = &[[0.08, 0.], [0.36, 0.2], [0.64, 0.2], [0.92, 0.], [0.98, 0.5], [0.88, 0.78], [0.66, 0.98], [0.34, 0.98], [0.12, 0.78], [0.02, 0.5]];
        const DOG: &[[f32; 2]] = &[
            [0.0, 0.16], [0.1, 0.12], [0.18, 0.36], [0.58, 0.36], [0.62, 0.1], [0.7, 0.0], [0.8, 0.1], [1.0, 0.18], [1.0, 0.33], [0.84, 0.38], [0.82, 0.62], [0.82, 1.0], [0.66, 1.0], [0.64, 0.7],
            [0.34, 0.68], [0.32, 1.0], [0.16, 1.0], [0.12, 0.6], [0.1, 0.4],
        ];
        const HORSE: &[[f32; 2]] = &[
            [0.0, 0.68], [0.0, 0.36], [0.12, 0.28], [0.52, 0.32], [0.64, 0.08], [0.72, 0.0], [0.8, 0.07], [1.0, 0.22], [0.96, 0.34], [0.8, 0.3], [0.78, 0.55], [0.8, 1.0], [0.66, 1.0], [0.64, 0.62],
            [0.34, 0.62], [0.32, 1.0], [0.18, 1.0], [0.16, 0.6], [0.12, 0.48], [0.1, 0.7],
        ];
        let (dx, dy) = (x - 0.5, y - 0.5);
        match self {
            Shape::Rectangle => true,
            Shape::Circle => dx.hypot(dy) <= 0.5,
            Shape::Diamond => dx.abs() + dy.abs() <= 0.5,
            Shape::Cross => dx.abs() <= 0.18 || dy.abs() <= 0.18,
            Shape::Ring => (0.2..=0.5).contains(&dx.hypot(dy)),
            Shape::Cat => inside(CAT, x, y),
            Shape::Dog => inside(DOG, x, y),
            Shape::Horse => inside(HORSE, x, y),
        }
    }
}

fn inside(outline: &[[f32; 2]], x: f32, y: f32) -> bool {
    let mut inside = false;
    for (i, a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        if (a[1] > y) != (b[1] > y) && x < (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
    }
    inside
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Making {
    Newest,
    Oldest,
    Random,
    Ends,
    Kruskal,
}

impl Making {
    pub const ALL: [(Making, &'static str, &'static str); 5] = [
        (Making::Newest, "深度优先", "总从最新的房间继续：走廊又长又弯"),
        (Making::Oldest, "广度优先", "总从最旧的房间继续：一圈圈向外"),
        (Making::Random, "随机扩展", "从任意房间继续，与 Prim 相似：短岔路很多"),
        (Making::Ends, "首尾随机", "从最新或最旧的房间继续：介于前两者之间"),
        (Making::Kruskal, "Kruskal", "随机拆墙，只要两边还没连通：到处同时开工"),
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Solving {
    Depth,
    Breadth,
    AStar,
}

impl Solving {
    pub const ALL: [(Solving, &'static str); 3] = [(Solving::Depth, "深度优先"), (Solving::Breadth, "广度优先"), (Solving::AStar, "A*")];
}

const LEGEND: Legend = &[(Role::Active, "当前位置"), (Role::Pivot, "入口"), (Role::Done, "出口")];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Maze {
    /// Rows and columns; odd.
    pub size: usize,
    pub tiles: Vec<i32>,
    pub entrance: usize,
    pub exit: usize,
}

/// Rooms are at odd rows and columns, with walls that can be opened between them.
struct Plan {
    size: usize,
    tiles: Vec<i32>,
    rooms: Vec<usize>,
}

impl Plan {
    fn new(size: usize, shape: Shape) -> Self {
        let place = |i: usize| (i as f32 - 1.) / (size - 3) as f32;
        let is_room = |cell: usize| {
            let (row, column) = (cell / size, cell % size);
            row % 2 == 1 && column % 2 == 1 && shape.holds(place(column), place(row))
        };
        let wanted: Vec<bool> = (0..size * size).map(is_room).collect();
        // Narrow parts can be cut off from the rest; only the largest part is used.
        let mut seen = vec![false; size * size];
        let mut rooms: Vec<usize> = Vec::new();
        for start in 0..size * size {
            if !wanted[start] || seen[start] {
                continue;
            }
            let mut part = vec![start];
            seen[start] = true;
            let mut next = 0;
            while let Some(room) = part.get(next).copied() {
                next += 1;
                for (_, other) in beside(room, size, 2) {
                    if wanted[other] && !std::mem::replace(&mut seen[other], true) {
                        part.push(other);
                    }
                }
            }
            if part.len() > rooms.len() {
                rooms = part;
            }
        }
        let mut tiles = vec![tile::OUTSIDE; size * size];
        for room in &rooms {
            for row in [room - size, *room, room + size] {
                tiles[row - 1..row + 2].fill(tile::WALL);
            }
        }
        rooms.sort_unstable();
        Self { size, tiles, rooms }
    }

    /// The opening for the room that is best by `score`, among those at the edge.
    fn opening(&self, score: impl Fn(usize, usize) -> i32) -> usize {
        let is_open = |cell: usize| {
            let (row, column) = (cell / self.size, cell % self.size);
            row == 0 || column == 0 || row == self.size - 1 || column == self.size - 1 || beside(cell, self.size, 1).any(|(_, c)| self.tiles[c] == tile::OUTSIDE)
        };
        let doors = self.rooms.iter().flat_map(|room| beside(*room, self.size, 1).map(move |(_, door)| (*room, door)));
        doors.filter(|(_, door)| is_open(*door)).max_by_key(|(room, _)| score(room / self.size, room % self.size)).map_or(self.rooms[0], |(_, door)| door)
    }
}

/// The cells `distance` away in the four directions, with the direction.
fn beside(cell: usize, size: usize, distance: usize) -> impl Iterator<Item = (usize, usize)> {
    let (row, column) = (cell / size, cell % size);
    let places = [(row.checked_sub(distance), Some(column)), (Some(row), Some(column + distance)), (Some(row + distance), Some(column)), (Some(row), column.checked_sub(distance))];
    places.into_iter().enumerate().filter_map(move |(i, (r, c))| match (r, c) {
        (Some(r), Some(c)) if r < size && c < size => Some((i, r * size + c)),
        _ => None,
    })
}

/// Makes `size` odd and brings it into the limits.
pub fn fitting_size(size: usize) -> usize {
    size.clamp(MIN_SIZE, MAX_SIZE) | 1
}

fn recorder(size: usize, tiles: &[i32]) -> Recorder {
    let mut panel = Panel::grid("迷宫", size, size);
    panel.cells = tiles.iter().map(|t| Cell::Num(*t)).collect();
    Recorder::new(vec![panel])
}

pub fn make(size: usize, shape: Shape, making: Making, seed: u64) -> (Maze, Trace) {
    let size = fitting_size(size);
    let plan = Plan::new(size, shape);
    let mut r = recorder(size, &plan.tiles);
    let mut rng = Rng::new(seed);
    let mut walls = 0;
    let mut open = |r: &mut Recorder, wall: usize, room: usize| {
        walls += 1;
        r.set(0, wall, tile::ROAD);
        r.set(0, room, tile::ROAD);
        r.step("打通第 {} 面墙", cells![walls], &[Mark::at(0, Role::Active, room)]);
    };
    if making == Making::Kruskal {
        for room in &plan.rooms {
            r.set(0, *room, tile::ROAD);
        }
        r.step("每个房间各自独立", &[], &[]);
        // Only to the right and down, so that each wall comes once.
        let mut list: Vec<(usize, usize)> = plan
            .rooms
            .iter()
            .flat_map(|room| beside(*room, size, 2).filter(|(side, other)| matches!(side, 1 | 2) && plan.rooms.binary_search(other).is_ok()).map(move |(_, other)| (*room, other)))
            .collect();
        rng.shuffle(&mut list);
        let mut parents: Vec<usize> = (0..size * size).collect();
        fn root(parents: &mut [usize], mut i: usize) -> usize {
            while parents[i] != i {
                parents[i] = parents[parents[i]];
                i = parents[i];
            }
            i
        }
        for (a, b) in list {
            let (from, to) = (root(&mut parents, a), root(&mut parents, b));
            if from != to {
                parents[from] = to;
                open(&mut r, a.midpoint(b), b);
            }
        }
    } else {
        let start = plan.rooms[rng.below(plan.rooms.len())];
        r.set(0, start, tile::ROAD);
        r.step("从一个随机的房间开始", &[], &[Mark::at(0, Role::Active, start)]);
        let mut growing = VecDeque::from([start]);
        while !growing.is_empty() {
            let last = growing.len() - 1;
            let i = match making {
                Making::Newest => last,
                Making::Oldest => 0,
                Making::Random => rng.below(growing.len()),
                Making::Ends | Making::Kruskal => rng.below(2) * last,
            };
            let room = growing[i];
            let fresh: Vec<usize> = beside(room, size, 2).map(|(_, c)| c).filter(|c| plan.rooms.binary_search(c).is_ok() && r.num(0, *c) == tile::WALL).collect();
            if fresh.is_empty() {
                // The order does not matter for a random choice.
                if making == Making::Random { growing.swap_remove_back(i) } else { growing.remove(i) };
                continue;
            }
            let next = fresh[rng.below(fresh.len())];
            open(&mut r, room.midpoint(next), next);
            growing.push_back(next);
        }
    }
    let entrance = plan.opening(|row, column| -((row + column) as i32));
    let exit = plan.opening(|row, column| (row + column) as i32);
    r.set(0, entrance, tile::ROAD);
    r.set(0, exit, tile::ROAD);
    r.step("开出入口和出口", &[], &[Mark::at(0, Role::Pivot, entrance), Mark::at(0, Role::Done, exit)]);
    let tiles = (0..size * size).map(|i| r.num(0, i)).collect();
    let result = format!("{} 个房间，任意两个之间只有一条路", plan.rooms.len());
    (Maze { size, tiles, entrance, exit }, r.finish(LEGEND, result))
}

struct Search<'a> {
    maze: &'a Maze,
    r: Recorder,
    before: Vec<Option<usize>>,
    fog: bool,
}

impl Search<'_> {
    /// Lifts the fog around a cell.
    fn look(&mut self, cell: usize) {
        const REACH: usize = 3;
        if !self.fog {
            return;
        }
        let size = self.maze.size;
        let (row, column) = (cell / size, cell % size);
        for r in row.saturating_sub(REACH)..=(row + REACH).min(size - 1) {
            for c in column.saturating_sub(REACH)..=(column + REACH).min(size - 1) {
                if r.abs_diff(row).pow(2) + c.abs_diff(column).pow(2) <= REACH * REACH && self.r.num(0, r * size + c) == tile::FOG {
                    self.r.set(0, r * size + c, self.maze.tiles[r * size + c]);
                }
            }
        }
    }

    fn doors(&self) -> [Mark; 2] {
        [Mark::at(0, Role::Pivot, self.maze.entrance), Mark::at(0, Role::Done, self.maze.exit)]
    }

    /// Marks a cell as visited. Returns whether it is the exit.
    fn visit(&mut self, cell: usize, count: usize) -> bool {
        self.look(cell);
        self.r.set(0, cell, tile::SEEN);
        let [entrance, exit] = self.doors();
        self.r.step("第 {} 格", cells![count], &[entrance, exit, Mark::at(0, Role::Active, cell)]);
        cell == self.maze.exit
    }

    fn ways(&self, cell: usize) -> Vec<usize> {
        beside(cell, self.maze.size, 1).map(|(_, c)| c).filter(|c| self.maze.tiles[*c] == tile::ROAD && self.before[*c].is_none()).collect()
    }
}

/// With `fog` only what is near the visited cells can be seen.
pub fn solve(maze: &Maze, solving: Solving, fog: bool) -> Trace {
    let size = maze.size;
    let hidden: Vec<i32> = maze.tiles.iter().map(|t| if fog && *t != tile::OUTSIDE { tile::FOG } else { *t }).collect();
    let mut s = Search { maze, r: recorder(size, &hidden), before: vec![None; size * size], fog };
    let left = |cell: usize| (cell / size).abs_diff(maze.exit / size) + (cell % size).abs_diff(maze.exit % size);
    s.before[maze.entrance] = Some(maze.entrance);
    let mut count = 0;
    match solving {
        Solving::Depth | Solving::Breadth => {
            let mut open = VecDeque::from([maze.entrance]);
            while let Some(cell) = if solving == Solving::Depth { open.pop_back() } else { open.pop_front() } {
                count += 1;
                if s.visit(cell, count) {
                    break;
                }
                for next in s.ways(cell) {
                    s.before[next] = Some(cell);
                    open.push_back(next);
                }
            }
        }
        Solving::AStar => {
            let mut open = BinaryHeap::from([(Reverse(left(maze.entrance)), 0, maze.entrance)]);
            while let Some((_, steps, cell)) = open.pop() {
                count += 1;
                if s.visit(cell, count) {
                    break;
                }
                for next in s.ways(cell) {
                    s.before[next] = Some(cell);
                    open.push((Reverse(steps + 1 + left(next)), steps + 1, next));
                }
            }
        }
    }
    let mut path = vec![maze.exit];
    while let Some(before) = s.before[path[path.len() - 1]].filter(|b| *b != path[path.len() - 1]) {
        path.push(before);
    }
    path.reverse();
    let doors = s.doors();
    // Long ways would take forever cell by cell.
    for part in path.chunks(path.len().div_ceil(60)) {
        part.iter().for_each(|cell| s.r.set(0, *cell, tile::PATH));
        s.r.step("沿来路倒推出路线，共 {} 格", cells![path.len()], &doors);
    }
    let roads = maze.tiles.iter().filter(|t| **t == tile::ROAD).count();
    s.r.finish(LEGEND, format!("路线长 {} 格；看过 {count} 格，占全部道路的 {}%", path.len(), count * 100 / roads.max(1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every road cell can be reached, in exactly one way.
    fn is_perfect(maze: &Maze) -> bool {
        let roads = maze.tiles.iter().filter(|t| **t == tile::ROAD).count();
        let links: usize = (0..maze.tiles.len())
            .filter(|c| maze.tiles[*c] == tile::ROAD)
            .map(|c| beside(c, maze.size, 1).filter(|(side, n)| matches!(side, 1 | 2) && maze.tiles[*n] == tile::ROAD).count())
            .sum();
        links + 1 == roads
    }

    #[test]
    fn every_maze_is_perfect_and_has_a_way_through() {
        for (shape, name) in Shape::ALL {
            for (making, _, _) in Making::ALL {
                for size in [15, 41, 101] {
                    let (maze, trace) = make(size, shape, making, size as u64);
                    assert!(is_perfect(&maze) && maze.entrance != maze.exit, "{name} {making:?} {size}");
                    let rooms: usize = trace.result.split(' ').next().unwrap().parse().unwrap();
                    assert!(rooms > size * size / 40, "{name} {size}: {rooms}");
                    let lengths: Vec<String> = Solving::ALL.iter().map(|(s, _)| solve(&maze, *s, false).result.split('；').next().unwrap().to_string()).collect();
                    assert!(lengths.iter().all(|l| *l == lengths[0]), "there is only one way: {lengths:?}");
                }
            }
        }
    }

    #[test]
    fn fog_hides_what_was_not_seen() {
        let (maze, _) = make(41, Shape::Circle, Making::Newest, 1);
        let trace = solve(&maze, Solving::Depth, true);
        let start = &trace.panels[0].cells;
        assert!(start.iter().zip(&maze.tiles).all(|(c, t)| *c == Cell::Num(if *t == tile::OUTSIDE { tile::OUTSIDE } else { tile::FOG })));
    }

    #[test]
    fn sizes_are_made_odd() {
        assert_eq!([0, 20, 21, 500].map(fitting_size), [15, 21, 21, 101]);
    }
}
