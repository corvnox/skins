// SPDX-License-Identifier: GPL-3.0-or-later

//! Placement of the active-tab accent line.

use core::fmt;
use core::str::FromStr;

use super::super::error::{ParseStyleError, matches};

/// Placement of the active-tab accent line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AccentPosition {
    /// No active-tab indicator.
    None,
    /// Compact indicator line above the active tab content (legacy).
    Top,
    /// Compact indicator line along the bottom inside the active tab.
    Bottom,
    /// Small accent dot next to the active tab title.
    Dot,
}

impl AccentPosition {
    /// Canonical lowercase configuration string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Dot => "dot",
        }
    }
}

impl fmt::Display for AccentPosition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for AccentPosition {
    type Err = ParseStyleError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        if matches(input, &["none", "off"]) {
            Ok(Self::None)
        } else if matches(input, &["top", "line-top", "above"]) {
            Ok(Self::Top)
        } else if matches(
            input,
            &["bottom", "line", "line-bottom", "below", "underline"],
        ) {
            Ok(Self::Bottom)
        } else if matches(input, &["dot", "indicator-dot", "bullet", "point"]) {
            Ok(Self::Dot)
        } else {
            Err(ParseStyleError)
        }
    }
}
