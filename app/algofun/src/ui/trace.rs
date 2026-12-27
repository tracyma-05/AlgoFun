//! Sorting, and the algorithms that take what the user types.

use super::cells::{self, Kind};
use super::player::Player;
use super::roles;
use super::scenes::Start;
use super::slider::{Amount, Range, labeled};
use super::stage::{Tone, note, problem, stage, toolbar};
use super::{choice, primary_button, text_button};
use crate::app::AlgoFun;
use crate::theme::Palette;
use algo_classic::method::{self, Method};
use algo_classic::sort::{self, Data};
use algo_steps::trace::{Playback, Trace};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::sync::Arc;

/// A recorded run with its player.
pub struct TraceView {
    player: Entity<Player>,
    playback: Option<Playback>,
    kind: Kind,
    focus: FocusHandle,
    _sub: Subscription,
}

impl TraceView {
    pub fn new(app: Entity<AlgoFun>, kind: Kind, cx: &mut Context<Self>) -> Self {
        let player = cx.new(|_| Player::new(app));
        let sub = cx.observe(&player, |this, player, cx| {
            let at = player.read(cx).at();
            if let Some(playback) = this.playback.as_mut().filter(|b| b.at() != at) {
                playback.seek(at);
            }
            cx.notify();
        });
        Self { player, playback: None, kind, focus: cx.focus_handle().tab_index(0).tab_stop(true), _sub: sub }
    }

    pub fn load(&mut self, trace: Trace, start: Start, cx: &mut Context<Self>) {
        let len = trace.len();
        self.playback = Some(Playback::new(Arc::new(trace)));
        self.player.update(cx, |player, cx| {
            player.load(len, start == Start::AtEnd, cx);
            if start == Start::Playing {
                player.play(cx);
            }
        });
        cx.notify();
    }

    pub fn focus_handle(&self) -> FocusHandle {
        self.focus.clone()
    }

    fn note(&self, cx: &App) -> (Tone, String, String) {
        let Some(playback) = &self.playback else { return (Tone::Step, String::new(), String::new()) };
        let (trace, at) = (playback.trace(), playback.at());
        let (compares, writes) = trace.counts(at);
        // Algorithms that never write say nothing about it.
        let (all_compares, all_writes) = trace.counts(trace.len() - 1);
        let counts = [("比较", compares, all_compares), ("写入", writes, all_writes)];
        let counts: Vec<String> = counts.iter().filter(|c| c.2 > 0).map(|(name, n, _)| format!("{name} {n} 次")).collect();
        let aside = counts.join(" · ");
        if self.player.read(cx).is_at_end() && !trace.result.is_empty() { (Tone::Done, trace.result.clone(), aside) } else { (Tone::Step, trace.note(at), aside) }
    }
}

impl Render for TraceView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let legend = self.playback.as_ref().map(|b| b.trace().legend).unwrap_or_default();
        let (tone, text, aside) = self.note(cx);
        let this = cx.weak_entity();
        let picture = stage(&self.focus, "算法演示。空格播放或暂停，左右方向键一步步看", &p, move |bounds, window, cx| {
            let _ = this.update(cx, |this, cx| {
                if let Some(playback) = &this.playback {
                    cells::paint(playback, this.kind, bounds, &p, window, cx);
                }
            });
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .when(!legend.is_empty(), |d| d.child(div().flex_none().px_4().py_2().bg(p.surface).child(roles::legend(legend, &p))))
            .child(picture.on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                if this.player.update(cx, |player, cx| player.on_key(e, cx)) {
                    cx.stop_propagation();
                }
            })))
            .child(note(tone, text, aside, &p))
            .child(self.player.clone())
    }
}

const COUNTS: Range = Range { min: 5., max: sort::MAX_COUNT as f64, step: 5. };
const BOUNDS: Range = Range { min: 10., max: sort::MAX_BOUND as f64, step: 10. };

/// The data stays the same from one sorting algorithm to the next, so that they can be compared.
pub struct SortPage {
    id: &'static str,
    data: Data,
    count: usize,
    bound: usize,
    seed: u64,
    view: Entity<TraceView>,
    working: Option<Task<()>>,
}

impl SortPage {
    pub fn new(app: Entity<AlgoFun>, id: &'static str, cx: &mut Context<Self>) -> Self {
        let view = cx.new(|cx| TraceView::new(app, Kind::Values, cx));
        let mut page = Self { id, data: Data::ALL[0].0, count: 60, bound: 100, seed: super::fresh_seed(), view, working: None };
        page.run(Start::AtStart, cx);
        page
    }

    pub fn show(&mut self, id: &'static str, cx: &mut Context<Self>) {
        self.id = id;
        self.run(Start::AtStart, cx);
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.view.read(cx).focus_handle().focus(window, cx);
    }

