// SPDX-License-Identifier: GPL-3.0-or-later

//! Host commands dispatched by menu bar entries.

/// Host command dispatched when a menu entry is activated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MenuCommand {
    /// Open a new tab.
    NewTab,
    /// Close the active tab.
    CloseTab,
    /// Focus the next tab.
    NextTab,
    /// Focus the previous tab.
    PreviousTab,
    /// Split the active pane vertically.
    SplitVertical,
    /// Split the active pane horizontally.
    SplitHorizontal,
    /// Close the active pane.
    ClosePane,
    /// Copy the current selection or screen.
    Copy,
    /// Paste from the clipboard.
    Paste,
    /// Open or close the command palette.
    TogglePalette,
    /// Open the settings overlay.
    OpenSettings,
    /// Switch to the next skin in [`crate::SkinId::ALL`] order.
    NextSkin,
    /// Switch to the previous skin in [`crate::SkinId::ALL`] order.
    PreviousSkin,
    /// Attach or detach the tab bar module.
    ToggleTabBar,
    /// Attach or detach the menu bar module.
    ToggleMenuBar,
    /// Attach or detach the status bar module.
    ToggleStatusBar,
    /// Attach or detach the sidebar module.
    ToggleSidebar,
    /// Toggle fullscreen mode.
    ToggleFullscreen,
    /// Quit the application.
    Quit,
}

impl MenuCommand {
    /// Every menu command in canonical order.
    pub const ALL: [MenuCommand; 19] = [
        MenuCommand::NewTab,
        MenuCommand::CloseTab,
        MenuCommand::NextTab,
        MenuCommand::PreviousTab,
        MenuCommand::SplitVertical,
        MenuCommand::SplitHorizontal,
        MenuCommand::ClosePane,
        MenuCommand::Copy,
        MenuCommand::Paste,
        MenuCommand::TogglePalette,
        MenuCommand::OpenSettings,
        MenuCommand::NextSkin,
        MenuCommand::PreviousSkin,
        MenuCommand::ToggleTabBar,
        MenuCommand::ToggleMenuBar,
        MenuCommand::ToggleStatusBar,
        MenuCommand::ToggleSidebar,
        MenuCommand::ToggleFullscreen,
        MenuCommand::Quit,
    ];
}
