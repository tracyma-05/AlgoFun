//! Plays the steps of an algorithm: where it is, how fast it goes, and the buttons for it.

use super::slider::{Amount, Range, slider};
use super::{choice, filled_icon_button, icon_button};
use crate::app::AlgoFun;
use crate::theme::Palette;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::time::Duration;

const TICK: Duration = Duration::from_millis(16);
const SPEEDS: [f32; 8] = [0.1, 0.25, 0.5, 1., 2., 4., 8., 16.];

pub struct Player {
    app: Entity<AlgoFun>,
    at: usize,
    /// Number of steps, at least 1.
    len: usize,
    playing: Option<Task<()>>,
}

/// Steps per second. Short runs are slow enough to read every note; long ones take under a minute.
fn rate(len: usize, speed: f32) -> f64 {
    let steps = (len.max(2) - 1) as f64;
    let seconds = (steps / 1.4).min(9. + 3. * steps.ln());
    steps / seconds * speed as f64
}

impl Player {
    pub fn new(app: Entity<AlgoFun>) -> Self {
        Self { app, at: 0, len: 1, playing: None }
    }

    pub fn at(&self) -> usize {
        self.at
    }

    pub fn is_at_end(&self) -> bool {
        self.at + 1 >= self.len
    }

    pub fn is_playing(&self) -> bool {
        self.playing.is_some()
    }

    fn rate(&self, cx: &App) -> f64 {
        rate(self.len, self.app.read(cx).settings.speed)
    }

    /// Time from one step to the next.
    pub fn pace(&self, cx: &App) -> Duration {
        Duration::from_secs_f64(1. / self.rate(cx))
    }

    /// For something new to play, from the start or from its end.
    pub fn load(&mut self, len: usize, at_end: bool, cx: &mut Context<Self>) {
        self.len = len.max(1);
        self.at = if at_end { self.len - 1 } else { 0 };
        self.playing = None;
        cx.notify();
    }

    pub fn seek(&mut self, to: usize, cx: &mut Context<Self>) {
        self.playing = None;
        self.at = to.min(self.len - 1);
        cx.notify();
    }

    pub fn play(&mut self, cx: &mut Context<Self>) {
        if self.is_at_end() {
            self.at = 0;
        }
        let rate = self.rate(cx);
        let (from, started) = (self.at, cx.background_executor().now());
        let pause = TICK.max(Duration::from_secs_f64(1. / rate));
        self.playing = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(pause).await;
                let now = cx.background_executor().now();
                // A little early is on time, or a step would wait for the next tick.
                let steps = (now.duration_since(started) + TICK / 2).as_secs_f64() * rate;
                let goes_on = this.update(cx, |this, cx| {
                    let at = (from + steps as usize).min(this.len - 1);
                    if at != this.at {
                        this.at = at;
                        cx.notify();
                    }
                    if this.is_at_end() {
                        this.playing = None;
                        cx.notify();
                    }
                    this.playing.is_some()
                });
                if !goes_on.unwrap_or(false) {
                    break;
                }
            }
        }));
        cx.notify();
    }

    pub fn toggle(&mut self, cx: &mut Context<Self>) {
        if self.playing.take().is_none() {
            self.play(cx);
        }
        cx.notify();
    }

    fn set_speed(&mut self, speed: f32, cx: &mut Context<Self>) {
        self.app.update(cx, |app, cx| app.update_settings(|s| s.speed = speed, cx));
        if self.is_playing() {
            self.play(cx);
        }
        cx.notify();
    }

    /// The keys of a picture that is played. Returns whether it was one of them.
    pub fn on_key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        if e.keystroke.modifiers.modified() {
            return false;
        }
        match e.keystroke.key.as_str() {
            "space" => self.toggle(cx),
            "left" => self.seek(self.at.saturating_sub(1), cx),
            "right" => self.seek(self.at + 1, cx),
            "home" => self.seek(0, cx),
            "end" => self.seek(usize::MAX, cx),
            _ => return false,
        }
        true
    }
}

