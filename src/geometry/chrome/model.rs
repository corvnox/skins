// SPDX-License-Identifier: GPL-3.0-or-later

//! Chrome bar height constants and the computed layout value.

/// Logical height of the menu bar module in pixels.
pub const MENU_BAR_HEIGHT: u32 = 24;

/// Logical height of the status bar module in pixels.
pub const STATUS_BAR_HEIGHT: u32 = 22;

/// Logical width of the sidebar module in pixels.
pub const SIDEBAR_WIDTH: u32 = 200;

/// Physical-pixel heights of the chrome bars and the sidebar width.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ChromeLayout {
    /// Titlebar height in physical pixels (`0` unless custom mode with titlebar).
    pub titlebar_height: u32,
    /// Tab strip height in physical pixels (`0` when the tab bar is detached).
    pub tab_bar_height: u32,
    /// Menu bar height in physical pixels (`0` when detached).
    pub menu_bar_height: u32,
    /// Status bar height in physical pixels (`0` when detached).
    pub status_bar_height: u32,
    /// Sidebar width in physical pixels (`0` when detached).
    pub sidebar_width: u32,
}
