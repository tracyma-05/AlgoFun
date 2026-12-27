//! Fractals. They are drawn in the background; GPUI shows each as one picture.

use super::slider::{Amount, Range, labeled};
use super::stage::{Tone, note, stage, toolbar};
use super::{choice, floating_tools, icon_button};
use crate::theme::Palette;
use algo_fractal::{Canvas, Fractal, Picture, View};
use gpui_kit::component::Sizable;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::*;
use image::{Frame, RgbaImage};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const KEY_ZOOM: f64 = 1.25;
const KEY_PAN: f32 = 60.;
/// After the last change, until the smooth picture is drawn.
const SETTLE: Duration = Duration::from_millis(140);

/// Everything a picture depends on.
#[derive(Debug, Clone, PartialEq)]
struct Shot {
    params: Vec<f64>,
    palette: usize,
    view: View,
    size: [u32; 2],
    background: [u8; 3],
    /// Drawn with several samples per pixel, once nothing moves.
    fine: bool,
}

/// Dropping it stops the drawing.
struct Job {
    shot: Shot,
    stop: Arc<AtomicBool>,
    _task: Task<()>,
}

impl Drop for Job {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

struct Shown {
    shot: Shot,
    image: Arc<RenderImage>,
    /// Pixels of the picture per world unit, without zoom.
    fit: f64,
}

pub struct FractalPage {
    fractal: &'static Fractal,
    params: Vec<f64>,
    palette: usize,
    view: View,
    moving: bool,
    settle: Option<Task<()>>,
    job: Option<Job>,
    shown: Option<Shown>,
    /// Replaced pictures, released with the next paint.
    stale: Vec<Arc<RenderImage>>,
    dragged_from: Option<Point<Pixels>>,
    scale: f32,
    bounds: Bounds<Pixels>,
    focus: FocusHandle,
}

impl FractalPage {
    pub fn new(fractal: &'static Fractal, cx: &mut Context<Self>) -> Self {
        cx.on_release(|this, cx| {
            for image in this.shown.take().map(|s| s.image).into_iter().chain(this.stale.drain(..)) {
                cx.drop_image(image, None);
            }
        })
        .detach();
        Self {
            fractal,
            params: fractal.defaults(),
            palette: 0,
            view: View::default(),
            moving: false,
            settle: None,
            job: None,
            shown: None,
            stale: Vec::new(),
            dragged_from: None,
            scale: 1.,
            bounds: Bounds::default(),
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.focus.focus(window, cx);
    }

    fn moved(&mut self, cx: &mut Context<Self>) {
        self.moving = true;
        self.settle = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTLE).await;
            let _ = this.update(cx, |this, cx| {
                (this.moving, this.settle) = (false, None);
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn zoom(&mut self, factor: f64, at: Option<Point<Pixels>>, cx: &mut Context<Self>) {
        let Some(fit) = self.shown.as_ref().map(|s| s.fit) else { return };
        let zoom = (self.view.zoom * factor).clamp(0.5, self.fractal.max_zoom());
        let center = self.bounds.center();
        let from_center = at.map_or([0.; 2], |at| [at.x - center.x, at.y - center.y].map(|d| f64::from(f32::from(d) * self.scale)));
        for (offset, d) in self.view.offset.iter_mut().zip(from_center) {
            *offset += d / fit * (1. / self.view.zoom - 1. / zoom);
        }
        self.view.zoom = zoom;
        self.moved(cx);
    }

    fn pan(&mut self, by: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(fit) = self.shown.as_ref().map(|s| s.fit) else { return };
        let by = [by.x, by.y].map(|d| f64::from(f32::from(d) * self.scale));
        for (offset, d) in self.view.offset.iter_mut().zip(by) {
            *offset -= d / (fit * self.view.zoom);
        }
        self.moved(cx);
    }

    fn home(&mut self, cx: &mut Context<Self>) {
        self.view = View::default();
        self.moved(cx);
    }

    fn set_param(&mut self, i: usize, value: f64, cx: &mut Context<Self>) {
        if self.params[i] != value {
            self.params[i] = value;
            self.moved(cx);
        }
    }

    /// One picture at a time. A fine one is given up as soon as something changes; a quick one is finished, so that
    /// there is something to see while the view moves.
    fn draw(&mut self, shot: Shot, cx: &mut Context<Self>) {
        if self.shown.as_ref().is_some_and(|s| s.shot == shot) || shot.size.contains(&0) {
            return;
        }
        if self.job.as_ref().is_some_and(|job| job.shot == shot || !job.shot.fine) {
            return;
        }
        let stop = Arc::new(AtomicBool::new(false));
        let (fractal, wanted, flag) = (self.fractal, shot.clone(), stop.clone());
        let work = cx.background_spawn(async move {
            let canvas = Canvas { width: wanted.size[0], height: wanted.size[1], background: wanted.background, palette: wanted.palette, samples: if wanted.fine { 2 } else { 1 } };
            let Picture { pixels, width, height, fit } = fractal.render(&wanted.params, wanted.view, &canvas, &flag)?;
            Some((Arc::new(RenderImage::new([Frame::new(RgbaImage::from_raw(width, height, pixels)?)])), fit))
        });
        let task = cx.spawn(async move |this, cx| {
            let drawn = work.await;
            let _ = this.update(cx, |this, cx| {
                let Some(job) = this.job.take() else { return };
                if let Some((image, fit)) = drawn {
                    this.stale.extend(this.shown.replace(Shown { shot: job.shot.clone(), image, fit }).map(|s| s.image));
                }
                cx.notify();
            });
        });
        self.job = Some(Job { shot, stop, _task: task });
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, p: &Palette, window: &mut Window, cx: &mut Context<Self>) {
        for image in self.stale.drain(..) {
            let _ = window.drop_image(image);
        }
        (self.scale, self.bounds) = (window.scale_factor(), bounds);
        let ground = Rgba::from(p.surface);
        let shot = Shot {
            params: self.params.clone(),
            palette: self.palette,
            view: self.view,
            size: [bounds.size.width, bounds.size.height].map(|s| (f32::from(s) * self.scale).round().max(0.) as u32),
            background: [ground.r, ground.g, ground.b].map(|c| (c * 255.).round() as u8),
            fine: !self.moving,
        };
        self.draw(shot, cx);
        let Some(shown) = &self.shown else { return };
        // The last picture stands in for the next one: moved and stretched to where it belongs.
        let factor = self.view.zoom / shown.shot.view.zoom;
        let size = size(px((shown.shot.size[0] as f64 / f64::from(self.scale) * factor) as f32), px((shown.shot.size[1] as f64 / f64::from(self.scale) * factor) as f32));
        let unit = shown.fit * self.view.zoom / f64::from(self.scale);
        let shift = [0, 1].map(|i| px(((shown.shot.view.offset[i] - self.view.offset[i]) * unit) as f32));
        let place = Bounds::centered_at(bounds.center() + point(shift[0], shift[1]), size);
        if factor < 40. {
            let _ = window.paint_image(place, place, Corners::default(), shown.image.clone(), 0, false);
        }
    }

    fn on_key(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if e.keystroke.modifiers.control || e.keystroke.modifiers.alt {
            return;
        }
        let step = px(KEY_PAN);
        match e.keystroke.key.as_str() {
            "left" => self.pan(point(step, px(0.)), cx),
            "right" => self.pan(point(-step, px(0.)), cx),
            "up" => self.pan(point(px(0.), step), cx),
            "down" => self.pan(point(px(0.), -step), cx),
            "+" | "=" => self.zoom(KEY_ZOOM, None, cx),
            "-" => self.zoom(1. / KEY_ZOOM, None, cx),
            "0" | "home" => self.home(cx),
            _ => return,
        }
        cx.stop_propagation();
    }
}

fn times(zoom: f64) -> String {
    match zoom {
        z if z < 100. => format!("{}×", (z * 100.).round() / 100.),
        z if z < 1e6 => format!("{}×", z.round()),
        z => format!("{z:.1e}×"),
    }
}

impl Render for FractalPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let mut controls = toolbar(&p);
        for (i, param) in self.fractal.params.iter().enumerate() {
            let amount = Amount { name: param.label, value: self.params[i], range: Range::new(param.min, param.max, param.step) };
            controls = controls.child(labeled(amount, 150., &p, window, cx, move |this, value, _, cx| this.set_param(i, value, cx)));
        }
        if !self.fractal.presets.is_empty() {
            let (this, presets) = (cx.entity(), self.fractal.presets);
            let menu = Button::new("presets").small().outline().dropdown_caret(true).label("预设").dropdown_menu(move |menu, _, _| {
                presets.iter().fold(menu, |menu, preset| {
                    let this = this.clone();
                    menu.item(PopupMenuItem::new(preset.label).on_click(move |_, _, cx| {
                        this.update(cx, |this, cx| {
                            this.params = preset.values.to_vec();
                            this.home(cx);
                        })
                    }))
                })
            });
            controls = controls.child(menu);
        }
        let palettes = self.fractal.palettes().iter().enumerate().map(|(i, palette)| (i, palette.label.into())).collect();
        let owner = cx.entity();
        let palette = choice("palette", "配色", palettes, self.palette, &p, move |i, _, cx| {
            owner.update(cx, |this, cx| {
                this.palette = i;
                cx.notify();
            })
        });
        let this = cx.weak_entity();
        let picture = stage(&self.focus, "分形图。方向键平移，加减号缩放，0 复位", &p, move |bounds, window, cx| {
            let _ = this.update(cx, |this, cx| this.paint(bounds, &p, window, cx));
        });
        let picture = picture
            .cursor(if self.dragged_from.is_some() { CursorStyle::ClosedHand } else { CursorStyle::OpenHand })
            .on_key_down(cx.listener(Self::on_key))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &MouseDownEvent, _, cx| {
                    this.dragged_from = Some(e.position);
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| {
                let Some(from) = this.dragged_from else { return };
                if e.pressed_button != Some(MouseButton::Left) {
                    // Released outside the window.
                    this.dragged_from = None;
                    return cx.notify();
                }
                this.dragged_from = Some(e.position);
                this.pan(e.position - from, cx);
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.dragged_from = None;
                    cx.notify();
                }),
            )
            .on_scroll(cx.listener(|this, e: &ScrollEvent, _, cx| {
                this.zoom(KEY_ZOOM.powf(f64::from(f32::from(e.delta.pixel_delta(px(20.)).y)) / 60.), Some(e.position), cx);
            }));
        let tools = floating_tools(&p)
            .child(icon_button("zoom-in", "icons/plus.svg", "放大（+）", &p).on_click(cx.listener(|this, _, _, cx| this.zoom(KEY_ZOOM, None, cx))))
            .child(icon_button("zoom-out", "icons/minus.svg", "缩小（−）", &p).on_click(cx.listener(|this, _, _, cx| this.zoom(1. / KEY_ZOOM, None, cx))))
            .child(icon_button("home", "icons/maximize.svg", "复位（0）", &p).on_click(cx.listener(|this, _, _, cx| this.home(cx))));
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(controls.child(palette))
            .child(div().relative().flex_1().min_h_0().flex().flex_col().child(picture).child(tools))
            .child(note(Tone::Step, "滚轮缩放，拖动平移", format!("放大 {}", times(self.view.zoom)), &p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // `gpui_kit::*` has a macro of the same name.
    use gpui_kit::test::TestWindowExt;
    use std::prelude::v1::test;

    fn settle(window: WindowHandle<FractalPage>, cx: &mut TestAppContext) {
        for _ in 0..4 {
            cx.executor().advance_clock(SETTLE * 2);
            cx.run_until_parked();
            cx.update_window(window.into(), |_, window, cx| window.render_frame(cx)).unwrap();
        }
    }

    #[gpui_kit::test]
    fn zooming_keeps_the_place_and_releases_old_pictures(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::theme::apply(&Default::default(), cx);
        });
        let window = cx.open_window(size(px(700.), px(500.)), |_, cx| FractalPage::new(algo_fractal::find("fractal.julia").unwrap(), cx));
        settle(window, cx);
        for _ in 0..4 {
            window
                .update(cx, |v, _, cx| {
                    let at = v.bounds.origin + point(px(200.), px(100.));
                    let world = |v: &FractalPage| {
                        let center = v.bounds.center();
                        let unit = v.shown.as_ref().unwrap().fit * v.view.zoom / f64::from(v.scale);
                        [f64::from(f32::from(at.x - center.x)) / unit + v.view.offset[0], f64::from(f32::from(at.y - center.y)) / unit + v.view.offset[1]]
                    };
                    let before = world(v);
                    v.zoom(2., Some(at), cx);
                    let after = world(v);
                    assert!((before[0] - after[0]).abs() < 1e-9 && (before[1] - after[1]).abs() < 1e-9);
                })
                .unwrap();
            settle(window, cx);
            window
                .read_with(cx, |v, _| {
                    let shown = v.shown.as_ref().unwrap();
                    assert!(shown.shot.view == v.view && shown.shot.fine && v.stale.is_empty() && v.job.is_none());
                })
                .unwrap();
        }
    }

    #[test]
    fn zoom_is_short_to_read() {
        assert_eq!([1., 1.25, 1234.4, 3.2e9].map(times), ["1×", "1.25×", "1234×", "3.2e9×"]);
    }
}