    fn run(&mut self, start: Start, cx: &mut Context<Self>) {
        let (id, data, count, bound, seed) = (self.id, self.data, self.count, self.bound, self.seed);
        let work = cx.background_spawn(async move { sort::run(id, &data.generate(count, bound, seed), seed) });
        self.working = Some(cx.spawn(async move |this, cx| {
            let trace = work.await;
            let _ = this.update(cx, |this, cx| {
                this.working = None;
                if let Some(trace) = trace {
                    this.view.update(cx, |view, cx| view.load(trace, start, cx));
                }
            });
        }));
        cx.notify();
    }
}

impl Render for SortPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let this = cx.entity();
        let kinds = Data::ALL.map(|(data, label)| (data, label.into())).to_vec();
        let data = choice("data", "数据", kinds, self.data, &p, move |data, _, cx| {
            this.update(cx, |this, cx| {
                this.data = data;
                this.run(Start::AtStart, cx);
            })
        });
        let count = Amount { name: "数量", value: self.count as f64, range: COUNTS };
        let count = labeled(count, 130., &p, window, cx, |this, count, _, cx| {
            if this.count != count as usize {
                this.count = count as usize;
                this.run(Start::AtStart, cx);
            }
        });
        let bound = Amount { name: "最大值", value: self.bound as f64, range: BOUNDS };
        let bound = labeled(bound, 110., &p, window, cx, |this, bound, _, cx| {
            if this.bound != bound as usize {
                this.bound = bound as usize;
                this.run(Start::AtStart, cx);
            }
        });
        let again = text_button("again", "换一组数据", &p).on_click(cx.listener(|this, _, _, cx| {
            this.seed = super::fresh_seed();
            this.run(Start::AtStart, cx);
        }));
        div().size_full().flex().flex_col().child(toolbar(&p).child(data).child(count).child(bound).child(again)).child(div().flex_1().min_h_0().child(self.view.clone()))
    }
}

pub struct MethodPage {
    method: &'static Method,
    inputs: Vec<Entity<InputState>>,
    error: Option<String>,
    view: Entity<TraceView>,
    working: Option<Task<()>>,
    _subs: Vec<Subscription>,
}

impl MethodPage {
    pub fn new(app: Entity<AlgoFun>, method: &'static Method, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut subs = Vec::new();
        let inputs = method.inputs.iter().map(|input| {
            let state = cx.new(|cx| InputState::new(window, cx).default_value(input.value).placeholder(input.hint));
            subs.push(cx.subscribe(&state, |this: &mut Self, _, e: &InputEvent, cx| {
                if matches!(e, InputEvent::PressEnter { .. }) {
                    this.run(Start::Playing, cx);
                }
            }));
            state
        });
        let inputs = inputs.collect();
        let mut page = Self { method, inputs, error: None, view: cx.new(|cx| TraceView::new(app, Kind::Values, cx)), working: None, _subs: subs };
        page.run(Start::AtStart, cx);
        page
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.view.read(cx).focus_handle().focus(window, cx);
    }

    fn run(&mut self, start: Start, cx: &mut Context<Self>) {
        let method = self.method;
        let values: Vec<SharedString> = self.inputs.iter().map(|i| i.read(cx).value()).collect();
        let work = cx.background_spawn(async move { method.run(&values.iter().map(|v| v.as_ref()).collect::<Vec<_>>()) });
        self.working = Some(cx.spawn(async move |this, cx| {
            let outcome = work.await;
            let _ = this.update(cx, |this, cx| {
                this.working = None;
                this.error = match outcome {
                    Ok(trace) => {
                        this.view.update(cx, |view, cx| view.load(trace, start, cx));
                        None
                    }
                    Err(why) => Some(why),
                };
                cx.notify();
            });
        }));
    }

    fn restore(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for (state, input) in self.inputs.iter().zip(self.method.inputs) {
            state.update(cx, |state, cx| state.set_value(input.value, window, cx));
        }
        self.run(Start::AtStart, cx);
    }
}

/// Wide enough for the example, and for something a little longer.
fn input_width(input: &method::Input) -> f32 {
    let units: usize = input.value.chars().map(|c| if c.is_ascii() { 1 } else { 2 }).sum();
    (units as f32 * 8.5 + 50.).clamp(90., 420.)
}

impl Render for MethodPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let fields = self.inputs.iter().zip(self.method.inputs).map(|(state, input)| {
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .text_sm()
                .child(div().flex_none().text_color(p.muted).child(input.label))
                .child(div().w(px(input_width(input))).child(Input::new(state).aria_label(format!("{}（{}）", input.label, input.hint))))
        });
        let controls = toolbar(&p)
            .children(fields)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(primary_button("run", "运行", &p).on_click(cx.listener(|this, _, _, cx| this.run(Start::Playing, cx))))
                    .child(text_button("restore", "恢复示例", &p).on_click(cx.listener(|this, _, window, cx| this.restore(window, cx)))),
            )
            .children(self.error.clone().map(|why| problem(why, &p)));
        div().size_full().flex().flex_col().child(controls).child(div().flex_1().min_h_0().child(self.view.clone()))
    }
}
