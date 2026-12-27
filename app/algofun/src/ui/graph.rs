//! Graph algorithms. The graph is typed as text; its vertices can be dragged.

use super::scenes::{Edited, Mouse, SceneView, Start};
use super::stage::{problem, toolbar};
use super::{choice, primary_button, text_button};
use crate::app::AlgoFun;
use crate::theme::Palette;
use algo_graph::{Algorithm, Graph, GraphFrame};
use algo_steps::scene::Frame;
use gpui_kit::component::input::{InputEvent, Textarea, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::rc::Rc;

const EDITOR_W: f32 = 176.;
/// Vertices can be dragged this far beyond the places they start from, in units.
const ROOM: f32 = 0.6;

pub struct GraphPage {
    algorithm: &'static Algorithm,
    graph: Rc<Graph>,
    places: Vec<[f32; 2]>,
    world: ([f32; 2], [f32; 2]),
    frames: Rc<Vec<GraphFrame>>,
    start: usize,
    target: usize,
    text: Entity<TextareaState>,
    error: Option<String>,
    view: Entity<SceneView>,
    _subs: Vec<Subscription>,
}

impl GraphPage {
    pub fn new(app: Entity<AlgoFun>, algorithm: &'static Algorithm, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let text = cx.new(|cx| TextareaState::new(window, cx).default_value(algorithm.sample));
        let view = cx.new(|cx| SceneView::new(app, Mouse::Edit, "图。空格播放或暂停，左右方向键一步步看；拖动顶点可以移动它", cx));
        let subs = vec![
            cx.subscribe(&text, |this: &mut Self, _, e: &InputEvent, cx| {
                if matches!(e, InputEvent::Change) {
                    this.read_text(cx);
                }
            }),
            cx.subscribe(&view, |this: &mut Self, _, e: &Edited, cx| this.on_edited(e, cx)),
        ];
        view.update(cx, |view, _| view.set_legend(algorithm.legend));
        let mut page = Self {
            algorithm,
            graph: Rc::new(Graph::parse(algorithm.sample, algorithm.directed).unwrap_or_else(|_| Graph::random(8, 12, algorithm.directed, 1))),
            places: Vec::new(),
            world: Default::default(),
            frames: Rc::default(),
            start: 0,
            target: usize::MAX,
            text,
            error: None,
            view,
            _subs: subs,
        };
        page.arrange(cx);
        page.run(Start::AtStart, cx);
        page
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.view.read(cx).focus_handle().focus(window, cx);
    }

    fn arrange(&mut self, cx: &mut Context<Self>) {
        self.places = self.graph.arrange();
        let (mut min, mut max) = ([f32::MAX; 2], [f32::MIN; 2]);
        for place in &self.places {
            for i in 0..2 {
                min[i] = min[i].min(place[i] - ROOM);
                max[i] = max[i].max(place[i] + ROOM);
            }
        }
        if !self.places.is_empty() {
            self.world = (min, max);
        }
        let world = Some(self.world);
        self.view.update(cx, |view, _| view.set_world(world));
    }

    fn read_text(&mut self, cx: &mut Context<Self>) {
        match Graph::parse(&self.text.read(cx).value(), self.algorithm.directed) {
            Ok(graph) => {
                let same_vertices = graph.vertices() == self.graph.vertices();
                self.graph = Rc::new(graph);
                if !same_vertices {
                    self.arrange(cx);
                }
                self.run(Start::AtStart, cx);
            }
            Err(why) => {
                self.error = Some(why);
                cx.notify();
            }
        }
    }

    fn set_graph(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        self.text.update(cx, |state, cx| state.set_value(text, window, cx));
        // `set_value` reports no change.
        if let Ok(graph) = Graph::parse(&self.text.read(cx).value(), self.algorithm.directed) {
            self.graph = Rc::new(graph);
            self.arrange(cx);
            self.run(Start::AtStart, cx);
        }
    }

    fn shuffle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let graph = Graph::random(9, 14, self.algorithm.directed, super::fresh_seed());
        self.set_graph(graph.text(self.algorithm.weighted), window, cx);
    }

    fn film(&self) -> impl Fn(usize) -> Frame + 'static {
        let (graph, frames, places, weighted) = (self.graph.clone(), self.frames.clone(), self.places.clone(), self.algorithm.weighted);
        move |i| {
            let frame = frames.get(i);
            Frame { scene: algo_graph::scene(&graph, frame, &places, weighted), note: frame.map(|f| f.note.clone()).unwrap_or_default() }
        }
    }

    fn run(&mut self, start: Start, cx: &mut Context<Self>) {
        let last = self.graph.vertices().saturating_sub(1);
        self.start = self.start.min(last);
        self.target = self.target.min(last);
        let result = match self.algorithm.run(&self.graph, self.start, self.target) {
            Ok(run) => {
                self.frames = Rc::new(run.frames);
                self.error = None;
                run.result
            }
            Err(why) => {
                self.frames = Rc::default();
                self.error = Some(why);
                String::new()
            }
        };
        let (len, film) = (self.frames.len(), self.film());
        self.view.update(cx, |view, cx| view.load(len, film, result, start, cx));
        cx.notify();
    }

    fn on_edited(&mut self, e: &Edited, cx: &mut Context<Self>) {
        match e {
            Edited::Dragged { node, to } => {
                let Some(place) = self.places.get_mut(*node as usize) else { return };
                *place = [0, 1].map(|i| to[i].clamp(self.world.0[i] + 0.4, self.world.1[i] - 0.4));
                let film = self.film();
                self.view.update(cx, |view, cx| view.replace(film, cx));
            }
            Edited::Clicked { node: Some(node), second, .. } => {
                let vertex = *node as usize;
                match second {
                    false if self.algorithm.has_start => self.start = vertex,
                    true if self.algorithm.has_target => self.target = vertex,
                    _ => return,
                }
                self.run(Start::AtStart, cx);
            }
            Edited::Clicked { .. } => {}
        }
    }
}

