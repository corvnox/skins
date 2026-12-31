// SPDX-License-Identifier: GPL-3.0-or-later

//! Geometry and presentation of the titlebar window controls.

use crate::style::{ControlSide, ControlStyle};

/// Geometry and presentation of the titlebar window controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ControlsSpec {
    /// Anchored edge of the control cluster.
    pub side: ControlSide,
    /// Visual style of each control.
    pub style: ControlStyle,
    /// Logical control diameter in pixels.
    pub size: u32,
    /// Logical gap between adjacent controls in pixels.
    pub spacing: u32,
    /// Logical inset from the anchored window edge in pixels.
    pub margin: u32,
    /// Whether the titlebar shows a window title.
    pub show_title: bool,
    /// Whether the title is centred in the titlebar when space allows.
    pub title_centered: bool,
}
