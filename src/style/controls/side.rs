// SPDX-License-Identifier: GPL-3.0-or-later

//! Side of the titlebar that holds the window control buttons.

use core::fmt;
use core::str::FromStr;

use super::super::error::{ParseStyleError, matches};

/// Side of the titlebar that holds the window control buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ControlSide {
    /// Controls are anchored to the left edge.
    Left,
    /// Controls are anchored to the right edge.
    Right,
}

impl ControlSide {
    /// Canonical lowercase configuration string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

impl fmt::Display for ControlSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ControlSide {
    type Err = ParseStyleError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        if matches(input, &["left"]) {
            Ok(Self::Left)
        } else if matches(input, &["right"]) {
            Ok(Self::Right)
        } else {
            Err(ParseStyleError)
        }
    }
}
