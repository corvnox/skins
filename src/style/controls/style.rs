// SPDX-License-Identifier: GPL-3.0-or-later

//! Visual style used to draw the window controls.

use core::fmt;
use core::str::FromStr;

use super::super::error::{ParseStyleError, matches};

/// Visual style used to draw the window controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ControlStyle {
    /// Circle "traffic light" buttons.
    TrafficLights,
    /// Glyph buttons such as `_`, `[]` and `X`.
    Glyphs,
    /// Small filled dots.
    Dots,
}

impl ControlStyle {
    /// Canonical lowercase configuration string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TrafficLights => "traffic-lights",
            Self::Glyphs => "glyphs",
            Self::Dots => "dots",
        }
    }
}

impl fmt::Display for ControlStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ControlStyle {
    type Err = ParseStyleError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        if matches(
            input,
            &[
                "traffic-lights",
                "traffic_lights",
                "trafficlights",
                "traffic",
            ],
        ) {
            Ok(Self::TrafficLights)
        } else if matches(input, &["glyphs", "glyph"]) {
            Ok(Self::Glyphs)
        } else if matches(input, &["dots", "dot"]) {
            Ok(Self::Dots)
        } else {
            Err(ParseStyleError)
        }
    }
}
