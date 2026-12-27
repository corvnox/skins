// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab strip slot layout shared by built-in and custom skins.

use alloc::vec::Vec;

use crate::scale::{normalize_scale, scaled_px};
use crate::skin::TabSpec;

/// One laid-out tab slot in physical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TabSlot {
    /// Left edge in pixels.
    pub x: u32,
    /// Top edge in pixels.
    pub y: u32,
    /// Slot width in pixels.
    pub width: u32,
    /// Slot height in pixels.
    pub height: u32,
    /// Whether this slot is the active tab.
    pub active: bool,
}

/// Lays out `count` tab slots from the left edge of a tab bar.
///
/// `window_width` and `height` are physical pixels; `spec.min_width`,
/// `spec.max_width` and `spec.tab_gap` are logical and scaled by `scale`
/// (invalid scales fall back to `1.0`). One slot is returned per tab unless
/// `count`, `window_width` or `height` is zero. Each slot gets the usable width
/// per tab clamped to `[min_width, max_width]` and consecutive slots are
/// separated by `tab_gap`. When `active` is out of range no slot is active.
#[must_use]
pub fn layout_tabs(
    window_width: u32,
    count: usize,
    active: usize,
    spec: &TabSpec,
    height: u32,
    scale: f64,
) -> Vec<TabSlot> {
    if count == 0 || window_width == 0 || height == 0 {
        return Vec::new();
    }
    let factor = normalize_scale(scale);
    let max_width = scaled_px(spec.max_width, factor).max(1);
    let min_width = scaled_px(spec.min_width, factor).max(1).min(max_width);
    let gap = scaled_px(spec.tab_gap, factor);

    let slots = u32::try_from(count).unwrap_or(u32::MAX);
    let total_gap = u64::from(slots.saturating_sub(1))
        .saturating_mul(u64::from(gap))
        .min(u64::from(u32::MAX));
    let usable = u64::from(window_width).saturating_sub(total_gap);
    let per_tab = usable / u64::from(slots.max(1));
    let width = per_tab.clamp(u64::from(min_width), u64::from(max_width)) as u32;
    let stride = width.saturating_add(gap);

    let mut tabs = Vec::with_capacity(count);
    for index in 0..count {
        let x = u32::try_from(index)
            .unwrap_or(u32::MAX)
            .saturating_mul(stride);
        tabs.push(TabSlot {
            x,
            y: 0,
            width,
            height,
            active: index == active,
        });
    }
    tabs
}
