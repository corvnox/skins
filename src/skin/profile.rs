// SPDX-License-Identifier: GPL-3.0-or-later

//! Built-in profile dispatch from [`SkinId`] to static profile data.

use crate::skin::SkinId;
use crate::skin::SkinProfile;
use crate::skin::builtin::{
    ITERM2_PROFILE, KITTY_PROFILE, MACOS_TERMINAL_PROFILE, POWERSHELL_PROFILE,
};

/// Returns the built-in profile for `id`.
#[must_use]
pub const fn profile(id: SkinId) -> SkinProfile {
    match id {
        SkinId::MacOsTerminal => MACOS_TERMINAL_PROFILE,
        SkinId::Iterm2 => ITERM2_PROFILE,
        SkinId::Kitty => KITTY_PROFILE,
        SkinId::PowerShell => POWERSHELL_PROFILE,
    }
}
