/// Colors that are passed through one after another.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub label: &'static str,
    pub stops: &'static [[u8; 3]],
}

/// For lines and shapes: of medium brightness, so that they stand out from light and dark backgrounds.
pub const DRAWN: &[Palette] = &[
    Palette { label: "极光", stops: &[[37, 99, 235], [8, 145, 178], [13, 148, 104], [124, 92, 224], [192, 72, 153]] },
    Palette { label: "森林", stops: &[[133, 92, 48], [101, 121, 40], [34, 139, 74], [22, 143, 120]] },
    Palette { label: "晚霞", stops: &[[124, 58, 200], [199, 62, 140], [214, 77, 66], [190, 110, 20]] },
    Palette { label: "石墨", stops: &[[118, 120, 128], [118, 120, 128]] },
];

/// For pictures that fill the plane: from dark to bright and back.
pub const DEEP: &[Palette] = &[
    Palette { label: "经典", stops: &[[0, 7, 100], [32, 107, 203], [237, 255, 255], [255, 170, 0], [90, 30, 0]] },
    Palette { label: "火焰", stops: &[[20, 4, 10], [150, 20, 20], [240, 120, 20], [255, 240, 150], [120, 40, 60]] },
    Palette { label: "冰川", stops: &[[4, 16, 36], [16, 90, 130], [120, 210, 220], [245, 252, 255], [40, 60, 130]] },
    Palette { label: "灰度", stops: &[[12, 12, 14], [240, 240, 244]] },
];

impl Palette {
    fn between(&self, from: usize, to: usize, share: f64) -> [u8; 3] {
        let (a, b) = (self.stops[from], self.stops[to]);
        [0, 1, 2].map(|i| (a[i] as f64 + (b[i] as f64 - a[i] as f64) * share).round() as u8)
    }

    /// From the first to the last color for 0 to 1.
    pub fn at(&self, t: f64) -> [u8; 3] {
        let place = t.clamp(0., 1.) * (self.stops.len() - 1) as f64;
        let i = (place as usize).min(self.stops.len() - 2);
        self.between(i, i + 1, place - i as f64)
    }

    /// Goes around without an end.
    pub fn around(&self, t: f64) -> [u8; 3] {
        let place = t.rem_euclid(1.) * self.stops.len() as f64;
        let i = (place as usize).min(self.stops.len() - 1);
        self.between(i, (i + 1) % self.stops.len(), place - i as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ends_are_the_first_and_last_color_and_a_round_has_no_jump() {
        for palette in DRAWN.iter().chain(DEEP) {
            assert_eq!((palette.at(-1.), palette.at(2.)), (palette.stops[0], palette.stops[palette.stops.len() - 1]));
            let (a, b) = (palette.around(0.9999), palette.around(1.0001));
            assert!((0..3).all(|i| a[i].abs_diff(b[i]) <= 1));
        }
    }
}
