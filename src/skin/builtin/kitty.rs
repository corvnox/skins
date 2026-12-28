// SPDX-License-Identifier: GPL-3.0-or-later

//! kitty inspired built-in profile.

use super::labels::KITTY_MENU_LABELS;
use crate::skin::SkinId;
use crate::skin::SkinProfile;
use crate::style::{AccentPosition, ControlSide, ControlStyle, TabStyle};

pub(in crate::skin) const PROFILE: SkinProfile = SkinProfile {
    id: SkinId::Kitty,
    label: SkinId::Kitty.label(),
    titlebar: crate::skin::TitlebarSpec {
        height: 32,
        controls: crate::skin::ControlsSpec {
            side: ControlSide::Right,
            style: ControlStyle::Glyphs,
            size: 14,
            spacing: 6,
            margin: 8,
            show_title: true,
            title_centered: false,
        },
        background_mix: 190,
        title_scale: 1,
        show_title: true,
    },
    tabs: crate::skin::TabSpec {
        style: TabStyle::KittyCompact,
        height: 30,
        max_width: 180,
        min_width: 90,
        show_close: true,
        accent: AccentPosition::Bottom,
        separator: false,
        active_mix: 235,
        inactive_mix: 120,
        active_accent_mix: 200,
        tab_gap: 6,
    },
    spacing: crate::skin::SpacingSpec {
        padding: 4,
        pane_gap: 2,
        pane_border: 1,
        focus_border: 2,
        corner_radius: 0,
    },
    menu_enabled: false,
    status_enabled: false,
    sidebar_enabled: false,
    menu_labels: KITTY_MENU_LABELS,
};
