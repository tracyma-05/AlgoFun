//! A slider for a number.

use super::{KeyboardExt, Outline};
use crate::theme::Palette;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::cell::Cell;
use std::rc::Rc;

const HEIGHT: f32 = 24.;
const THUMB: f32 = 14.;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Range {
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

impl Range {
    pub fn new(min: f64, max: f64, step: f64) -> Self {
        Self { min, max, step }
    }

    fn snap(self, value: f64) -> f64 {
        let n = ((value - self.min) / self.step).round();
        // Rounded once more; `3 * 0.1` is not 0.3.
        let digits = 1e9;
        ((self.min + n * self.step) * digits).round() / digits
    }

    fn clamp(self, value: f64) -> f64 {
        self.snap(value).clamp(self.min, self.max)
    }

    pub fn show(self, value: f64) -> String {
        let digits = (0..6).find(|d| (self.step * 10f64.powi(*d)).fract().abs() < 1e-6).unwrap_or(6);
        format!("{value:.*}", digits as usize)
    }
}

/// What a slider changes.
#[derive(Debug, Clone, Copy)]
pub struct Amount {
    pub name: &'static str,
    pub value: f64,
    pub range: Range,
}

/// `on_slide` gets a value that is a whole number of steps from the lowest one.
pub fn slider<V: 'static>(
    Amount { name, value, range }: Amount,
    p: &Palette,
    window: &mut Window,
    cx: &mut Context<V>,
    on_slide: impl Fn(&mut V, f64, &mut Window, &mut Context<V>) + 'static,
) -> Stateful<Div> {
    let dragging = window.use_keyed_state(name, cx, |_, _| false);
    let bounds: Rc<Cell<Bounds<Pixels>>> = Rc::default();
    let at = {
        let bounds = bounds.clone();
        move |x: Pixels| {
            let b = bounds.get();
            let part = f32::from(x - b.left() - px(THUMB / 2.)) / f32::from(b.size.width - px(THUMB)).max(1.);
            range.clamp(range.min + part.clamp(0., 1.) as f64 * (range.max - range.min))
        }
    };
    let part = ((value - range.min) / (range.max - range.min).max(f64::MIN_POSITIVE)).clamp(0., 1.) as f32;
    let on_slide = Rc::new(on_slide);
    let this = cx.weak_entity();
    let (track, accent) = (p.border_strong, p.accent);
    let (go, slide, keyed, drag) = (at.clone(), on_slide.clone(), on_slide.clone(), dragging.clone());
    div()
        .id(name)
        .h(px(HEIGHT))
        .w_full()
        .rounded_md()
        .cursor_pointer()
        .keyboard(Outline::Inside, p)
        .role(Role::Slider)
        .aria_label(name)
        .aria_numeric_value(value)
        .aria_min_numeric_value(range.min)
        .aria_max_numeric_value(range.max)
        .aria_numeric_value_step(range.step)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, e: &MouseDownEvent, window, cx| {
                drag.update(cx, |d, cx| {
                    *d = true;
                    cx.notify();
                });
                slide(this, go(e.position.x), window, cx);
                cx.stop_propagation();
            }),
        )
        .on_key_down(cx.listener(move |this, e: &KeyDownEvent, window, cx| {
            let to = match e.keystroke.key.as_str() {
                _ if e.keystroke.modifiers.modified() => return,
                "left" | "down" => value - range.step,
                "right" | "up" => value + range.step,
                "pagedown" => value - 10. * range.step,
                "pageup" => value + 10. * range.step,
                "home" => range.min,
                "end" => range.max,
                _ => return,
            };
            keyed(this, range.clamp(to), window, cx);
            cx.stop_propagation();
        }))
        .child(
            canvas(
                move |b, _, _| bounds.set(b),
                move |b, _, window, cx| {
                    let middle = b.top() + b.size.height / 2.;
                    let bar = |to: Pixels, color: Hsla| fill(Bounds::new(point(b.left(), middle - px(2.)), size(to, px(4.))), color).corner_radii(px(2.));
                    let x = (b.size.width - px(THUMB)) * part;
                    window.paint_quad(bar(b.size.width, track));
                    window.paint_quad(bar(x + px(THUMB / 2.), accent));
                    window.paint_quad(fill(Bounds::new(point(b.left() + x, middle - px(THUMB / 2.)), size(px(THUMB), px(THUMB))), accent).corner_radii(px(THUMB / 2.)));
                    if !*dragging.read(cx) {
                        return;
                    }
                    // The mouse may leave the slider, and the window.
                    let released = dragging.clone();
                    window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                        if !phase.bubble() {
                            return;
                        }
                        if e.pressed_button == Some(MouseButton::Left) {
                            let _ = this.update(cx, |this, cx| on_slide(this, at(e.position.x), window, cx));
                        } else {
                            dragging.update(cx, |d, cx| {
                                *d = false;
                                cx.notify();
                            });
                        }
                    });
                    window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                        if phase.bubble() {
                            released.update(cx, |d, cx| {
                                *d = false;
                                cx.notify();
                            });
                        }
                    });
                },
            )
            .size_full(),
        )
}

/// A slider in a toolbar, with its name in front and its value behind.
pub fn labeled<V: 'static>(
    amount: Amount,
    width: f32,
    p: &Palette,
    window: &mut Window,
    cx: &mut Context<V>,
    on_slide: impl Fn(&mut V, f64, &mut Window, &mut Context<V>) + 'static,
) -> Div {
    let Amount { name, value, range } = amount;
    let room = [range.min, range.max].map(|v| range.show(v).len()).into_iter().max().unwrap_or(1);
    div()
        .flex()
        .items_center()
        .gap_1p5()
        .text_sm()
        .child(div().flex_none().text_color(p.muted).child(name))
        .child(div().w(px(width)).child(slider(amount, p, window, cx, on_slide)))
        .child(div().flex_none().min_w(px(room as f32 * 8. + 2.)).child(range.show(value)))
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` has a macro of the same name.
    use std::prelude::v1::test;

    #[test]
    fn values_are_whole_steps() {
        let r = Range::new(0.5, 0.8, 0.01);
        assert_eq!((r.clamp(0.7199), r.clamp(3.), r.show(0.7)), (0.72, 0.8, "0.70".to_string()));
        assert_eq!(Range::new(15., 101., 2.).clamp(40.2), 41.);
        assert_eq!((Range::new(5., 300., 5.).show(60.), Range::new(-2., 2., 0.001).show(-0.123)), ("60".to_string(), "-0.123".to_string()));
    }
}
