//! Fractals as images. Everything here takes a while: call it from a background thread.

mod cloud;
mod escape;
mod geometry;
mod palette;
mod turtle;

use std::sync::atomic::AtomicBool;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Param {
    pub label: &'static str,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub default: f64,
}

impl Param {
    const fn new(label: &'static str, min: f64, max: f64, step: f64, default: f64) -> Self {
        Self { label, min, max, step, default }
    }
}

/// Where to look: an offset from the middle in world units, and how many times larger than the whole picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub offset: [f64; 2],
    pub zoom: f64,
}

impl Default for View {
    fn default() -> Self {
        Self { offset: [0.; 2], zoom: 1. }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    /// Behind drawings; fractals that fill the plane ignore it.
    pub background: [u8; 3],
    /// Index into [`Fractal::palettes`].
    pub palette: usize,
    /// Samples per pixel and direction, for fractals that fill the plane.
    pub samples: u32,
}

pub struct Picture {
    /// Blue, green, red, alpha; opaque.
    pub pixels: Vec<u8>,
    pub width: u32,
    pub height: u32,
    /// Pixels per world unit without zoom. y points down in both.
    pub fit: f64,
}

/// Values for the parameters that give a well-known picture.
pub struct Preset {
    pub label: &'static str,
    pub values: &'static [f64],
}

enum Kind {
    Geometry(fn(&[f64]) -> geometry::Drawing),
    Cloud(cloud::Cloud),
    Escape(escape::Escape),
}

pub struct Fractal {
    pub id: &'static str,
    pub params: &'static [Param],
    pub presets: &'static [Preset],
    kind: Kind,
}

const DEPTH: &str = "迭代深度";
const ITERATIONS: Param = Param::new("最大迭代次数", 50., 3000., 50., 300.);

const fn drawing(id: &'static str, params: &'static [Param], draw: fn(&[f64]) -> geometry::Drawing) -> Fractal {
    Fractal { id, params, presets: &[], kind: Kind::Geometry(draw) }
}

pub const FRACTALS: &[Fractal] = &[
    drawing("fractal.tree", &[Param::new(DEPTH, 1., 14., 1., 11.), Param::new("分叉角度", 5., 90., 1., 25.), Param::new("长度比例", 0.5, 0.8, 0.01, 0.72)], geometry::tree),
    drawing("fractal.pythagoras", &[Param::new(DEPTH, 1., 14., 1., 10.), Param::new("角度", 20., 70., 1., 40.)], geometry::pythagoras),
    drawing("fractal.koch-curve", &[Param::new(DEPTH, 0., 8., 1., 4.)], |p| turtle::draw(&turtle::KOCH_CURVE, p[0], None)),
    drawing("fractal.koch-snowflake", &[Param::new(DEPTH, 0., 7., 1., 4.)], |p| turtle::draw(&turtle::KOCH_SNOWFLAKE, p[0], None)),
    drawing("fractal.cantor", &[Param::new(DEPTH, 1., 9., 1., 6.)], geometry::cantor),
    drawing("fractal.sierpinski-triangle", &[Param::new(DEPTH, 0., 9., 1., 6.)], geometry::triangle),
    drawing("fractal.sierpinski-carpet", &[Param::new(DEPTH, 0., 6., 1., 4.)], geometry::carpet),
    drawing("fractal.hilbert", &[Param::new(DEPTH, 1., 9., 1., 5.)], |p| turtle::draw(&turtle::HILBERT, p[0], None)),
    drawing("fractal.peano", &[Param::new(DEPTH, 1., 5., 1., 3.)], |p| turtle::draw(&turtle::PEANO, p[0], None)),
    drawing("fractal.gosper", &[Param::new(DEPTH, 1., 6., 1., 4.)], |p| turtle::draw(&turtle::GOSPER, p[0], None)),
    drawing("fractal.dragon", &[Param::new(DEPTH, 1., 18., 1., 12.)], |p| turtle::draw(&turtle::DRAGON, p[0], None)),
    drawing("fractal.levy", &[Param::new(DEPTH, 1., 17., 1., 12.)], |p| turtle::draw(&turtle::LEVY, p[0], None)),
    drawing("fractal.plant", &[Param::new(DEPTH, 1., 7., 1., 6.), Param::new("分叉角度", 10., 45., 1., 25.)], |p| turtle::draw(&turtle::PLANT, p[0], Some(p[1]))),
    Fractal { id: "fractal.fern", params: &[Param::new("点数（万）", 1., 500., 1., 100.)], presets: &[], kind: Kind::Cloud(cloud::Cloud::Fern) },
    Fractal {
        id: "fractal.chaos-game",
        params: &[Param::new("顶点数", 3., 8., 1., 3.), Param::new("移动比例", 0.3, 0.8, 0.01, 0.5), Param::new("点数（万）", 1., 500., 1., 100.)],
        presets: &[
            Preset { label: "三角形", values: &[3., 0.5, 100.] },
            Preset { label: "五边形", values: &[5., 0.62, 200.] },
            Preset { label: "六边形", values: &[6., 0.67, 200.] },
        ],
        kind: Kind::Cloud(cloud::Cloud::Chaos),
    },
    Fractal { id: "fractal.mandelbrot", params: &[ITERATIONS], presets: &[], kind: Kind::Escape(escape::Escape::Mandelbrot) },
    Fractal {
        id: "fractal.julia",
        params: &[Param::new("c 的实部", -2., 2., 0.001, -0.7), Param::new("c 的虚部", -2., 2., 0.001, 0.27), ITERATIONS],
        presets: &[
            Preset { label: "螺旋", values: &[-0.7, 0.27, 300.] },
            Preset { label: "兔子", values: &[-0.123, 0.745, 300.] },
            Preset { label: "树枝", values: &[0., 1., 300.] },
            Preset { label: "圣马可", values: &[-0.75, 0., 300.] },
            Preset { label: "星尘", values: &[0.285, 0.01, 500.] },
            Preset { label: "闪电", values: &[-0.835, -0.232, 500.] },
        ],
        kind: Kind::Escape(escape::Escape::Julia),
    },
    Fractal { id: "fractal.burning-ship", params: &[ITERATIONS], presets: &[], kind: Kind::Escape(escape::Escape::BurningShip) },
    Fractal { id: "fractal.newton", params: &[Param::new("次数 n（zⁿ = 1）", 3., 8., 1., 3.)], presets: &[], kind: Kind::Escape(escape::Escape::Newton) },
];

pub fn find(id: &str) -> Option<&'static Fractal> {
    FRACTALS.iter().find(|f| f.id == id)
}

