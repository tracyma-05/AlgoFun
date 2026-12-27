//! Makes a maze and finds the way through it.

use super::cells::Kind;
use super::scenes::Start;
use super::slider::{Amount, Range, labeled};
use super::stage::toolbar;
use super::trace::TraceView;
use super::{choice, choice_named, primary_button, segments};
use crate::app::AlgoFun;
use crate::theme::Palette;
use algo_game::maze::{self, MAX_SIZE, MIN_SIZE, Making, Maze, Shape, Solving};
use gpui_kit::prelude::*;
use gpui_kit::*;

const SIZES: Range = Range { min: MIN_SIZE as f64, max: MAX_SIZE as f64, step: 2. };

pub struct MazePage {
    shape: Shape,
    size: usize,
    making: Making,
    solving: Solving,
    fog: bool,
    maze: Option<Maze>,
    view: Entity<TraceView>,
    working: Option<Task<()>>,
}

impl MazePage {
    pub fn new(app: Entity<AlgoFun>, cx: &mut Context<Self>) -> Self {
        let view = cx.new(|cx| TraceView::new(app, Kind::Maze, cx));
        let mut page = Self { shape: Shape::Rectangle, size: 41, making: Making::Newest, solving: Solving::Depth, fog: false, maze: None, view, working: None };
        page.make(Start::AtEnd, cx);
        page
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.view.read(cx).focus_handle().focus(window, cx);
    }

    fn make(&mut self, start: Start, cx: &mut Context<Self>) {
        let (size, shape, making) = (self.size, self.shape, self.making);
        let work = cx.background_spawn(async move { maze::make(size, shape, making, super::fresh_seed()) });
        self.working = Some(cx.spawn(async move |this, cx| {
            let (maze, trace) = work.await;
            let _ = this.update(cx, |this, cx| {
                (this.maze, this.working) = (Some(maze), None);
                this.view.update(cx, |view, cx| view.load(trace, start, cx));
            });
        }));
    }

    fn solve(&mut self, cx: &mut Context<Self>) {
        let Some(maze) = self.maze.clone() else { return };
        let (solving, fog) = (self.solving, self.fog);
        let work = cx.background_spawn(async move { maze::solve(&maze, solving, fog) });
        self.working = Some(cx.spawn(async move |this, cx| {
            let trace = work.await;
            let _ = this.update(cx, |this, cx| {
                this.working = None;
                this.view.update(cx, |view, cx| view.load(trace, Start::Playing, cx));
            });
        }));
    }
}

impl Render for MazePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let this = cx.entity();
        let shapes = Shape::ALL.map(|(shape, label)| (shape, label.into())).to_vec();
        let shape = choice("shape", "形状", shapes, self.shape, &p, {
            let this = this.clone();
            move |shape, _, cx| {
                this.update(cx, |this, cx| {
                    this.shape = shape;
                    this.make(Start::AtEnd, cx);
                    cx.notify();
                })
            }
        });
        let size = Amount { name: "大小", value: self.size as f64, range: SIZES };
        let size = labeled(size, 110., &p, window, cx, |this, size, _, cx| {
            if this.size != size as usize {
                this.size = size as usize;
                this.make(Start::AtEnd, cx);
                cx.notify();
            }
        });
        let makings = Making::ALL.map(|(making, label, about)| (making, SharedString::from(format!("{label}：{about}")))).to_vec();
        let shown = Making::ALL.iter().find(|m| m.0 == self.making).map_or("", |m| m.1);
        let making = choice_named("making", ("生成", shown.into()), makings, self.making, &p, {
            let this = this.clone();
            move |making, _, cx| {
                this.update(cx, |this, cx| {
                    this.making = making;
                    this.make(Start::Playing, cx);
                    cx.notify();
                })
            }
        });
        let solvings = Solving::ALL.map(|(solving, label)| (solving, label.into())).to_vec();
        let solving = choice("solving", "寻路", solvings, self.solving, &p, {
            let this = this.clone();
            move |solving, _, cx| {
                this.update(cx, |this, cx| {
                    this.solving = solving;
                    this.solve(cx);
                    cx.notify();
                })
            }
        });
        let fog = segments([(false, "看得见全图".into()), (true, "迷雾".into())], self.fog, &p, move |fog, _, cx| {
            this.update(cx, |this, cx| {
                this.fog = fog;
                this.solve(cx);
                cx.notify();
            })
        });
        let controls = toolbar(&p)
            .child(shape)
            .child(size)
            .child(making)
            .child(primary_button("make", "生成迷宫", &p).on_click(cx.listener(|this, _, _, cx| this.make(Start::Playing, cx))))
            .child(solving)
            .child(fog)
            .child(primary_button("solve", "走出去", &p).on_click(cx.listener(|this, _, _, cx| this.solve(cx))));
        div().size_full().flex().flex_col().child(controls).child(div().flex_1().min_h_0().child(self.view.clone()))
    }
}
