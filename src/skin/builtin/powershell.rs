// SPDX-License-Identifier: GPL-3.0-or-later

//! Windows Terminal / PowerShell inspired built-in profile.

use super::labels::POWERSHELL_MENU_LABELS;
use crate::skin::SkinId;
use crate::skin::SkinProfile;
use crate::style::{AccentPosition, ControlSide, ControlStyle, TabStyle};

pub(in crate::skin) const PROFILE: SkinProfile = SkinProfile {
    id: SkinId::PowerShell,
    label: SkinId::PowerShell.label(),
    titlebar: crate::skin::TitlebarSpec {
        height: 32,
        controls: crate::skin::ControlsSpec {
            side: ControlSide::Right,
            style: ControlStyle::Glyphs,
            size: 16,
            spacing: 4,
            margin: 6,
            show_title: true,
            title_centered: false,
        },
        background_mix: 240,
        title_scale: 1,
        show_title: true,
    },
    tabs: crate::skin::TabSpec {
        style: TabStyle::WindowsSlanted,
        height: 34,
        max_width: 240,
        min_width: 110,
        show_close: true,
        accent: AccentPosition::Bottom,
        separator: true,
        active_mix: 240,
        inactive_mix: 130,
        active_accent_mix: 220,
        tab_gap: 4,
    },
    spacing: crate::skin::SpacingSpec {
        padding: 8,
        pane_gap: 4,
        pane_border: 1,
        focus_border: 2,
        corner_radius: 2,
    },
    menu_enabled: true,
    status_enabled: true,
    sidebar_enabled: false,
    menu_labels: POWERSHELL_MENU_LABELS,
};
