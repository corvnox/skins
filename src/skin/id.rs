// SPDX-License-Identifier: GPL-3.0-or-later

//! Built-in skin identifier and its stable configuration aliases.

use core::fmt;
use core::str::FromStr;

/// Identifier of one of the built-in terminal UI skins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SkinId {
    /// macOS Terminal inspired skin: traffic lights on the left, rounded tabs.
    MacOsTerminal,
    /// iTerm2 inspired skin: flat tabs with separators and a left control cluster.
    Iterm2,
    /// kitty inspired skin: compact tabs with gaps and right-aligned glyph controls.
    #[default]
    Kitty,
    /// Windows Terminal / PowerShell inspired skin: slanted tabs, right controls.
    PowerShell,
}

impl SkinId {
    /// Every built-in skin in cycling order.
    pub const ALL: [SkinId; 4] = [
        SkinId::MacOsTerminal,
        SkinId::Iterm2,
        SkinId::Kitty,
        SkinId::PowerShell,
    ];

    /// Stable machine identifier used in configuration files.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            SkinId::MacOsTerminal => "macos-terminal",
            SkinId::Iterm2 => "iterm2",
            SkinId::Kitty => "kitty",
            SkinId::PowerShell => "powershell",
        }
    }

    /// Human readable skin name for menus and settings.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            SkinId::MacOsTerminal => "macOS Terminal",
            SkinId::Iterm2 => "iTerm2",
            SkinId::Kitty => "kitty",
            SkinId::PowerShell => "PowerShell",
        }
    }

    /// Next skin in [`SkinId::ALL`] order, wrapping around.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            SkinId::MacOsTerminal => SkinId::Iterm2,
            SkinId::Iterm2 => SkinId::Kitty,
            SkinId::Kitty => SkinId::PowerShell,
            SkinId::PowerShell => SkinId::MacOsTerminal,
        }
    }

    /// Previous skin in [`SkinId::ALL`] order, wrapping around.
    #[must_use]
    pub const fn previous(self) -> Self {
        match self {
            SkinId::MacOsTerminal => SkinId::PowerShell,
            SkinId::Iterm2 => SkinId::MacOsTerminal,
            SkinId::Kitty => SkinId::Iterm2,
            SkinId::PowerShell => SkinId::Kitty,
        }
    }
}

impl fmt::Display for SkinId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Error returned when parsing an unknown skin name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ParseSkinError;

impl fmt::Display for ParseSkinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unknown skin id (expected macos-terminal, iterm2, kitty or powershell)")
    }
}

impl core::error::Error for ParseSkinError {}

impl FromStr for SkinId {
    type Err = ParseSkinError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let name = input.trim();
        if name.eq_ignore_ascii_case("macos-terminal")
            || name.eq_ignore_ascii_case("macos")
            || name.eq_ignore_ascii_case("mac")
            || name.eq_ignore_ascii_case("terminal")
        {
            Ok(Self::MacOsTerminal)
        } else if name.eq_ignore_ascii_case("iterm") || name.eq_ignore_ascii_case("iterm2") {
            Ok(Self::Iterm2)
        } else if name.eq_ignore_ascii_case("kitty") {
            Ok(Self::Kitty)
        } else if name.eq_ignore_ascii_case("powershell")
            || name.eq_ignore_ascii_case("windows-terminal")
            || name.eq_ignore_ascii_case("wt")
        {
            Ok(Self::PowerShell)
        } else {
            Err(ParseSkinError)
        }
    }
}