impl Render for Player {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let speed = self.app.read(cx).settings.speed;
        let playing = self.is_playing();
        let (glyph, label) = if playing { ("icons/pause.svg", "暂停（空格）") } else { ("icons/play.svg", "播放（空格）") };
        let faded = |b: Stateful<Div>, off: bool| b.when(off, |b| b.opacity(0.4));
        let (at_start, at_end) = (self.at == 0, self.is_at_end());
        let this = cx.entity();
        let speeds = SPEEDS.map(|s| (s, SharedString::from(format!("{s}×")))).to_vec();
        let position = Amount { name: "步骤", value: self.at as f64, range: Range::new(0., (self.len - 1).max(1) as f64, 1.) };
        let position = slider(position, &p, window, cx, |this, to, _, cx| this.seek(to as usize, cx));
        div()
            .id("transport")
            .role(Role::Group)
            .aria_label("播放控制")
            .h(px(52.))
            .px_3()
            .flex()
            .items_center()
            .gap_1()
            .child(faded(icon_button("first", "icons/skip-back.svg", "回到开头（Home）", &p), at_start).on_click(cx.listener(|this, _, _, cx| this.seek(0, cx))))
            .child(faded(icon_button("back", "icons/step-back.svg", "上一步（←）", &p), at_start).on_click(cx.listener(|this, _, _, cx| this.seek(this.at.saturating_sub(1), cx))))
            .child(filled_icon_button("play", glyph, label, &p).on_click(cx.listener(|this, _, _, cx| this.toggle(cx))))
            .child(faded(icon_button("next", "icons/step-forward.svg", "下一步（→）", &p), at_end).on_click(cx.listener(|this, _, _, cx| this.seek(this.at + 1, cx))))
            .child(faded(icon_button("last", "icons/skip-forward.svg", "到结尾（End）", &p), at_end).on_click(cx.listener(|this, _, _, cx| this.seek(usize::MAX, cx))))
            .child(div().flex_1().min_w(px(60.)).px_2().child(position))
            .child(div().flex_none().text_sm().text_color(p.muted).child(format!("{} / {}", self.at, self.len - 1)))
            .child(div().flex_none().pl_2().child(choice("speed", "速度", speeds, speed, &p, move |speed, _, cx| this.update(cx, |this, cx| this.set_speed(speed, cx)))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Settings;
    // `gpui_kit::*` has a macro of the same name.
    use std::prelude::v1::test;

    #[test]
    fn long_runs_do_not_take_forever() {
        assert!((rate(5, 1.) - 1.4).abs() < 1e-9);
        for len in [100, 2_000, 150_000] {
            let seconds = len as f64 / rate(len, 1.);
            assert!((20. ..50.).contains(&seconds), "{len}: {seconds}");
        }
        assert_eq!(rate(100, 4.), 4. * rate(100, 1.));
    }

    #[gpui_kit::test]
    fn plays_to_the_end_and_stops(cx: &mut TestAppContext) {
        let app = cx.new(|_| AlgoFun::new(Settings::default()));
        let player = cx.new(|_| Player::new(app));
        player.update(cx, |p, cx| {
            p.load(200, false, cx);
            p.play(cx);
        });
        let mut last = 0;
        for _ in 0..10 {
            cx.executor().advance_clock(Duration::from_secs(1));
            cx.run_until_parked();
            let at = player.read_with(cx, |p, _| p.at);
            assert!(at > last && at < 199, "{at}");
            last = at;
        }
        player.update(cx, |p, cx| p.toggle(cx));
        cx.executor().advance_clock(Duration::from_secs(60));
        cx.run_until_parked();
        assert_eq!(player.read_with(cx, |p, _| (p.at, p.is_playing())), (last, false));
        player.update(cx, |p, cx| p.play(cx));
        for _ in 0..4000 {
            cx.executor().advance_clock(TICK);
            cx.run_until_parked();
        }
        assert_eq!(player.read_with(cx, |p, _| (p.at, p.is_playing())), (199, false));
        player.update(cx, |p, cx| p.play(cx));
        assert_eq!(player.read_with(cx, |p, _| p.at), 0);
        player.update(cx, |p, cx| p.seek(500, cx));
        assert_eq!(player.read_with(cx, |p, _| (p.at, p.is_playing())), (199, false));
    }
}
