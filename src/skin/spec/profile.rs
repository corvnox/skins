// SPDX-License-Identifier: GPL-3.0-or-later

//! Complete built-in skin description consumed by the window application.

use crate::skin::id::SkinId;

use super::spacing::SpacingSpec;
use super::tabs::TabSpec;
use super::titlebar::TitlebarSpec;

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
