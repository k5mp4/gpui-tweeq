//! Overlay shown while a color swatch is held (InputColorPad's tweak overlay).
//!
//! Returned shapes carry plain coordinates, so a host with several drawing surfaces
//! can paint the same overlay on each of them.
use crate::color::{Hsv, Space, Tweak, rgb};

/// Hold time after which a press counts as a drag even without movement.
pub const HOLD: std::time::Duration = std::time::Duration::from_millis(500);
/// Time for the overlay to appear and leave.
pub const FADE_MS: u64 = 200;

const EDGE: f32 = 4.;
const SLIDER: f32 = 12.;
const PREVIEW: f32 = 22.;
const FAINT: f32 = 0.1;

/// Straight alpha, components in 0..1.
pub type Color = [f32; 4];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Fill {
        from: [f32; 2],
        to: [f32; 2],
        color: Color,
    },
    Disc {
        center: [f32; 2],
        radius: f32,
        color: Color,
    },
    /// Radians, clockwise on screen, zero pointing right.
    Arc {
        center: [f32; 2],
        radius: f32,
        width: f32,
        start: f32,
        sweep: f32,
        color: Color,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hud {
    /// Center of the pressed swatch, in device pixels.
    pub origin: [f32; 2],
    pub hsv: Hsv,
    pub tweak: Tweak,
    /// The hue is being turned with the mouse wheel.
    pub wheel: bool,
}

impl Hud {
    /// `width` is the full range in logical pixels and must equal the drag width.
    /// `scale` converts logical to device pixels. `shown` runs from 0 (hidden) to 1.
    pub fn shapes(&self, width: f32, scale: f32, shown: f32) -> Vec<Shape> {
        let mut out = Vec::new();
        let shown = shown.clamp(0., 1.);
        if shown == 0. {
            return out;
        }
        let unit = scale * (0.5 + 0.5 * shown);
        let span = width * unit;
        let [x, y] = self.origin;
        let [h, s, v] = self.hsv;
        let tint = |hsv: Hsv, alpha: f32| {
            let [r, g, b] = rgb(hsv).map(|c| f32::from(c) / 255.);
            [r, g, b, alpha * shown]
        };
        let steps = (width / 2.).ceil().max(1.) as usize;
        // Whole device pixels keep neighbouring cells free of seams and overlaps.
        let cell = |start: f32, i: usize| (start + span * i as f32 / steps as f32).round();
        let middle = |i: usize| (i as f64 + 0.5) / steps as f64;

        if matches!(
            self.tweak,
            Tweak::Pad | Tweak::Hue | Tweak::Saturation | Tweak::Value
        ) {
            let alpha = if self.tweak == Tweak::Pad { 1. } else { FAINT };
            // The frame moves under the swatch: the current S and V stay at the origin.
            let (left, top) = (x - s as f32 * span, y - (1. - v as f32) * span);
            let edge = (EDGE * unit).round().max(1.);
            let (l, r) = (left.round(), (left + span).round());
            let (t, b) = (top.round(), (top + span).round());
            for i in 0..steps {
                let p = middle(i);
                let (x0, x1) = (cell(left, i), cell(left, i + 1));
                let (y0, y1) = (cell(top, i).max(t + edge), cell(top, i + 1).min(b - edge));
                for (from, to, hsv) in [
                    ([x0, t], [x1, t + edge], [h, p, 1.]),
                    ([x0, b - edge], [x1, b], [h, p, 0.]),
                    ([l, y0], [l + edge, y1], [h, 0., 1. - p]),
                    ([r - edge, y0], [r, y1], [h, 1., 1. - p]),
                ] {
                    if to[0] > from[0] && to[1] > from[1] {
                        out.push(Shape::Fill {
                            from,
                            to,
                            color: tint(hsv, alpha),
                        });
                    }
                }
            }

            let alpha = if self.tweak == Tweak::Hue || self.wheel {
                1.
            } else {
                FAINT
            };
            // The current hue stays at the top of the ring, over the swatch.
            let radius = span / 2.;
            let center = [x, y + radius - EDGE * unit];
            let angle = |hue: f64| ((hue - h) as f32 - 90.).to_radians();
            for i in 0..180 {
                let hue = f64::from(i) * 2.;
                out.push(Shape::Arc {
                    center,
                    radius: radius - EDGE / 2. * unit,
                    width: EDGE * unit,
                    start: angle(hue),
                    sweep: 2_f32.to_radians(),
                    color: tint([hue + 1., 1., 1.], alpha),
                });
            }
            for i in 0..6 {
                let hue = f64::from(i) * 60.;
                let (sin, cos) = angle(hue).sin_cos();
                let reach = radius - 8. * unit;
                out.push(Shape::Disc {
                    center: [center[0] + cos * reach, center[1] + sin * reach],
                    radius: 2. * unit,
                    color: tint([hue, 1., 1.], alpha),
                });
            }
        }

        if !matches!(self.tweak, Tweak::Pad | Tweak::Hue) {
            let value = self.value() as f32;
            let half = (SLIDER / 2. * unit).round();
            for i in 0..steps {
                let p = middle(i);
                let color = tint(self.with(p), 1.);
                let (from, to) = if self.tweak == Tweak::Value {
                    let bottom = y + value * span;
                    let at = |i: usize| (bottom - span * i as f32 / steps as f32).round();
                    ([x - half, at(i + 1)], [x + half, at(i)])
                } else {
                    let left = x - value * span;
                    ([cell(left, i), y - half], [cell(left, i + 1), y + half])
                };
                if to[0] > from[0] && to[1] > from[1] {
                    out.push(Shape::Fill { from, to, color });
                }
            }
        }

        for (radius, color) in [
            (PREVIEW + 1., [0., 0., 0., 0.4 * shown]),
            (PREVIEW, tint(self.hsv, 1.)),
        ] {
            out.push(Shape::Disc {
                center: self.origin,
                radius: radius * unit,
                color,
            });
        }
        out
    }

    /// The tweaked channel in 0..1.
    fn value(&self) -> f64 {
        let [r, g, b] = rgb(self.hsv).map(|c| f64::from(c) / 255.);
        match self.tweak {
            Tweak::Red => r,
            Tweak::Green => g,
            Tweak::Blue => b,
            Tweak::Value => self.hsv[2],
            Tweak::Hue => self.hsv[0] / 360.,
            Tweak::Pad | Tweak::Saturation => self.hsv[1],
        }
    }

    /// The current color with the tweaked channel replaced.
    fn with(&self, value: f64) -> Hsv {
        let [h, s, v] = self.hsv;
        let channel = |index: usize| {
            let now = Space::Rgb.values(self.hsv)[index];
            Space::Rgb.adjust(self.hsv, index, value * 255. - now)
        };
        match self.tweak {
            Tweak::Red => channel(0),
            Tweak::Green => channel(1),
            Tweak::Blue => channel(2),
            Tweak::Value => [h, s, value],
            Tweak::Hue => [value * 360., 1., 1.],
            Tweak::Pad | Tweak::Saturation => [h, value, v],
        }
    }

    /// Channel names and formatted values for the label above the swatch.
    pub fn labels(&self) -> Vec<(&'static str, String)> {
        let [h, s, v] = self.hsv;
        let percent = |name, x: f64| (name, format!("{:.1}%", x * 100.));
        let byte = |name| (name, format!("{:.0}", self.value() * 255.));
        match self.tweak {
            Tweak::Pad => vec![percent("Sat", s), percent("Val", v)],
            Tweak::Hue => vec![("Hue", format!("{h:.1}°"))],
            Tweak::Saturation => vec![percent("Sat", s)],
            Tweak::Value => vec![percent("Val", v)],
            Tweak::Red => vec![byte("R")],
            Tweak::Green => vec![byte("G")],
            Tweak::Blue => vec![byte("B")],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hud(tweak: Tweak) -> Hud {
        Hud {
            origin: [300., 400.],
            hsv: [120., 0.25, 0.75],
            tweak,
            wheel: false,
        }
    }
    /// Bounds of the opaque cells.
    fn extent(shapes: &[Shape]) -> [f32; 4] {
        shapes
            .iter()
            .fold([f32::MAX, f32::MAX, 0., 0.], |e, s| match *s {
                Shape::Fill { from, to, color } if color[3] == 1. => [
                    e[0].min(from[0]),
                    e[1].min(from[1]),
                    e[2].max(to[0]),
                    e[3].max(to[1]),
                ],
                _ => e,
            })
    }

    #[test]
    fn current_value_stays_under_the_swatch() {
        let of = |tweak| extent(&hud(tweak).shapes(200., 1., 1.));
        assert_eq!(of(Tweak::Pad), [250., 350., 450., 550.]);
        assert_eq!(of(Tweak::Saturation), [250., 394., 450., 406.]);
        assert_eq!(of(Tweak::Value), [294., 350., 306., 550.]);
        assert!(hud(Tweak::Pad).shapes(200., 1., 0.).is_empty());
    }

    #[test]
    fn hue_ring_starts_at_the_current_hue() {
        let shapes = hud(Tweak::Hue).shapes(200., 1., 1.);
        let top = shapes.iter().find_map(|s| match *s {
            Shape::Arc { start, color, .. }
                if (start + std::f32::consts::FRAC_PI_2).abs() < 1e-3 =>
            {
                Some(color)
            }
            _ => None,
        });
        let [r, g, b, a] = top.unwrap();
        assert!(g == 1. && r < 0.05 && b < 0.05 && a == 1.);
    }

    #[test]
    fn labels_follow_the_channel() {
        assert_eq!(
            hud(Tweak::Pad).labels(),
            [("Sat", "25.0%".to_owned()), ("Val", "75.0%".to_owned())]
        );
        assert_eq!(hud(Tweak::Hue).labels(), [("Hue", "120.0°".to_owned())]);
        assert_eq!(hud(Tweak::Green).labels(), [("G", "191".to_owned())]);
    }
}
