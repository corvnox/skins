// SPDX-License-Identifier: GPL-3.0-or-later

//! Titlebar window-control buttons and their clamped layout.

use crate::geometry::Rect;
use crate::scale::{normalize_scale, scaled_px};
use crate::skin::ControlsSpec;
use crate::style::ControlSide;

/// Interactive window control drawn on the custom titlebar.
///
/// Logical order, also used by [`titlebar_buttons`] and [`button_rects`], is
/// `[Minimize, Maximize, Close]`. It is the left-to-right visual order on both
/// sides of the titlebar; right-side controls are anchored to the right edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TitlebarButton {
    /// Minimize the window.
    Minimize,
    /// Toggle maximize/restore.
    Maximize,
    /// Close the window.
    Close,
}

impl TitlebarButton {
    /// Buttons in logical and left-to-right visual order.
    pub const ALL: [TitlebarButton; 3] = [
        TitlebarButton::Minimize,
        TitlebarButton::Maximize,
        TitlebarButton::Close,
    ];

    /// Accessible name for the button.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            TitlebarButton::Minimize => "Minimize",
            TitlebarButton::Maximize => "Maximize",
            TitlebarButton::Close => "Close",
        }
    }

    /// ASCII icon used by the built-in bitmap UI font.
    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            TitlebarButton::Minimize => "_",
            TitlebarButton::Maximize => "[]",
            TitlebarButton::Close => "X",
        }
    }
}

/// Computes the control button rectangles and the effective inter-button gap.
///
/// `window_width` and `bar_height` are physical pixels. `controls.size`,
/// `controls.spacing` and `controls.margin` are logical and scaled by `scale`.
/// Buttons are square, clamped to the bar height, vertically centred, and
/// clamped horizontally so three buttons plus their margins never exceed the
/// window width.
pub(super) fn button_layout(
    window_width: u32,
    bar_height: u32,
    controls: ControlsSpec,
    scale: f64,
) -> ([Rect; 3], u32) {
    let factor = normalize_scale(scale);
    let margin = scaled_px(controls.margin, factor);
    let requested_gap = scaled_px(controls.spacing, factor);
    let requested_side = scaled_px(controls.size, factor);

    let mut side = requested_side.min(bar_height);
    let mut gap = requested_gap;
    let available = u64::from(window_width.saturating_sub(margin));
    let mut needed = 3 * u64::from(side) + 2 * u64::from(gap);
    if needed > available {
        let buttons_only = 3 * u64::from(side);
        if buttons_only <= available {
            gap = ((available - buttons_only) / 2) as u32;
        } else {
            gap = 0;
            side = (available / 3) as u32;
        }
        needed = 3 * u64::from(side) + 2 * u64::from(gap);
    }
    let total = needed as u32;
    let start = match controls.side {
        ControlSide::Left => margin.min(window_width),
        ControlSide::Right => window_width.saturating_sub(margin).saturating_sub(total),
    };
    let y = bar_height.saturating_sub(side) / 2;
    let stride = side.saturating_add(gap);
    let mut rects = [Rect::new(start, y, side, side); 3];
    for (index, rect) in rects.iter_mut().enumerate() {
        let offset = (index as u32).saturating_mul(stride);
        let x = start.saturating_add(offset);
        *rect = Rect::new(x, y, side, side);
    }
    (rects, gap)
}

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
