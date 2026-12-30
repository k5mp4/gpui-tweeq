//! Opaque subset of Tweeq core/color.ts. Hue in degrees, S and V in [0,1].
pub type Hsv = [f64; 3];

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Space {
    #[default]
    Rgb,
    Hsv,
}

pub fn rgb([h, s, v]: Hsv) -> [u8; 3] {
    let sector = h.rem_euclid(360.) / 60.;
    let f = sector.fract();
    let (p, q, t) = (v * (1. - s), v * (1. - f * s), v * (1. - (1. - f) * s));
    match sector as u8 {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
    .map(|c| (c * 255.).round() as u8)
}

/// Preserve the last hue on grey and the last saturation on black.
pub fn from_rgb([r, g, b]: [u8; 3], previous: Hsv) -> Hsv {
    let [r, g, b] = [r, g, b].map(f64::from);
    let max = r.max(g).max(b);
    let delta = max - r.min(g).min(b);
    let h = if delta == 0. {
        previous[0]
    } else {
        let sector = if max == r {
            (g - b) / delta
        } else if max == g {
            2. + (b - r) / delta
        } else {
            4. + (r - g) / delta
        };
        (sector * 60.).rem_euclid(360.)
    };
    [
        h,
        if max == 0. { previous[1] } else { delta / max },
        max / 255.,
    ]
}

pub fn rotate(mut hsv: Hsv, degrees: f64) -> Hsv {
    hsv[0] = (hsv[0] + degrees).rem_euclid(360.);
    hsv
}

impl Space {
    pub fn values(self, hsv: Hsv) -> [f64; 3] {
        match self {
            Self::Rgb => rgb(hsv).map(f64::from),
            Self::Hsv => [hsv[0], hsv[1] * 100., hsv[2] * 100.],
        }
    }
    pub fn adjust(self, mut hsv: Hsv, index: usize, delta: f64) -> Hsv {
        if index >= 3 || !delta.is_finite() || delta == 0. {
            return hsv;
        }
        match self {
            Self::Rgb => {
                let mut channels = rgb(hsv);
                channels[index] = (f64::from(channels[index]) + delta).round() as u8;
                from_rgb(channels, hsv)
            }
            Self::Hsv if index == 0 => rotate(hsv, delta),
            Self::Hsv => {
                hsv[index] = (hsv[index] + delta / 100.).clamp(0., 1.);
                hsv
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        for r in (0..=255).step_by(17) {
            for g in (0..=255).step_by(17) {
                for b in (0..=255).step_by(17) {
                    assert_eq!(rgb(from_rgb([r, g, b], [0.; 3])), [r, g, b]);
                }
            }
        }
    }
    #[test]
    fn grey_black() {
        let old = [225., 0.8, 0.4];
        assert_eq!(from_rgb([0; 3], old), [225., 0.8, 0.]);
        assert_eq!(from_rgb([255; 3], old), [225., 0., 1.]);
    }
    #[test]
    fn channels() {
        let red = [0., 1., 1.];
        assert_eq!(rgb(Space::Rgb.adjust(red, 1, 300.)), [255, 255, 0]);
        assert_eq!(Space::Hsv.adjust(red, 0, -60.), [300., 1., 1.]);
        assert_eq!(Space::Hsv.adjust(red, 2, -150.), [0., 1., 0.]);
        assert_eq!(rgb([360., 1., 1.]), [255, 0, 0]);
    }
}

/// Relative color swatch drag. Pointer Y grows downwards.
pub fn tweak_pad([h, s, v]: Hsv, dx: f64, dy: f64, width: f64) -> Hsv {
    let width = width.max(1.);
    [
        h,
        (s + dx / width).clamp(0., 1.),
        (v - dy / width).clamp(0., 1.),
    ]
}
#[test]
fn swatch_drag() {
    assert_eq!(
        tweak_pad([45., 0.5, 0.5], 50., -200., 200.),
        [45., 0.75, 1.]
    );
}

/// Channel overrides while dragging a color swatch.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tweak {
    Pad,
    Hue,
    Saturation,
    Value,
    Red,
    Green,
    Blue,
}
impl Tweak {
    pub fn key(key: &str) -> Option<Self> {
        match key {
            "h" | "f" => Some(Self::Hue),
            "s" => Some(Self::Saturation),
            "v" => Some(Self::Value),
            "r" => Some(Self::Red),
            "g" => Some(Self::Green),
            "b" => Some(Self::Blue),
            _ => None,
        }
    }
    pub fn drag(self, hsv: Hsv, dx: f64, dy: f64, width: f64) -> Hsv {
        let w = width.max(1.);
        match self {
            Self::Pad => tweak_pad(hsv, dx, dy, w),
            Self::Hue => rotate(hsv, 360. * dx / w),
            Self::Saturation => tweak_pad(hsv, dx, 0., w),
            Self::Value => tweak_pad(hsv, 0., dy, w),
            _ => Space::Rgb.adjust(
                hsv,
                match self {
                    Self::Red => 0,
                    Self::Green => 1,
                    _ => 2,
                },
                255. * dx / w,
            ),
        }
    }
}
#[test]
fn single_channel_drag() {
    let red = [0., 1., 1.];
    assert_eq!(Tweak::Hue.drag(red, 10., 0., 30.), [120., 1., 1.]);
    assert_eq!(rgb(Tweak::Blue.drag(red, 30., 10., 30.)), [255, 0, 255]);
}