impl Render for GraphPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let vertices: Vec<(usize, SharedString)> = (0..self.graph.vertices()).map(|v| (v, v.to_string().into())).collect();
        let pick = |id: &'static str, label: &'static str, current: usize, set: fn(&mut Self, usize)| {
            let this = cx.entity();
            choice(id, label, vertices.clone(), current, &p, move |v, _, cx| {
                this.update(cx, |this, cx| {
                    set(this, v);
                    this.run(Start::AtStart, cx);
                })
            })
        };
        let start = self.algorithm.has_start.then(|| pick("start", "起点", self.start, |this, v| this.start = v));
        let target = self.algorithm.has_target.then(|| pick("target", "终点", self.target, |this, v| this.target = v));
        let mouse = match (self.algorithm.has_start, self.algorithm.has_target) {
            (true, true) => "拖动顶点移动，单击设为起点，右击设为终点",
            (true, false) => "拖动顶点移动，单击设为起点",
            _ => "拖动顶点可以移动它",
        };
        let sample = self.algorithm.sample;
        let controls = toolbar(&p)
            .children(start)
            .children(target)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(primary_button("run", "运行", &p).on_click(cx.listener(|this, _, _, cx| this.run(Start::Playing, cx))))
                    .child(text_button("random", "随机图", &p).on_click(cx.listener(|this, _, window, cx| this.shuffle(window, cx))))
                    .child(text_button("restore", "恢复示例", &p).on_click(cx.listener(move |this, _, window, cx| this.set_graph(sample.to_string(), window, cx)))),
            )
            .child(div().text_xs().text_color(p.muted).child(mouse));
        let format = if self.algorithm.weighted { "第一行：顶点数 边数\n以后每行：起点 终点 权重" } else { "第一行：顶点数 边数\n以后每行：起点 终点" };
        let editor = div()
            .w(px(EDITOR_W))
            .flex_none()
            .h_full()
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .border_r_1()
            .border_color(p.border)
            .child(div().text_xs().text_color(p.muted).child(format))
            .child(div().flex_1().min_h_0().child(Textarea::new(&self.text).h(relative(1.)).aria_label("图的顶点和边")))
            .children(self.error.clone().map(|why| problem(why, &p)));
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(controls)
            .child(div().flex_1().min_h_0().flex().child(editor).child(div().flex_1().min_w_0().h_full().child(self.view.clone())))
    }
}
