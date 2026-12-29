// SPDX-License-Identifier: GPL-3.0-or-later

//! iTerm2 inspired built-in profile.

use super::labels::ITERM2_MENU_LABELS;
use crate::skin::SkinId;
use crate::skin::SkinProfile;
use crate::style::{AccentPosition, ControlSide, ControlStyle, TabStyle};

pub(in crate::skin) const PROFILE: SkinProfile = SkinProfile {
    id: SkinId::Iterm2,
    label: SkinId::Iterm2.label(),
    titlebar: crate::skin::TitlebarSpec {
        height: 30,
        controls: crate::skin::ControlsSpec {
            side: ControlSide::Left,
            style: ControlStyle::Glyphs,
            size: 14,
            spacing: 6,
            margin: 10,
            show_title: true,
            title_centered: false,
        },
        background_mix: 230,
        title_scale: 1,
        show_title: true,
    },
    tabs: crate::skin::TabSpec {
        style: TabStyle::ItermFlat,
        height: 30,
        max_width: 240,
        min_width: 120,
        show_close: true,
        accent: AccentPosition::Bottom,
        separator: true,
        active_mix: 255,
        inactive_mix: 180,
        active_accent_mix: 180,
        tab_gap: 0,
    },
    spacing: crate::skin::SpacingSpec {
        padding: 6,
        pane_gap: 3,
        pane_border: 1,
        focus_border: 2,
        corner_radius: 4,
    },
    menu_enabled: true,
    status_enabled: true,
    sidebar_enabled: false,
    menu_labels: ITERM2_MENU_LABELS,
};
