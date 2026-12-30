//! Controlled GPUI elements. Host forwards pointer movement until release.
use crate::color::{self, Hsv, Space};
use gpui::{prelude::*, *};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Pad,
    Hue,
    Channel(Space, usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorDrag {
    part: Part,
    bounds: Bounds<Pixels>,
    start: Point<Pixels>,
    initial: Hsv,
}
impl ColorDrag {
    pub fn at(self, position: Point<Pixels>, current: Hsv) -> Hsv {
        let b = self.bounds;
        let fraction = |d: Pixels, size: Pixels| f64::from(d / size.max(px(1.))).clamp(0., 1.);
        let x = fraction(position.x - b.left(), b.size.width);
        match self.part {
            Part::Hue => [x * 360., current[1], current[2]],
            Part::Pad => [
                current[0],
                x,
                1. - fraction(position.y - b.top(), b.size.height),
            ],
            Part::Channel(space, index) => {
                space.adjust(self.initial, index, f64::from(position.x - self.start.x))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum PickerEvent {
    Start(ColorDrag, Point<Pixels>),
    Rotate(f64),
    Toggle,
}
type Handler = Rc<dyn Fn(&PickerEvent, &mut Window, &mut App)>;

fn target(element: Div, part: Part, initial: Hsv, send: &Handler) -> Div {
    let area = Rc::new(Cell::new(Bounds::default()));
    let measure = area.clone();
    let send = send.clone();
    element
        .relative()
        .child(
            canvas(move |b, _, _| measure.set(b), |_, _, _, _| {})
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
        )
        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
            let drag = ColorDrag {
                part,
                initial,
                start: e.position,
                bounds: area.get(),
            };
            send(&PickerEvent::Start(drag, e.position), w, cx);
            cx.stop_propagation();
        })
}

fn pure(h: f64) -> Hsla {
    let [r, g, b] = color::rgb([h, 1., 1.]);
    rgb(u32::from_be_bytes([0, r, g, b])).into()
}
fn gradient(angle: f32, a: Hsla, b: Hsla) -> Background {
    linear_gradient(angle, linear_color_stop(a, 0.), linear_color_stop(b, 1.)).into()
}

/// SV pad, hue spectrum and three relative channel controls. The host provides HEX entry.
pub fn color_picker(
    hsv: Hsv,
    space: Space,
    send: impl Fn(&PickerEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let send: Handler = Rc::new(send);
    let [h, s, v] = hsv;
    let ring = div()
        .absolute()
        .left(relative(s as f32))
        .top(relative((1. - v) as f32))
        .ml(px(-6.))
        .mt(px(-6.))
        .size(px(12.))
        .rounded_full()
        .border_1()
        .border_color(black())
        .child(
            div()
                .size_full()
                .rounded_full()
                .border_2()
                .border_color(white()),
        );
    let pad = div()
        .w_full()
        .h(px(160.))
        .flex_none()
        .cursor(CursorStyle::Crosshair)
        .bg(gradient(90., white(), pure(h)))
        .child(
            div()
                .absolute()
                .size_full()
                .bg(gradient(180., black().opacity(0.), black())),
        )
        .child(ring);
    let hue = div()
        .flex()
        .w_full()
        .h(px(16.))
        .flex_none()
        .cursor_pointer()
        .children((0..6).map(|k| {
            let start = f64::from(k) * 60.;
            div()
                .flex_1()
                .h_full()
                .bg(gradient(90., pure(start), pure(start + 60.)))
        }))
        .child(
            div()
                .absolute()
                .left(relative((h / 360.) as f32))
                .ml(px(-3.))
                .w(px(6.))
                .h_full()
                .rounded(px(2.))
                .border_1()
                .border_color(black())
                .bg(white()),
        );
    let toggle = send.clone();
    let (label, axes) = match space {
        Space::Rgb => ("RGB", ["R", "G", "B"]),
        Space::Hsv => ("HSV", ["H", "S", "V"]),
    };
    let row = div()
        .flex()
        .gap(px(4.))
        .w_full()
        .h(px(24.))
        .flex_none()
        .text_size(px(11.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(40.))
                .rounded(px(4.))
                .cursor_pointer()
                .bg(white().opacity(0.12))
                .child(label)
                .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                    toggle(&PickerEvent::Toggle, w, cx);
                    cx.stop_propagation();
                }),
        )
        .children(space.values(hsv).into_iter().enumerate().map(|(i, value)| {
            let cell = div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(4.))
                .rounded(px(4.))
                .bg(white().opacity(0.08))
                .cursor(CursorStyle::ResizeLeftRight)
                .child(div().opacity(0.65).child(axes[i]))
                .child(format!("{value:.0}"));
            target(cell, Part::Channel(space, i), hsv, &send)
        }));
    let wheel = send.clone();
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(12.))
        .flex_none()
        .child(
            target(pad, Part::Pad, hsv, &send).on_scroll(move |e, w, cx| {
                let dy = f64::from(e.delta.pixel_delta(px(100. / 3.)).y);
                if dy != 0. {
                    wheel(&PickerEvent::Rotate(-dy * 0.25), w, cx);
                    cx.stop_propagation();
                }
            }),
        )
        .child(target(hue, Part::Hue, hsv, &send))
        .child(row)
}

/// Curve and tangent lines for a unit-square cubic Bezier editor.
pub fn bezier_plot([x1, y1, x2, y2]: [f64; 4], ink: Rgba, guide: Rgba) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let map = |x: f64, y: f64| {
                point(
                    b.left() + b.size.width * x as f32,
                    b.bottom() - b.size.height * y as f32,
                )
            };
            let (a, b, c, d) = (map(0., 0.), map(x1, y1), map(x2, y2), map(1., 1.));
            let mut lines = PathBuilder::stroke(px(1.));
            lines.move_to(a);
            lines.line_to(b);
            lines.move_to(d);
            lines.line_to(c);
            let mut curve = PathBuilder::stroke(px(2.));
            curve.move_to(a);
            curve.cubic_bezier_to(d, b, c);
            for (builder, color) in [(lines, guide), (curve, ink)] {
                if let Ok(path) = builder.build() {
                    window.paint_path(path, color);
                }
            }
        },
    )
    .absolute()
    .size_full()
}
