// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane spacing, border thickness and corner radius.

/// Pane spacing, border thickness and corner radius.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SpacingSpec {
    /// Logical inner padding around the content area in pixels.
    pub padding: u32,
    /// Logical gap between panes in pixels.
    pub pane_gap: u32,
    /// Logical thickness of inactive pane borders in pixels.
    pub pane_border: u32,
    /// Logical thickness of the focused pane border in pixels.
    pub focus_border: u32,
    /// Logical corner radius in pixels; `0` means square corners.
    pub corner_radius: u32,
}
