// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-skin menu orderings and the canonical custom-skin ordering.

use super::MenuEntry;
use super::entry::{
    CLOSE_PANE, CLOSE_TAB, COPY, NEW_TAB, NEXT_SKIN, NEXT_TAB, OPEN_SETTINGS, PASTE, PREVIOUS_SKIN,
    PREVIOUS_TAB, QUIT, SPLIT_HORIZONTAL, SPLIT_VERTICAL, TOGGLE_FULLSCREEN, TOGGLE_MENU_BAR,
    TOGGLE_PALETTE, TOGGLE_SIDEBAR, TOGGLE_STATUS_BAR, TOGGLE_TAB_BAR,
};
use crate::skin::SkinId;

static DEFAULT_MENU_ENTRIES: [MenuEntry; 19] = [
    NEW_TAB,
    CLOSE_TAB,
    NEXT_TAB,
    PREVIOUS_TAB,
    SPLIT_VERTICAL,
    SPLIT_HORIZONTAL,
    CLOSE_PANE,
    COPY,
    PASTE,
    TOGGLE_PALETTE,
    OPEN_SETTINGS,
    NEXT_SKIN,
    PREVIOUS_SKIN,
    TOGGLE_TAB_BAR,
    TOGGLE_MENU_BAR,
    TOGGLE_STATUS_BAR,
    TOGGLE_SIDEBAR,
    TOGGLE_FULLSCREEN,
    QUIT,
];

static ITERM2_MENU_ENTRIES: [MenuEntry; 19] = [
    NEW_TAB,
    CLOSE_TAB,
    NEXT_TAB,
    PREVIOUS_TAB,
    SPLIT_VERTICAL,
    SPLIT_HORIZONTAL,
    CLOSE_PANE,
    TOGGLE_PALETTE,
    OPEN_SETTINGS,
    COPY,
    PASTE,
    NEXT_SKIN,
    PREVIOUS_SKIN,
    TOGGLE_TAB_BAR,
    TOGGLE_MENU_BAR,
    TOGGLE_STATUS_BAR,
    TOGGLE_SIDEBAR,
    TOGGLE_FULLSCREEN,
    QUIT,
];

static KITTY_MENU_ENTRIES: [MenuEntry; 19] = [
    NEW_TAB,
    CLOSE_TAB,
    NEXT_TAB,
    PREVIOUS_TAB,
    SPLIT_VERTICAL,
    SPLIT_HORIZONTAL,
    CLOSE_PANE,
    NEXT_SKIN,
    PREVIOUS_SKIN,
    TOGGLE_TAB_BAR,
    TOGGLE_MENU_BAR,
    TOGGLE_STATUS_BAR,
    TOGGLE_SIDEBAR,
    COPY,
    PASTE,
    TOGGLE_PALETTE,
    OPEN_SETTINGS,
    TOGGLE_FULLSCREEN,
    QUIT,
];

static POWERSHELL_MENU_ENTRIES: [MenuEntry; 19] = [
    NEW_TAB,
    CLOSE_TAB,
    NEXT_TAB,
    PREVIOUS_TAB,
    COPY,
    PASTE,
    SPLIT_VERTICAL,
    SPLIT_HORIZONTAL,
    CLOSE_PANE,
    TOGGLE_PALETTE,
    OPEN_SETTINGS,
    TOGGLE_FULLSCREEN,
    NEXT_SKIN,
    PREVIOUS_SKIN,
    TOGGLE_TAB_BAR,
    TOGGLE_MENU_BAR,
    TOGGLE_STATUS_BAR,
    TOGGLE_SIDEBAR,
    QUIT,
];

/// Returns the flat actionable menu entries for `skin`.
///
/// Each built-in skin covers every [`crate::MenuCommand`] exactly once in a
/// skin-appropriate order, including interface and module toggles.
#[must_use]
pub fn menu_entries(skin: SkinId) -> &'static [MenuEntry] {
    match skin {
        SkinId::MacOsTerminal => &DEFAULT_MENU_ENTRIES,
        SkinId::Iterm2 => &ITERM2_MENU_ENTRIES,
        SkinId::Kitty => &KITTY_MENU_ENTRIES,
        SkinId::PowerShell => &POWERSHELL_MENU_ENTRIES,
    }
}

/// Canonical menu ordering used by custom skins registered without a
/// dedicated ordering.
pub(crate) fn default_menu_entries() -> &'static [MenuEntry] {
    &DEFAULT_MENU_ENTRIES
}
