// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared assertions that a rectangle stays inside the titlebar.

use corvnox_skins::Rect;

pub(super) fn assert_inside(rect: Rect, window_width: u32, bar_height: u32, context: &str) {
    assert!(
        rect.x <= window_width,
        "{context}: x {} > {window_width}",
        rect.x
    );
    assert!(
        rect.right() <= window_width,
        "{context}: right {} > {window_width}",
        rect.right()
    );
    assert!(
        rect.y <= bar_height,
        "{context}: y {} > {bar_height}",
        rect.y
    );
    assert!(
        rect.bottom() <= bar_height,
        "{context}: bottom {} > {bar_height}",
        rect.bottom()
    );
}
