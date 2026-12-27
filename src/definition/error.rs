// SPDX-License-Identifier: GPL-3.0-or-later

//! Typed errors returned when validating a custom skin definition.

use core::fmt;

/// Reason a [`crate::SkinDefinition`] failed validation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SkinValidationError {
    /// The skin name is empty.
    EmptyName,
    /// The skin name exceeds the byte limit.
    NameTooLong {
        /// Actual byte length.
        len: usize,
        /// Allowed maximum in bytes.
        max: usize,
    },
    /// The skin name contains a character outside `[a-z0-9_-]`.
    InvalidNameChar {
        /// Character index in the name.
        index: usize,
        /// Rejected character.
        ch: char,
    },
    /// The first or last name character is `-` or `_` instead of alphanumeric.
    InvalidNameBoundary {
        /// Rejected boundary character.
        ch: char,
    },
    /// The skin label is empty or whitespace-only.
    EmptyLabel,
    /// The skin label exceeds the byte limit.
    LabelTooLong {
        /// Actual byte length.
        len: usize,
        /// Allowed maximum in bytes.
        max: usize,
    },
    /// The skin label contains a control character.
    LabelControlChar {
        /// Rejected control character.
        ch: char,
    },
    /// The menu labels list is empty.
    EmptyMenuLabels,
    /// The menu labels list exceeds the count limit.
    TooManyMenuLabels {
        /// Actual number of labels.
        count: usize,
        /// Allowed maximum count.
        max: usize,
    },
    /// A menu label is empty or whitespace-only.
    EmptyMenuLabel {
        /// Index of the empty label.
        index: usize,
    },
    /// A menu label exceeds the byte limit.
    MenuLabelTooLong {
        /// Index of the long label.
        index: usize,
        /// Actual byte length.
        len: usize,
        /// Allowed maximum in bytes.
        max: usize,
    },
    /// A menu label contains a control character.
    MenuLabelControlChar {
        /// Index of the offending label.
        index: usize,
        /// Rejected control character.
        ch: char,
    },
    /// The titlebar height is zero.
    ZeroTitlebarHeight,
    /// The titlebar control size is zero.
    ZeroControlSize,
    /// The titlebar title scale is zero.
    ZeroTitleScale,
    /// The tab height is zero.
    ZeroTabHeight,
    /// The tab minimum width is zero.
    ZeroTabMinWidth,
    /// The tab maximum width is smaller than the minimum width.
    InvertedTabWidths {
        /// Minimum tab width.
        min: u32,
        /// Maximum tab width.
        max: u32,
    },
    /// The quiet pane border thickness is zero.
    ZeroPaneBorder,
    /// The focus border is thinner than the quiet pane border.
    InvertedBorderWidths {
        /// Quiet pane border thickness.
        pane: u32,
        /// Focus border thickness.
        focus: u32,
    },
    /// A logical geometry value exceeds its allowed bound.
    DimensionTooLarge {
        /// Field or rule that overflowed.
        field: &'static str,
        /// Rejected value.
        value: u32,
        /// Allowed maximum value.
        max: u32,
    },
}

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
