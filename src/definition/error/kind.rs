// SPDX-License-Identifier: GPL-3.0-or-later

//! Validation error variants for custom skin definitions.

/// Reason a [`crate::SkinDefinition`] failed validation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum SkinValidationError {
    /// The skin name is empty.
    EmptyName,
    /// The skin name exceeds the byte limit (`len` actual, `max` allowed).
    NameTooLong { len: usize, max: usize },
    /// The skin name contains a character outside `[a-z0-9_-]` (`index`, `ch`).
    InvalidNameChar { index: usize, ch: char },
    /// The first or last name character is `-` or `_` instead of alphanumeric.
    InvalidNameBoundary { ch: char },
    /// The skin label is empty or whitespace-only.
    EmptyLabel,
    /// The skin label exceeds the byte limit (`len` actual, `max` allowed).
    LabelTooLong { len: usize, max: usize },
    /// The skin label contains a control character (`ch`).
    LabelControlChar { ch: char },
    /// The menu labels list is empty.
    EmptyMenuLabels,
    /// The menu labels list exceeds the count limit (`count`, `max`).
    TooManyMenuLabels { count: usize, max: usize },
    /// A menu label is empty or whitespace-only (`index`).
    EmptyMenuLabel { index: usize },
    /// A menu label exceeds the byte limit (`index`, `len`, `max`).
    MenuLabelTooLong {
        index: usize,
        len: usize,
        max: usize,
    },
    /// A menu label contains a control character (`index`, `ch`).
    MenuLabelControlChar { index: usize, ch: char },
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
    /// The tab maximum width is smaller than the minimum width (`min`, `max`).
    InvertedTabWidths { min: u32, max: u32 },
    /// The quiet pane border thickness is zero.
    ZeroPaneBorder,
    /// The focus border is thinner than the quiet pane border (`pane`, `focus`).
    InvertedBorderWidths { pane: u32, focus: u32 },
    /// A logical geometry value exceeds its allowed bound (`field`, `value`, `max`).
    DimensionTooLarge {
        field: &'static str,
        value: u32,
        max: u32,
    },
}