impl Fractal {
    pub fn defaults(&self) -> Vec<f64> {
        self.params.iter().map(|p| p.default).collect()
    }

    pub fn palettes(&self) -> &'static [palette::Palette] {
        match self.kind {
            Kind::Escape(escape::Escape::Newton) | Kind::Geometry(_) | Kind::Cloud(_) => palette::DRAWN,
            Kind::Escape(_) => palette::DEEP,
        }
    }

    /// Beyond this there are no more details, or the numbers are not exact enough.
    pub fn max_zoom(&self) -> f64 {
        match self.kind {
            Kind::Geometry(_) => 2e3,
            Kind::Cloud(_) => 200.,
            Kind::Escape(_) => 1e12,
        }
    }

    /// `None` if it was cancelled, or if there is no room to draw on.
    pub fn render(&self, params: &[f64], view: View, canvas: &Canvas, cancel: &AtomicBool) -> Option<Picture> {
        if canvas.width == 0 || canvas.height == 0 {
            return None;
        }
        let value = |(i, p): (usize, &Param)| params.get(i).copied().filter(|v| v.is_finite()).unwrap_or(p.default).clamp(p.min, p.max);
        let params: Vec<f64> = self.params.iter().enumerate().map(value).collect();
        let palettes = self.palettes();
        let palette = &palettes[canvas.palette.min(palettes.len() - 1)];
        match &self.kind {
            Kind::Geometry(draw) => geometry::render(&draw(&params), view, canvas, palette, cancel),
            Kind::Cloud(cloud) => cloud::render(*cloud, &params, view, canvas, palette, cancel),
            Kind::Escape(escape) => escape::render(*escape, &params, view, canvas, palette, cancel),
        }
    }
}

pub use palette::Palette;

/// Maps the world to pixels.
#[derive(Debug, Clone, Copy)]
struct Projection {
    /// Pixels per world unit.
    scale: f64,
    fit: f64,
    /// The world point in the middle of the picture.
    center: [f64; 2],
    half: [f64; 2],
}

