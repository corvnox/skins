// SPDX-License-Identifier: GPL-3.0-or-later

//! Interactive window-control button identity and metadata.

/// Interactive window control drawn on the custom titlebar.
///
/// Logical order, also used by [`titlebar_buttons`] and [`button_rects`], is
/// `[Minimize, Maximize, Close]`. It is the left-to-right visual order on both
/// sides of the titlebar; right-side controls are anchored to the right edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TitlebarButton {
    /// Minimize the window.
    Minimize,
    /// Toggle maximize/restore.
    Maximize,
    /// Close the window.
    Close,
}

impl TitlebarButton {
    /// Buttons in logical and left-to-right visual order.
    pub const ALL: [TitlebarButton; 3] = [
        TitlebarButton::Minimize,
        TitlebarButton::Maximize,
        TitlebarButton::Close,
    ];

    /// Accessible name for the button.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            TitlebarButton::Minimize => "Minimize",
            TitlebarButton::Maximize => "Maximize",
            TitlebarButton::Close => "Close",
        }
    }

    /// ASCII icon used by the built-in bitmap UI font.
    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            TitlebarButton::Minimize => "_",
            TitlebarButton::Maximize => "[]",
            TitlebarButton::Close => "X",
        }
    }
}
