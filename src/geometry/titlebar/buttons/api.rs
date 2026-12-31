// SPDX-License-Identifier: GPL-3.0-or-later

//! Public control-button rectangle queries.

use crate::geometry::Rect;
use crate::skin::ControlsSpec;

use super::button::TitlebarButton;
use super::layout::button_layout;

/// Computes the three titlebar control rectangles.
///
/// The returned array is ordered `[Minimize, Maximize, Close]`, the same
/// left-to-right order used on screen. `window_width` and `bar_height` are
/// physical pixels; `controls.size`, `controls.spacing` and `controls.margin`
/// are logical and scaled by `scale` (invalid scales fall back to `1.0`).
/// Buttons never overflow a tiny window: they shrink spacing first, then their
/// size, and can collapse to zero-width rectangles at the window edge.
#[must_use]
pub fn titlebar_buttons(
    window_width: u32,
    bar_height: u32,
    controls: ControlsSpec,
    scale: f64,
) -> [Rect; 3] {
    button_layout(window_width, bar_height, controls, scale).0
}

/// Computes the titlebar control rectangles paired with their button identity.
///
/// The array is ordered `[Minimize, Maximize, Close]`; see [`titlebar_buttons`]
/// for the geometry rules.
#[must_use]
pub fn button_rects(
    window_width: u32,
    bar_height: u32,
    controls: ControlsSpec,
    scale: f64,
) -> [(TitlebarButton, Rect); 3] {
    let rects = titlebar_buttons(window_width, bar_height, controls, scale);
    [
        (TitlebarButton::Minimize, rects[0]),
        (TitlebarButton::Maximize, rects[1]),
        (TitlebarButton::Close, rects[2]),
    ]
}
