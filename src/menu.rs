// SPDX-License-Identifier: GPL-3.0-or-later

//! Flat actionable menu model rendered by the host as menu buttons.

use crate::skin::SkinId;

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
    /// Switch to the next skin in [`SkinId::ALL`] order.
    NextSkin,
    /// Switch to the previous skin in [`SkinId::ALL`] order.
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

/// One actionable menu bar entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MenuEntry {
    /// Visible button label.
    pub label: &'static str,
    /// Command dispatched when the entry is activated.
    pub command: MenuCommand,
    /// Shortcut hint shown next to the label.
    pub shortcut: &'static str,
}

const NEW_TAB: MenuEntry = MenuEntry {
    label: "New Tab",
    command: MenuCommand::NewTab,
    shortcut: "Ctrl+Shift+T",
};

const CLOSE_TAB: MenuEntry = MenuEntry {
    label: "Close Tab",
    command: MenuCommand::CloseTab,
    shortcut: "Ctrl+Shift+W",
};

const NEXT_TAB: MenuEntry = MenuEntry {
    label: "Next Tab",
    command: MenuCommand::NextTab,
    shortcut: "Ctrl+Tab",
};

const PREVIOUS_TAB: MenuEntry = MenuEntry {
    label: "Previous Tab",
    command: MenuCommand::PreviousTab,
    shortcut: "Ctrl+Shift+Tab",
};

const SPLIT_VERTICAL: MenuEntry = MenuEntry {
    label: "Split Vertically",
    command: MenuCommand::SplitVertical,
    shortcut: "Ctrl+Shift+D",
};

const SPLIT_HORIZONTAL: MenuEntry = MenuEntry {
    label: "Split Horizontally",
    command: MenuCommand::SplitHorizontal,
    shortcut: "Ctrl+Shift+E",
};

const CLOSE_PANE: MenuEntry = MenuEntry {
    label: "Close Pane",
    command: MenuCommand::ClosePane,
    shortcut: "Ctrl+Shift+X",
};

const COPY: MenuEntry = MenuEntry {
    label: "Copy",
    command: MenuCommand::Copy,
    shortcut: "Ctrl+Shift+C",
};

const PASTE: MenuEntry = MenuEntry {
    label: "Paste",
    command: MenuCommand::Paste,
    shortcut: "Ctrl+Shift+V",
};

const TOGGLE_PALETTE: MenuEntry = MenuEntry {
    label: "Command Palette",
    command: MenuCommand::TogglePalette,
    shortcut: "Ctrl+Shift+P",
};

const OPEN_SETTINGS: MenuEntry = MenuEntry {
    label: "Open Settings",
    command: MenuCommand::OpenSettings,
    shortcut: "Ctrl+Shift+,",
};

const NEXT_SKIN: MenuEntry = MenuEntry {
    label: "Interface: Next skin",
    command: MenuCommand::NextSkin,
    shortcut: "Ctrl+Alt+]",
};

const PREVIOUS_SKIN: MenuEntry = MenuEntry {
    label: "Interface: Previous skin",
    command: MenuCommand::PreviousSkin,
    shortcut: "Ctrl+Alt+[",
};

const TOGGLE_TAB_BAR: MenuEntry = MenuEntry {
    label: "Modules: Tab bar",
    command: MenuCommand::ToggleTabBar,
    shortcut: "Ctrl+Alt+T",
};

const TOGGLE_MENU_BAR: MenuEntry = MenuEntry {
    label: "Modules: Menu bar",
    command: MenuCommand::ToggleMenuBar,
    shortcut: "Ctrl+Alt+M",
};

const TOGGLE_STATUS_BAR: MenuEntry = MenuEntry {
    label: "Modules: Status bar",
    command: MenuCommand::ToggleStatusBar,
    shortcut: "Ctrl+Alt+S",
};

const TOGGLE_SIDEBAR: MenuEntry = MenuEntry {
    label: "Modules: Sidebar",
    command: MenuCommand::ToggleSidebar,
    shortcut: "Ctrl+Alt+B",
};

