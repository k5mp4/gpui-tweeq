# gpui-tweeq

Unofficial Rust / GPUI port of interaction logic inspired by [Tweeq](https://github.com/baku89/tweeq) by Baku Hashimoto (and [arcatdmz/tweeq](https://github.com/arcatdmz/tweeq) by Jun Kato). Not affiliated with the original authors.

Initially ported from `arcatdmz/tweeq` commit `75542380032f3429b737cea3840d719cdbc5f7f8`, with ongoing reference to the upstream [baku89/tweeq](https://github.com/baku89/tweeq). The Rust tree keeps the upstream MIT LICENSE. Retain it in distributions.

The host owns focus, capture, keyboard state, limits and undo. Use dial_degrees for clockwise angle input.

## GPUI controls

- widgets::color_picker renders an opaque HSV pad, hue strip and RGB/HSV channel controls. Handle PickerEvent::Start by retaining the ColorDrag and calling its at method on press and every pointer move until release. Toggle switches Space. Rotate supplies hue degrees for color::rotate. The host supplies HEX entry. Add widgets::alpha_slider for an optional opacity channel.
- Hue uses degrees. Saturation and value use 0–1 internally and percentages in the UI. Drag channel labels horizontally. One logical pixel corresponds to one channel unit. The pad accepts wheel input at 0.25 degrees per normalized pixel.
- widgets::preset_strip emits Apply, Store and Clear actions for an array of optional RGB slots. The host owns storage.
- Start widgets::Eyedropper on pointer down. On release, keep it armed if release returns None, otherwise sample the returned physical client coordinates with the host platform API. Cancel on Escape, right click or deactivation.
- widgets::bezier_plot renders the cubic and tangents. The host places the handles and passes normalized coordinates to bezier_point, with the origin at bottom left.

## Input controls

- widgets::editable_color_picker accepts an optional inline editor. Use ColorDrag::channel and moved to distinguish a click from a drag. color::Tweak supports SV dragging and single-channel adjustment.
- widgets::drum renders the active option and its neighbours. Keep input::Drum per control for wheel accumulation and prefix search, and input::DrumDrag per press for horizontal dragging. Forward keyboard events and manage focus in the host.
- widgets::position_row composes a two-axis handle with host numeric fields. input::translate applies speed and axis constraints. input::move_points bounds a group translation without changing point spacing.
- input::size_with_ratio accepts dimensions from the start of the edit to avoid accumulated rounding errors. Canvas validation and the ratio lock button belong to the host.

## Swatch overlay

hud::Hud reproduces the overlay Tweeq shows while a color swatch is held: the SV frame, the hue ring, a slider for single channels, the enlarged color and the value labels. Show it once the pointer has moved 3 px or after hud::HOLD without movement, and treat both as a drag instead of a click. shapes returns plain fills, discs and arcs in device pixels, so the host can draw them on any surface. Pass the same width to shapes and Tweak::drag. The pointer is not locked during the drag.

## Numbers

Start a Scrub with the current value on press. Pass successive pointer deltas in logical pixels to drag (GPUI) or update (plain Rust). Alt multiplies speed by 0.1, Shift by 10. Vertical motion adjusts sensitivity. Snap uses ten field steps instead of the upstream default of ten absolute units. The host can wrap angles or clamp numeric values without losing sub-step movement.

Run cargo test --no-default-features for the portable logic. The default feature enables GPUI 0.3.0.
