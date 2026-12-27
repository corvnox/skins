// SPDX-License-Identifier: GPL-3.0-or-later

//! Reusable geometry, decoration and module-default specs shared by built-in
//! and custom skin definitions.

use crate::skin::id::SkinId;
use crate::style::{AccentPosition, ControlSide, ControlStyle, TabStyle};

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

/// Complete built-in skin description consumed by the window application.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SkinProfile {
    /// Identifier of this profile.
    pub id: SkinId,
    /// Human readable name, matching [`SkinId::label`].
    pub label: &'static str,
    /// Titlebar geometry and controls.
    pub titlebar: TitlebarSpec,
    /// Tab strip geometry and decoration.
    pub tabs: TabSpec,
    /// Pane spacing and border metrics.
    pub spacing: SpacingSpec,
    /// Whether the menu bar module is enabled by default.
    pub menu_enabled: bool,
    /// Whether the status bar module is enabled by default.
    pub status_enabled: bool,
    /// Whether the sidebar module is enabled by default.
    pub sidebar_enabled: bool,
    /// Top-level menu headings shown by the menu bar for this skin.
    pub menu_labels: &'static [&'static str],
}