impl Projection {
    /// `low` and `high` are the corners of what is seen without zoom.
    fn new(low: [f64; 2], high: [f64; 2], view: View, canvas: &Canvas) -> Self {
        const MARGIN: f64 = 1.06;
        let size = [canvas.width as f64, canvas.height as f64];
        let extent = [0, 1].map(|i| (high[i] - low[i]).max(1e-9) * MARGIN);
        let fit = (size[0] / extent[0]).min(size[1] / extent[1]);
        Self {
            scale: fit * view.zoom.max(1e-3),
            fit,
            center: [0, 1].map(|i| low[i].midpoint(high[i]) + view.offset[i]),
            half: size.map(|s| s / 2.),
        }
    }

    fn to_pixel(self, at: [f64; 2]) -> [f64; 2] {
        [0, 1].map(|i| (at[i] - self.center[i]) * self.scale + self.half[i])
    }

    fn to_world(self, pixel: [f64; 2]) -> [f64; 2] {
        [0, 1].map(|i| (pixel[i] - self.half[i]) / self.scale + self.center[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::Ordering;

    const CANVAS: Canvas = Canvas { width: 160, height: 120, background: [250, 250, 250], palette: 0, samples: 1 };

    fn colors(picture: &Picture) -> usize {
        let mut colors: Vec<&[u8]> = picture.pixels.chunks_exact(4).collect();
        assert_eq!(colors.len(), (picture.width * picture.height) as usize);
        assert!(colors.iter().all(|c| c[3] == 255));
        colors.sort_unstable();
        colors.dedup();
        colors.len()
    }

    #[test]
    fn every_fractal_draws_with_every_parameter_at_its_ends() {
        let go = AtomicBool::new(false);
        for fractal in FRACTALS {
            let defaults = fractal.defaults();
            let picture = fractal.render(&defaults, View::default(), &CANVAS, &go).unwrap();
            assert!(colors(&picture) > 5 && picture.fit > 0., "{}", fractal.id);
            for (i, param) in fractal.params.iter().enumerate() {
                assert!((param.min..=param.max).contains(&param.default) && param.step > 0.);
                for end in [param.min, param.max, f64::NAN, 1e9] {
                    let mut values = defaults.clone();
                    values[i] = end;
                    assert!(fractal.render(&values, View::default(), &CANVAS, &go).is_some(), "{}", fractal.id);
                }
            }
            for preset in fractal.presets {
                assert_eq!(preset.values.len(), fractal.params.len());
                assert!(colors(&fractal.render(preset.values, View::default(), &CANVAS, &go).unwrap()) > 5, "{}", preset.label);
            }
        }
    }

    #[test]
    fn a_cancelled_picture_is_not_finished() {
        let stop = AtomicBool::new(true);
        for fractal in FRACTALS {
            assert!(fractal.render(&fractal.defaults(), View::default(), &CANVAS, &stop).is_none(), "{}", fractal.id);
        }
        stop.store(false, Ordering::Relaxed);
        assert!(FRACTALS[0].render(&[], View::default(), &Canvas { width: 0, ..CANVAS }, &stop).is_none());
    }

    #[test]
    fn pixels_and_world_points_match() {
        let p = Projection::new([-2., -1.], [1., 1.], View { offset: [0.3, -0.2], zoom: 7. }, &CANVAS);
        let back = p.to_pixel(p.to_world([12., 99.]));
        assert!((back[0] - 12.).abs() < 1e-9 && (back[1] - 99.).abs() < 1e-9);
        assert_eq!(p.to_world([80., 60.]), [-0.2, -0.2]);
    }

    #[test]
    fn zooming_moves_away_from_the_whole_picture() {
        let go = AtomicBool::new(false);
        for fractal in FRACTALS {
            let far = View { offset: [1e6, 0.], zoom: 1. };
            let picture = fractal.render(&fractal.defaults(), far, &CANVAS, &go).unwrap();
            assert!(!matches!(fractal.kind, Kind::Geometry(_) | Kind::Cloud(_)) || colors(&picture) == 1, "{}", fractal.id);
            let near = View { offset: [0.; 2], zoom: fractal.max_zoom() };
            assert!(fractal.render(&fractal.defaults(), near, &CANVAS, &go).is_some());
        }
    }
}
