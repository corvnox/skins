// SPDX-License-Identifier: GPL-3.0-or-later

//! Dispatch from built-in skins to their menu orderings.

use crate::menu::MenuEntry;
use crate::skin::SkinId;

use super::default::DEFAULT_MENU_ENTRIES;
use super::iterm2::ITERM2_MENU_ENTRIES;
use super::kitty::KITTY_MENU_ENTRIES;
use super::powershell::POWERSHELL_MENU_ENTRIES;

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
