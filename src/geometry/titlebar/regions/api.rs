// SPDX-License-Identifier: GPL-3.0-or-later

//! Public drag and title region geometry.

use crate::geometry::Rect;
use crate::skin::ControlsSpec;

use super::free::title_regions;

/// Computes the draggable titlebar rectangle.
///
/// `window_width` and `bar_height` are physical pixels; control metrics are
/// scaled by `scale`. The rectangle spans the titlebar height, never overlaps
/// the control buttons or the title rectangle, and may be empty on tiny
/// windows. A host may also treat [`titlebar_title_rect`] as draggable.
#[must_use]
pub fn titlebar_drag_rect(
    window_width: u32,
    bar_height: u32,
    controls: ControlsSpec,
    scale: f64,
) -> Rect {
    title_regions(window_width, bar_height, controls, scale).1
}

/// Computes the title text rectangle.
///
/// `window_width` and `bar_height` are physical pixels; control metrics are
/// scaled by `scale`. The rectangle spans the titlebar height, never overlaps
/// the control buttons or the drag rectangle, and has zero width when
/// `controls.show_title` is false or there is no room left.
#[must_use]
pub fn titlebar_title_rect(
    window_width: u32,
    bar_height: u32,
    controls: ControlsSpec,
    scale: f64,
) -> Rect {
    title_regions(window_width, bar_height, controls, scale).0
}
