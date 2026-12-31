// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab slot shape and decoration style.

use core::fmt;
use core::str::FromStr;

use super::super::error::{ParseStyleError, matches};

/// Shape and decoration style of tab slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TabStyle {
    /// Rounded macOS-style tabs.
    MacRounded,
    /// Flat iTerm2-style tabs with separators.
    ItermFlat,
    /// Compact kitty-style tabs separated by gaps.
    KittyCompact,
    /// Slanted Windows Terminal style tabs.
    WindowsSlanted,
}

impl TabStyle {
    /// Canonical lowercase configuration string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MacRounded => "mac-rounded",
            Self::ItermFlat => "iterm-flat",
            Self::KittyCompact => "kitty-compact",
            Self::WindowsSlanted => "windows-slanted",
        }
    }
}

impl fmt::Display for TabStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for TabStyle {
    type Err = ParseStyleError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        if matches(input, &["mac-rounded", "mac_rounded", "mac", "rounded"]) {
            Ok(Self::MacRounded)
        } else if matches(input, &["iterm-flat", "iterm_flat", "iterm", "flat"]) {
            Ok(Self::ItermFlat)
        } else if matches(
            input,
            &["kitty-compact", "kitty_compact", "kitty", "compact"],
        ) {
            Ok(Self::KittyCompact)
        } else if matches(
            input,
            &["windows-slanted", "windows_slanted", "windows", "slanted"],
        ) {
            Ok(Self::WindowsSlanted)
        } else {
            Err(ParseStyleError)
        }
    }
}
