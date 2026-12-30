//! InputSize, InputTranslate and InputDrum interaction rules.
use std::time::{Duration, Instant};

/// The initial dimensions stay fixed for the entire gesture.
pub fn size_with_ratio(
    previous: [u32; 2],
    next: [u32; 2],
    initial: [u32; 2],
    locked: bool,
) -> ([u32; 2], bool) {
    if !locked || previous == next {
        return (next, locked);
    }
    if previous[0] != next[0] && previous[1] != next[1] {
        let same = u64::from(previous[0]) * u64::from(next[1])
            == u64::from(previous[1]) * u64::from(next[0]);
        return (next, same);
    }
    let axis = usize::from(previous[0] == next[0]);
    let mut result = next;
    if initial[axis] != 0 {
        result[1 - axis] = (f64::from(initial[1 - axis]) * f64::from(next[axis])
            / f64::from(initial[axis]))
        .round()
        .max(1.) as u32;
    }
    (result, true)
}

pub fn translate(delta: [f64; 2], shift: bool, alt: bool, axis: Option<usize>) -> [f64; 2] {
    let speed = if shift {
        5.
    } else if alt {
        0.1
    } else {
        1.
    };
    std::array::from_fn(|i| {
        if axis == Some(1 - i) {
            0.
        } else {
            delta[i] * speed
        }
    })
}

/// Apply a shared offset, preserving spacing at both edges.
pub fn move_points(
    points: &mut [[f64; 2]],
    selected: &[usize],
    delta: [f64; 2],
    min: f64,
    max: f64,
) {
    let mut by = delta;
    for &i in selected {
        let Some(p) = points.get(i) else { continue };
        for a in 0..2 {
            by[a] = by[a].clamp((min - p[a]).min(0.), (max - p[a]).max(0.));
        }
    }
    for &i in selected {
        if let Some(p) = points.get_mut(i) {
            for a in 0..2 {
                p[a] += by[a];
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrumDrag {
    index: f64,
}
impl DrumDrag {
    pub fn new(index: usize) -> Self {
        Self {
            index: index as f64,
        }
    }
    pub fn advance(&mut self, dx: f64, count: usize) -> usize {
        self.index = (self.index - dx / 40.).clamp(0., count.saturating_sub(1) as f64);
        self.index.round() as usize
    }
}

#[derive(Default)]
pub struct Drum {
    remainder: f64,
    prefix: String,
    typed: Option<Instant>,
}
impl Drum {
    pub fn wheel(&mut self, delta: f64) -> isize {
        self.remainder += delta;
        let n = (self.remainder / 24.).trunc();
        self.remainder -= 24. * n;
        n as isize
    }
    pub fn search(&mut self, key: &str, labels: &[(&str, &str)]) -> Option<usize> {
        let now = Instant::now();
        if self
            .typed
            .is_none_or(|then| now.duration_since(then) > Duration::from_millis(600))
        {
            self.prefix.clear();
        }
        self.typed = Some(now);
        self.prefix.push_str(&key.to_lowercase());
        labels.iter().position(|(value, label)| {
            label.to_lowercase().starts_with(&self.prefix)
                || value.to_lowercase().starts_with(&self.prefix)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ratio() {
        assert_eq!(
            size_with_ratio([100, 50], [200, 50], [100, 50], true),
            ([200, 100], true)
        );
        assert_eq!(
            size_with_ratio([100, 50], [200, 80], [100, 50], true),
            ([200, 80], false)
        );
        assert_eq!(
            size_with_ratio([2, 1], [1920, 1], [1920, 1080], true),
            ([1920, 1080], true)
        );
    }
    #[test]
    fn bounded_selection() {
        let mut p = [[0.1, 0.25], [0.9, 0.5]];
        move_points(&mut p, &[0, 1], [0.5, -0.75], 0., 1.);
        assert_eq!(p[1], [1., 0.25]);
        assert_eq!(p[0][1], 0.);
        assert_eq!(translate([2., 4.], false, true, Some(0)), [0.2, 0.]);
    }
    #[test]
    fn drum() {
        let mut d = Drum::default();
        assert_eq!([d.wheel(12.), d.wheel(18.), d.wheel(-30.)], [0, 1, -1]);
        let mut drag = DrumDrag::new(1);
        assert_eq!(drag.advance(-80., 3), 2);
        assert_eq!(drag.advance(40., 3), 1);
        assert_eq!(
            d.search("W", &[("linear", "直線"), ("wave", "波")]),
            Some(1)
        );
    }
}