const TOGGLE_FULLSCREEN: MenuEntry = MenuEntry {
    label: "Toggle Fullscreen",
    command: MenuCommand::ToggleFullscreen,
    shortcut: "F11",
};

const QUIT: MenuEntry = MenuEntry {
    label: "Quit",
    command: MenuCommand::Quit,
    shortcut: "Ctrl+Shift+Q",
};

static MACOS_MENU_ENTRIES: [MenuEntry; 19] = [
    NEW_TAB,
    CLOSE_TAB,
    NEXT_TAB,
    PREVIOUS_TAB,
    SPLIT_VERTICAL,
    SPLIT_HORIZONTAL,
    CLOSE_PANE,
    COPY,
    PASTE,
    TOGGLE_PALETTE,
    OPEN_SETTINGS,
    NEXT_SKIN,
    PREVIOUS_SKIN,
    TOGGLE_TAB_BAR,
    TOGGLE_MENU_BAR,
    TOGGLE_STATUS_BAR,
    TOGGLE_SIDEBAR,
    TOGGLE_FULLSCREEN,
    QUIT,
];

static ITERM2_MENU_ENTRIES: [MenuEntry; 19] = [
    NEW_TAB,
    CLOSE_TAB,
    NEXT_TAB,
    PREVIOUS_TAB,
    SPLIT_VERTICAL,
    SPLIT_HORIZONTAL,
    CLOSE_PANE,
    TOGGLE_PALETTE,
    OPEN_SETTINGS,
    COPY,
    PASTE,
    NEXT_SKIN,
    PREVIOUS_SKIN,
    TOGGLE_TAB_BAR,
    TOGGLE_MENU_BAR,
    TOGGLE_STATUS_BAR,
    TOGGLE_SIDEBAR,
    TOGGLE_FULLSCREEN,
    QUIT,
];

static KITTY_MENU_ENTRIES: [MenuEntry; 19] = [
    NEW_TAB,
    CLOSE_TAB,
    NEXT_TAB,
    PREVIOUS_TAB,
    SPLIT_VERTICAL,
    SPLIT_HORIZONTAL,
    CLOSE_PANE,
    NEXT_SKIN,
    PREVIOUS_SKIN,
    TOGGLE_TAB_BAR,
    TOGGLE_MENU_BAR,
    TOGGLE_STATUS_BAR,
    TOGGLE_SIDEBAR,
    COPY,
    PASTE,
    TOGGLE_PALETTE,
    OPEN_SETTINGS,
    TOGGLE_FULLSCREEN,
    QUIT,
];

static POWERSHELL_MENU_ENTRIES: [MenuEntry; 19] = [
    NEW_TAB,
    CLOSE_TAB,
    NEXT_TAB,
    PREVIOUS_TAB,
    COPY,
    PASTE,
    SPLIT_VERTICAL,
    SPLIT_HORIZONTAL,
    CLOSE_PANE,
    TOGGLE_PALETTE,
    OPEN_SETTINGS,
    TOGGLE_FULLSCREEN,
    NEXT_SKIN,
    PREVIOUS_SKIN,
    TOGGLE_TAB_BAR,
    TOGGLE_MENU_BAR,
    TOGGLE_STATUS_BAR,
    TOGGLE_SIDEBAR,
    QUIT,
];

/// Returns the flat actionable menu entries for `skin`.
///
/// Each built-in skin covers every [`MenuCommand`] exactly once in a
/// skin-appropriate order, including interface and module toggles.
#[must_use]
pub fn menu_entries(skin: SkinId) -> &'static [MenuEntry] {
    match skin {
        SkinId::MacOsTerminal => &MACOS_MENU_ENTRIES,
        SkinId::Iterm2 => &ITERM2_MENU_ENTRIES,
        SkinId::Kitty => &KITTY_MENU_ENTRIES,
        SkinId::PowerShell => &POWERSHELL_MENU_ENTRIES,
    }
}
