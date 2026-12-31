// SPDX-License-Identifier: GPL-3.0-or-later

//! Geometry, decoration and colour-mix values for the tab strip.

use crate::style::{AccentPosition, TabStyle};

/// Geometry, decoration and colour-mix values for the tab strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TabSpec {
    /// Shape style of each tab slot.
    pub style: TabStyle,
    /// Preferred logical tab height in pixels.
    pub height: u32,
    /// Maximum logical width of a tab in pixels.
    pub max_width: u32,
    /// Minimum logical width of a tab in pixels.
    pub min_width: u32,
    /// Whether tabs draw a per-tab close button.
    pub show_close: bool,
    /// Placement of the active-tab accent line.
    pub accent: AccentPosition,
    /// Whether adjacent tabs draw a separator line.
    pub separator: bool,
    /// Fill blend for the active tab, `0..=255`.
    pub active_mix: u8,
    /// Fill blend for inactive tabs, `0..=255`.
    pub inactive_mix: u8,
    /// Accent blend for the active tab, `0..=255`.
    pub active_accent_mix: u8,
    /// Logical gap between adjacent tab slots in pixels.
    pub tab_gap: u32,
}
