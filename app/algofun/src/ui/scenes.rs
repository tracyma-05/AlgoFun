//! A film of node scenes with its player.

use super::nodes::{Nodes, around};
use super::player::Player;
use super::roles;
use super::stage::{Tone, note, stage};
use super::{floating_tools, icon_button};
use crate::app::AlgoFun;
use crate::theme::Palette;
use algo_steps::Legend;
use algo_steps::scene::Frame;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::time::Duration;

/// Further than this from where it went down, the mouse drags.
const CLICK_SLACK: f32 = 4.;

/// What the mouse does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mouse {
    /// Moves and scales the view.
    Look,
    /// Is reported to the page.
    Edit,
}

/// Places are in units of the scene.
#[derive(Debug, Clone, PartialEq)]
pub enum Edited {
    Clicked { node: Option<u32>, at: [f32; 2], second: bool },
    Dragged { node: u32, to: [f32; 2] },
}

struct Press {
    from: Point<Pixels>,
    last: Point<Pixels>,
    node: Option<u32>,
    dragging: bool,
}

/// The frame at a step. Made when it is needed, so that moved vertices show in every step.
type Film = Box<dyn Fn(usize) -> Frame>;

pub struct SceneView {
    player: Entity<Player>,
    nodes: Nodes,
    film: Option<Film>,
    legend: Legend,
    /// Shown at the end of the film.
    result: String,
    aside: String,
    text: String,
    mouse: Mouse,
    about: &'static str,
    press: Option<Press>,
    focus: FocusHandle,
    _sub: Subscription,
}

impl EventEmitter<Edited> for SceneView {}

impl SceneView {
    pub fn new(app: Entity<AlgoFun>, mouse: Mouse, about: &'static str, cx: &mut Context<Self>) -> Self {
        let player = cx.new(|_| Player::new(app));
        let sub = cx.observe(&player, |this, _, cx| this.show_step(cx));
        Self {
            player,
            nodes: Nodes::new(),
            film: None,
            legend: &[],
            result: String::new(),
            aside: String::new(),
            text: String::new(),
            mouse,
            about,
            press: None,
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
            _sub: sub,
        }
    }

    pub fn focus_handle(&self) -> FocusHandle {
        self.focus.clone()
    }

    pub fn set_legend(&mut self, legend: Legend) {
        self.legend = legend;
    }

    pub fn set_aside(&mut self, aside: String) {
        self.aside = aside;
    }

    pub fn set_world(&mut self, world: Option<([f32; 2], [f32; 2])>) {
        self.nodes.set_world(world);
    }

    /// Pictures that fit all frames, so that nothing jumps while they play.
    pub fn load_frames(&mut self, frames: Vec<Frame>, start: Start, cx: &mut Context<Self>) {
        let shown = if start == Start::AtEnd { &frames[frames.len().saturating_sub(1)..] } else { &frames[..] };
        self.nodes.set_world(around(shown.iter().map(|f| f.scene.bounds())));
        let len = frames.len();
        self.load(len, move |i| frames[i.min(frames.len() - 1)].clone(), String::new(), start, cx);
    }

    pub fn load(&mut self, len: usize, film: impl Fn(usize) -> Frame + 'static, result: String, start: Start, cx: &mut Context<Self>) {
        self.film = Some(Box::new(film));
        self.result = result;
        self.player.update(cx, |player, cx| {
            player.load(len, start == Start::AtEnd, cx);
            if start == Start::Playing {
                player.play(cx);
            }
        });
        self.show_step(cx);
    }

    /// The same film with another look, at the step where it is.
    pub fn replace(&mut self, film: impl Fn(usize) -> Frame + 'static, cx: &mut Context<Self>) {
        self.film = Some(Box::new(film));
        let frame = self.film.as_ref().map(|film| film(self.player.read(cx).at()));
        if let Some(frame) = frame {
            self.nodes.show(frame.scene, Duration::ZERO, cx.background_executor().now());
        }
        cx.notify();
    }

    fn show_step(&mut self, cx: &mut Context<Self>) {
        let Some(film) = &self.film else { return };
        let player = self.player.read(cx);
        let frame = film(player.at());
        let pace = match () {
            _ if cx.reduce_motion() => Duration::ZERO,
            _ if player.is_playing() => player.pace(cx),
            _ => Duration::from_secs(1),
        };
        self.nodes.show(frame.scene, pace, cx.background_executor().now());
        self.text = frame.note;
        cx.notify();
    }

