// SPDX-License-Identifier: GPL-3.0-or-later

//! macOS Terminal inspired built-in profile.

use super::labels::MACOS_MENU_LABELS;
use crate::skin::SkinId;
use crate::skin::SkinProfile;
use crate::style::{AccentPosition, ControlSide, ControlStyle, TabStyle};

pub(in crate::skin) const PROFILE: SkinProfile = SkinProfile {
    id: SkinId::MacOsTerminal,
    label: SkinId::MacOsTerminal.label(),
    titlebar: crate::skin::TitlebarSpec {
        height: 28,
        controls: crate::skin::ControlsSpec {
            side: ControlSide::Left,
            style: ControlStyle::TrafficLights,
            size: 12,
            spacing: 8,
            margin: 10,
            show_title: true,
            title_centered: true,
        },
        background_mix: 200,
        title_scale: 1,
        show_title: true,
    },
    tabs: crate::skin::TabSpec {
        style: TabStyle::MacRounded,
        height: 28,
        max_width: 220,
        min_width: 120,
        show_close: false,
        accent: AccentPosition::None,
        separator: false,
        active_mix: 210,
        inactive_mix: 140,
        active_accent_mix: 64,
        tab_gap: 2,
    },
    spacing: crate::skin::SpacingSpec {
        padding: 10,
        pane_gap: 4,
        pane_border: 1,
        focus_border: 2,
        corner_radius: 10,
    },
    menu_enabled: true,
    status_enabled: false,
    sidebar_enabled: false,
    menu_labels: MACOS_MENU_LABELS,
};
