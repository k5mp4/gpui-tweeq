# gpui-tweeq

Unofficial Rust port of interaction logic from [Tweeq](https://github.com/arcatdmz/tweeq) by Baku Hashimoto and Jun Kato. Not affiliated with the original authors.

The parent commit 75542380032f3429b737cea3840d719cdbc5f7f8 contains the original TypeScript project. The Rust tree keeps the upstream MIT LICENSE. Retain it in distributions.

This first version supplies Scrub for relative number drags and dial_degrees for clockwise angle input. The host owns rendering, focus, capture, keyboard state, limits and undo. No standalone widgets yet.

Start a Scrub with the current value on press. Pass successive pointer deltas in logical pixels to drag (GPUI) or update (plain Rust). Alt multiplies speed by 0.1, Shift by 10. Vertical motion adjusts sensitivity. Snap uses ten field steps instead of the upstream default of ten absolute units. The host can wrap angles or clamp numeric values without losing sub-step movement.

Run cargo test --no-default-features for the portable logic. The default feature enables GPUI 0.3.0.
