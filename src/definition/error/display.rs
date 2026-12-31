// SPDX-License-Identifier: GPL-3.0-or-later

//! Human-readable formatting for validation errors.

use core::fmt;

use super::kind::SkinValidationError;

impl fmt::Display for SkinValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::EmptyName => f.write_str("skin name must not be empty"),
            Self::NameTooLong { len, max } => {
                write!(f, "skin name length {len} exceeds maximum {max}")
            }
            Self::InvalidNameChar { index, ch } => {
                write!(f, "invalid skin name character {ch:?} at index {index}")
            }
            Self::InvalidNameBoundary { ch } => {
                write!(
                    f,
                    "skin name must start and end with alphanumeric, got {ch:?}"
                )
            }
            Self::EmptyLabel => f.write_str("skin label must not be empty"),
            Self::LabelTooLong { len, max } => {
                write!(f, "skin label length {len} exceeds maximum {max}")
            }
            Self::LabelControlChar { ch } => {
                write!(f, "skin label contains control character {ch:?}")
            }
            Self::EmptyMenuLabels => f.write_str("skin must declare at least one menu label"),
            Self::TooManyMenuLabels { count, max } => {
                write!(f, "skin declares {count} menu labels, maximum is {max}")
            }
            Self::EmptyMenuLabel { index } => {
                write!(f, "menu label at index {index} must not be empty")
            }
            Self::MenuLabelTooLong { index, len, max } => {
                write!(
                    f,
                    "menu label at index {index} has length {len}, maximum is {max}"
                )
            }
            Self::MenuLabelControlChar { index, ch } => {
                write!(
                    f,
                    "menu label at index {index} contains control character {ch:?}"
                )
            }
            Self::ZeroTitlebarHeight => f.write_str("titlebar height must be greater than zero"),
            Self::ZeroControlSize => f.write_str("control size must be greater than zero"),
            Self::ZeroTitleScale => f.write_str("title scale must be greater than zero"),
            Self::ZeroTabHeight => f.write_str("tab height must be greater than zero"),
            Self::ZeroTabMinWidth => f.write_str("tab minimum width must be greater than zero"),
            Self::InvertedTabWidths { min, max } => {
                write!(f, "tab max width {max} is smaller than min width {min}")
            }
            Self::ZeroPaneBorder => f.write_str("pane border must be greater than zero"),
            Self::InvertedBorderWidths { pane, focus } => {
                write!(f, "focus border {focus} is thinner than pane border {pane}")
            }
            Self::DimensionTooLarge { field, value, max } => {
                write!(f, "{field} value {value} exceeds maximum {max}")
            }
        }
    }
}

impl core::error::Error for SkinValidationError {}
