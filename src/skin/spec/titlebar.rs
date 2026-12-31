// SPDX-License-Identifier: GPL-3.0-or-later

//! Titlebar dimensions, controls and title presentation.

use super::controls::ControlsSpec;

/// Titlebar dimensions, controls and title presentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TitlebarSpec {
    /// Logical titlebar height in pixels.
    pub height: u32,
    /// Window control geometry and style.
    pub controls: ControlsSpec,
    /// Blend of the titlebar fill over the base background, `0..=255`.
    pub background_mix: u8,
    /// Relative title text scale; `1` is the base UI text scale.
    pub title_scale: u32,
    /// Whether the titlebar renders a title at all.
    pub show_title: bool,
}
