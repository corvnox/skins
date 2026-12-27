// SPDX-License-Identifier: GPL-3.0-or-later

//! Style parsing error and shared case-insensitive matcher.

use core::fmt;

/// Error returned when parsing an unknown style value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ParseStyleError;

impl fmt::Display for ParseStyleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unknown skin style value")
    }
}

impl core::error::Error for ParseStyleError {}

pub(super) fn matches(input: &str, names: &[&str]) -> bool {
    let value = input.trim();
    names.iter().any(|name| value.eq_ignore_ascii_case(name))
}
