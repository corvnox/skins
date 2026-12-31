// SPDX-License-Identifier: GPL-3.0-or-later

//! Parsing of built-in skin names and their aliases.

use core::fmt;
use core::str::FromStr;

use super::skin_id::SkinId;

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
