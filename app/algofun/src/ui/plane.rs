//! Geometry of points: they are placed with the mouse.

use super::scenes::{Edited, Mouse, SceneView, Start};
use super::slider::{Amount, Range, labeled};
use super::stage::{problem, toolbar};
use super::{primary_button, text_button};
use crate::app::AlgoFun;
use crate::theme::Palette;
use algo_graph::plane::{self, Algorithm, MAX_POINTS, SIZE};
use gpui_kit::prelude::*;
use gpui_kit::*;

const COUNTS: Range = Range { min: 3., max: MAX_POINTS as f64, step: 1. };

pub struct PlanePage {
    algorithm: &'static Algorithm,
    points: Vec<[f32; 2]>,
    count: usize,
    error: Option<String>,
    view: Entity<SceneView>,
    _sub: Subscription,
}

impl PlanePage {
    pub fn new(app: Entity<AlgoFun>, algorithm: &'static Algorithm, cx: &mut Context<Self>) -> Self {
        let view = cx.new(|cx| {
            let mut view = SceneView::new(app, Mouse::Edit, "平面上的点。空格播放或暂停，左右方向键一步步看；单击添加点，右击删除，拖动移动", cx);
            view.set_legend(algorithm.legend);
            view.set_world(Some(([-0.2, -0.2], SIZE.map(|s| s + 0.2))));
            view
        });
        let sub = cx.subscribe(&view, |this: &mut Self, _, e: &Edited, cx| this.on_edited(e, cx));
        let mut page = Self { algorithm, points: plane::random(24, super::fresh_seed()), count: 24, error: None, view, _sub: sub };
        page.run(Start::AtStart, cx);
        page
    }

    /// Keeps the points, so that the algorithms can be compared.
    pub fn show(&mut self, algorithm: &'static Algorithm, cx: &mut Context<Self>) {
        self.algorithm = algorithm;
        self.view.update(cx, |view, _| view.set_legend(algorithm.legend));
        self.run(Start::AtStart, cx);
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.view.read(cx).focus_handle().focus(window, cx);
    }

    fn run(&mut self, start: Start, cx: &mut Context<Self>) {
        let aside = format!("{} 个点", self.points.len());
        let outcome = self.algorithm.run(&self.points);
        let points = self.points.clone();
        self.view.update(cx, |view, cx| {
            view.set_aside(aside);
            match outcome {
                Ok((frames, result)) => {
                    self.error = None;
                    view.load(frames.len(), move |i| frames[i.min(frames.len() - 1)].clone(), result, start, cx);
                }
                Err(why) => {
                    self.error = Some(why);
                    view.load(1, move |_| algo_steps::scene::Frame { scene: plane::scene(&points), note: String::new() }, String::new(), Start::AtStart, cx);
                }
            }
        });
        cx.notify();
    }

    fn shuffle(&mut self, cx: &mut Context<Self>) {
        self.points = plane::random(self.count, super::fresh_seed());
        self.run(Start::AtStart, cx);
    }

    fn on_edited(&mut self, e: &Edited, cx: &mut Context<Self>) {
        let inside = |at: [f32; 2]| [0, 1].map(|i| at[i].clamp(0., SIZE[i]));
        // Nodes of the dividing line are not points.
        let index = |node: u32| Some(node as usize).filter(|i| *i < self.points.len());
        match e {
            Edited::Dragged { node, to } => {
                let Some(i) = index(*node) else { return };
                self.points[i] = inside(*to);
            }
            Edited::Clicked { node: Some(node), second: true, .. } => {
                let Some(i) = index(*node) else { return };
                self.points.remove(i);
            }
            Edited::Clicked { node: None, second: false, at } if self.points.len() < MAX_POINTS => self.points.push(inside(*at)),
            Edited::Clicked { .. } => return,
        }
        self.run(Start::AtStart, cx);
    }
}

impl Render for PlanePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let count = Amount { name: "点数", value: self.count as f64, range: COUNTS };
        let count = labeled(count, 120., &p, window, cx, |this, count, _, cx| {
            if this.count != count as usize {
                this.count = count as usize;
                this.shuffle(cx);
            }
        });
        let controls = toolbar(&p)
            .child(count)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(primary_button("run", "运行", &p).on_click(cx.listener(|this, _, _, cx| this.run(Start::Playing, cx))))
                    .child(text_button("random", "换一组点", &p).on_click(cx.listener(|this, _, _, cx| this.shuffle(cx))))
                    .child(text_button("clear", "清空", &p).on_click(cx.listener(|this, _, _, cx| {
                        this.points.clear();
                        this.run(Start::AtStart, cx);
                    }))),
            )
            .child(div().text_xs().text_color(p.muted).child("单击添加，右击删除，拖动移动"))
            .children(self.error.clone().map(|why| problem(why, &p)));
        div().size_full().flex().flex_col().child(controls).child(div().flex_1().min_h_0().child(self.view.clone()))
    }
}