    fn zoom(&mut self, factor: f32, at: Option<Point<Pixels>>, cx: &mut Context<Self>) {
        self.nodes.zoom(factor, at);
        cx.notify();
    }

    fn on_down(&mut self, e: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        self.press = Some(Press { from: e.position, last: e.position, node: self.nodes.node_at(e.position), dragging: false });
        cx.notify();
    }

    fn on_move(&mut self, e: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(press) = &mut self.press else { return };
        if e.pressed_button != Some(MouseButton::Left) {
            // Released outside the window.
            self.press = None;
            return cx.notify();
        }
        let far = e.position - press.from;
        press.dragging |= f32::from(far.x).hypot(f32::from(far.y)) > CLICK_SLACK;
        if !press.dragging {
            return;
        }
        let by = e.position - press.last;
        press.last = e.position;
        match (self.mouse, press.node) {
            (Mouse::Look, _) => self.nodes.pan(by),
            (Mouse::Edit, Some(node)) => {
                if let Some(to) = self.nodes.units(e.position) {
                    cx.emit(Edited::Dragged { node, to });
                }
            }
            _ => return,
        }
        cx.notify();
    }

    fn on_up(&mut self, second: bool, e: &MouseUpEvent, cx: &mut Context<Self>) {
        let press = self.press.take();
        if self.mouse == Mouse::Edit
            && !press.is_some_and(|press| press.dragging)
            && let Some(at) = self.nodes.units(e.position)
        {
            cx.emit(Edited::Clicked { node: self.nodes.node_at(e.position), at, second });
        }
        cx.notify();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    AtStart,
    AtEnd,
    Playing,
}

impl Render for SceneView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let this = cx.weak_entity();
        let picture = stage(&self.focus, self.about, &p, move |bounds, window, cx| {
            let moves = this.update(cx, |this, cx| this.nodes.paint(bounds, &p, window, cx)).unwrap_or(false);
            if moves {
                window.on_next_frame(move |_, cx| {
                    let _ = this.update(cx, |_, cx| cx.notify());
                });
            }
        });
        let looks = self.mouse == Mouse::Look;
        let picture = picture
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                match e.keystroke.key.as_str() {
                    "+" | "=" if this.mouse == Mouse::Look => this.zoom(1.25, None, cx),
                    "-" if this.mouse == Mouse::Look => this.zoom(0.8, None, cx),
                    "0" if this.mouse == Mouse::Look => {
                        this.nodes.reset_view();
                        cx.notify();
                    }
                    _ if this.player.update(cx, |player, cx| player.on_key(e, cx)) => {}
                    _ => return,
                }
                cx.stop_propagation();
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_down))
            .on_mouse_move(cx.listener(Self::on_move))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, e, _, cx| this.on_up(false, e, cx)))
            .on_mouse_up(MouseButton::Right, cx.listener(|this, e, _, cx| this.on_up(true, e, cx)))
            .when(looks, |d| {
                d.cursor(if self.press.is_some() { CursorStyle::ClosedHand } else { CursorStyle::OpenHand }).on_scroll(cx.listener(|this, e: &ScrollEvent, _, cx| {
                    this.zoom(1.2f32.powf(f32::from(e.delta.pixel_delta(px(20.)).y) / 60.), Some(e.position), cx);
                }))
            });
        let tools = looks.then(|| {
            floating_tools(&p)
                .child(icon_button("zoom-in", "icons/plus.svg", "放大（+）", &p).on_click(cx.listener(|this, _, _, cx| this.zoom(1.25, None, cx))))
                .child(icon_button("zoom-out", "icons/minus.svg", "缩小（−）", &p).on_click(cx.listener(|this, _, _, cx| this.zoom(0.8, None, cx))))
                .when(self.nodes.is_view_moved(), |d| {
                    d.child(icon_button("zoom-reset", "icons/maximize.svg", "显示全部（0）", &p).on_click(cx.listener(|this, _, _, cx| {
                        this.nodes.reset_view();
                        cx.notify();
                    })))
                })
        });
        let (tone, text) = if self.player.read(cx).is_at_end() && !self.result.is_empty() { (Tone::Done, self.result.clone()) } else { (Tone::Step, self.text.clone()) };
        div()
            .size_full()
            .flex()
            .flex_col()
            .when(!self.legend.is_empty(), |d| d.child(div().flex_none().px_4().py_2().bg(p.surface).child(roles::legend(self.legend, &p))))
            .child(div().relative().flex_1().min_h_0().flex().flex_col().child(picture).children(tools))
            .child(note(tone, text, self.aside.clone(), &p))
            .child(self.player.clone())
    }
}
