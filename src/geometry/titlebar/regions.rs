// SPDX-License-Identifier: GPL-3.0-or-later

//! Draggable titlebar and title text regions around the window controls.

use super::buttons::button_layout;
use crate::geometry::Rect;
use crate::skin::ControlsSpec;
use crate::style::ControlSide;

/// Computes the draggable titlebar area and the title text area.
///
/// Both rectangles span the full titlebar height, lie outside the window
/// control buttons, and are disjoint from each other. `window_width` and
/// `bar_height` are physical pixels; control metrics are scaled by `scale`.
///
/// When `controls.show_title` is false the title rectangle has zero width and
/// the whole free area is returned as the drag rectangle. When
/// `controls.title_centered` is true the title is centred on the window when
/// there is room and clamped into the space beside the controls; the drag
/// rectangle is the larger remaining side. Otherwise the title starts at the
/// free edge beside the controls and the drag rectangle fills the rest.
fn title_regions(
    window_width: u32,
    bar_height: u32,
    controls: ControlsSpec,
    scale: f64,
) -> (Rect, Rect) {
    let (rects, gap) = button_layout(window_width, bar_height, controls, scale);
    let (free_start, free_end) = match controls.side {
        ControlSide::Left => {
            let start = rects[2].right().saturating_add(gap).min(window_width);
            (start, window_width)
        }
        ControlSide::Right => {
            let end = rects[0].x.saturating_sub(gap).min(window_width);
            (0, end)
        }
    };
    let free_width = free_end.saturating_sub(free_start);
    if !controls.show_title {
        return (
            Rect::new(free_start, 0, 0, bar_height),
            Rect::new(free_start, 0, free_width, bar_height),
        );
    }

    let title_width = free_width.min(window_width / 2);
    let title_x = if controls.title_centered {
        let desired = (window_width - title_width) / 2;
        desired.clamp(free_start, free_end.saturating_sub(title_width))
    } else {
        free_start
    };
    let title = Rect::new(title_x, 0, title_width, bar_height);
    if title_width == 0 {
        return (title, Rect::new(free_start, 0, free_width, bar_height));
    }

    let title_right = title.right();
    let drag = if controls.title_centered {
        let left_gap = title.x.saturating_sub(free_start);
        let right_gap = free_end.saturating_sub(title_right);
        if left_gap >= right_gap {
            Rect::new(free_start, 0, left_gap, bar_height)
        } else {
            Rect::new(title_right, 0, right_gap, bar_height)
        }
    } else {
        Rect::new(
            title_right,
            0,
            free_end.saturating_sub(title_right),
            bar_height,
        )
    };
    (title, drag)
}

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
