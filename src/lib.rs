//! Native interaction primitives adapted from Tweeq (MIT, see LICENSE).
//! Keep one Scrub per pointer gesture. Round only the returned value.
#[derive(Clone, Copy, Debug)]
pub struct Scrub {
    value: f64,
    direction: [f64; 2],
    speed: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Scale {
    pub min: f64,
    pub max: f64,
    pub step: f64,
    /// Logical width in pixels, or None for a field without a bar.
    pub width: Option<f64>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Keys {
    pub alt: bool,
    pub shift: bool,
    pub snap: bool,
}

impl Scrub {
    pub fn new(value: f64) -> Self {
        Self {
            value,
            direction: [1., 0.],
            speed: 1.,
        }
    }

    /// Port of packages/core/src/inputNumber.ts updateNumberScrub.
    /// Returns the unrounded value. The caller handles wrapping or clamping bars.
    pub fn update(&mut self, [dx, dy]: [f64; 2], scale: Scale, keys: Keys) -> f64 {
        let Scale {
            min,
            max,
            step,
            width,
        } = scale;
        let span = max - min;
        if ![dx, dy, min, max, span, step].iter().all(|x| x.is_finite())
            || span <= 0.
            || step <= 0.
            || width.is_some_and(|w| !w.is_finite() || w <= 0.)
        {
            return self.value;
        }
        let x = self.direction[0] * 0.9 + dx.abs() * 0.1;
        let y = self.direction[1] * 0.9 + dy.abs() * 0.1;
        let len = x.hypot(y);
        self.direction = if len == 0. {
            [1., 0.]
        } else {
            [x / len, y / len]
        };
        let t = ((self.direction[0] - 0.4) / 0.2).clamp(0., 1.);
        let weight = t * t * (3. - 2. * t);
        let (base, floor, ceiling) = match width {
            Some(w) => (
                span / w,
                10_f64.powf((w * step / span).log10().floor().min(0.)),
                1.,
            ),
            None => (step / 20., 0.0001, 1000.),
        };
        let rate = match (keys.alt, keys.shift) {
            (true, false) => 0.1,
            (false, true) => 10.,
            _ => 1.,
        };
        self.value += dx * base * rate * self.speed * weight;
        if width.is_none() {
            self.value = self.value.clamp(min, max);
        }
        self.speed = (self.speed
            * (0.98_f64.powf(dy.clamp(-1000., 1000.)) * (1. - weight) + weight))
            .clamp(floor, ceiling);
        // Use ten steps for small ranges so snapping also works on normalized values.
        if keys.snap {
            let interval = 10. * step;
            (self.value / interval).round() * interval
        } else {
            self.value
        }
    }

    #[cfg(feature = "gpui")]
    pub fn drag(&mut self, delta: gpui::Point<gpui::Pixels>, scale: Scale, keys: Keys) -> f64 {
        self.update([delta.x.into(), delta.y.into()], scale, keys)
    }
}

/// Clockwise degrees from twelve o'clock. Shift snaps to 15 degrees.
pub fn dial_degrees(dx: f64, dy: f64, shift: bool) -> f64 {
    let angle = dx.atan2(-dy).to_degrees().rem_euclid(360.);
    if shift {
        ((angle / 15.).round() * 15.).rem_euclid(360.)
    } else {
        angle
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const BAR: Scale = Scale {
        min: -100.,
        max: 100.,
        step: 0.1,
        width: Some(200.),
    };
    const NORMAL: Keys = Keys {
        alt: false,
        shift: false,
        snap: false,
    };
    #[test]
    fn step_and_clamp() {
        let mut s = Scrub::new(1.);
        let field = Scale { width: None, ..BAR };
        assert_eq!(s.update([20., 0.], field, NORMAL), 1.1);
        assert_eq!(s.update([30000., 0.], field, NORMAL), 100.);
    }
    #[test]
    fn stationary() {
        let mut s = Scrub::new(1.);
        s.direction = [0.; 2];
        assert_eq!(s.update([0.; 2], BAR, NORMAL), 1.);
        assert_eq!(s.direction, [1., 0.]);
    }
    #[test]
    fn change_speed_mid_drag() {
        let mut s = Scrub::new(1.);
        s.update([2., 0.], BAR, NORMAL);
        s.update(
            [2., 0.],
            BAR,
            Keys {
                alt: true,
                ..NORMAL
            },
        );
        assert_eq!(
            s.update(
                [2., 0.],
                BAR,
                Keys {
                    shift: true,
                    ..NORMAL
                }
            ),
            23.2
        );
    }
    #[test]
    fn vertical() {
        let mut s = Scrub::new(1.);
        assert_eq!(s.update([0., 50.], BAR, NORMAL), 1.);
        assert!((s.update([20., 0.], BAR, NORMAL) - (1. + 20. * 0.98_f64.powi(50))).abs() < 1e-10);
    }
    #[test]
    fn snap_preserves_fraction() {
        let mut s = Scrub::new(0.);
        assert_eq!(
            s.update(
                [0.6, 0.],
                BAR,
                Keys {
                    snap: true,
                    ..NORMAL
                }
            ),
            1.
        );
        assert_eq!(s.update([0., 0.], BAR, NORMAL), 0.6);
    }
    #[test]
    fn invalid_width() {
        assert_eq!(
            Scrub::new(3.).update(
                [1., 0.],
                Scale {
                    width: Some(0.),
                    ..BAR
                },
                NORMAL
            ),
            3.
        );
    }
    #[test]
    fn dial() {
        assert_eq!(dial_degrees(1., 0., false), 90.);
        assert_eq!(dial_degrees(-0.01, -1., true), 0.);
        assert_eq!(dial_degrees(-1., 0., true), 270.);
    }
}

pub mod color;
pub mod hud;
#[cfg(feature = "gpui")]
pub mod widgets;

/// Update a control point in the unit square (Tweeq core/cubicBezier.ts).
pub fn bezier_point(mut curve: [f64; 4], end: usize, x: f64, y: f64) -> [f64; 4] {
    if end < 2 && x.is_finite() && y.is_finite() {
        curve[2 * end] = x.clamp(0., 1.);
        curve[2 * end + 1] = y.clamp(0., 1.);
    }
    curve
}
#[test]
fn bezier_bounds() {
    assert_eq!(
        bezier_point([0.2, 0.4, 0.6, 0.8], 1, -1., 2.),
        [0.2, 0.4, 0., 1.]
    );
}
pub mod input;
