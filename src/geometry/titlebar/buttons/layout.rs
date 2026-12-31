// SPDX-License-Identifier: GPL-3.0-or-later

//! Clamped and scaled control-button layout computation.

use crate::geometry::Rect;
use crate::scale::{normalize_scale, scaled_px};
use crate::skin::ControlsSpec;
use crate::style::ControlSide;

/// Computes the control button rectangles and the effective inter-button gap.
///
/// `window_width` and `bar_height` are physical pixels. `controls.size`,
/// `controls.spacing` and `controls.margin` are logical and scaled by `scale`.
/// Buttons are square, clamped to the bar height, vertically centred, and
/// clamped horizontally so three buttons plus their margins never exceed the
/// window width.
pub(in crate::geometry::titlebar) fn button_layout(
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
