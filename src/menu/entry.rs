// SPDX-License-Identifier: GPL-3.0-or-later

//! Menu entry type and the static entry catalogue.

use super::command::MenuCommand;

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

pub(super) const NEW_TAB: MenuEntry = MenuEntry {
    label: "New Tab",
    command: MenuCommand::NewTab,
    shortcut: "Ctrl+Shift+T",
};

pub(super) const CLOSE_TAB: MenuEntry = MenuEntry {
    label: "Close Tab",
    command: MenuCommand::CloseTab,
    shortcut: "Ctrl+Shift+W",
};

pub(super) const NEXT_TAB: MenuEntry = MenuEntry {
    label: "Next Tab",
    command: MenuCommand::NextTab,
    shortcut: "Ctrl+Tab",
};

pub(super) const PREVIOUS_TAB: MenuEntry = MenuEntry {
    label: "Previous Tab",
    command: MenuCommand::PreviousTab,
    shortcut: "Ctrl+Shift+Tab",
};

pub(super) const SPLIT_VERTICAL: MenuEntry = MenuEntry {
    label: "Split Vertically",
    command: MenuCommand::SplitVertical,
    shortcut: "Ctrl+Shift+D",
};

pub(super) const SPLIT_HORIZONTAL: MenuEntry = MenuEntry {
    label: "Split Horizontally",
    command: MenuCommand::SplitHorizontal,
    shortcut: "Ctrl+Shift+E",
};

pub(super) const CLOSE_PANE: MenuEntry = MenuEntry {
    label: "Close Pane",
    command: MenuCommand::ClosePane,
    shortcut: "Ctrl+Shift+X",
};

pub(super) const COPY: MenuEntry = MenuEntry {
    label: "Copy",
    command: MenuCommand::Copy,
    shortcut: "Ctrl+Shift+C",
};

pub(super) const PASTE: MenuEntry = MenuEntry {
    label: "Paste",
    command: MenuCommand::Paste,
    shortcut: "Ctrl+Shift+V",
};

pub(super) const TOGGLE_PALETTE: MenuEntry = MenuEntry {
    label: "Command Palette",
    command: MenuCommand::TogglePalette,
    shortcut: "Ctrl+Shift+P",
};

pub(super) const OPEN_SETTINGS: MenuEntry = MenuEntry {
    label: "Open Settings",
    command: MenuCommand::OpenSettings,
    shortcut: "Ctrl+Shift+,",
};

pub(super) const NEXT_SKIN: MenuEntry = MenuEntry {
    label: "Interface: Next skin",
    command: MenuCommand::NextSkin,
    shortcut: "Ctrl+Alt+]",
};

pub(super) const PREVIOUS_SKIN: MenuEntry = MenuEntry {
    label: "Interface: Previous skin",
    command: MenuCommand::PreviousSkin,
    shortcut: "Ctrl+Alt+[",
};

pub(super) const TOGGLE_TAB_BAR: MenuEntry = MenuEntry {
    label: "Modules: Tab bar",
    command: MenuCommand::ToggleTabBar,
    shortcut: "Ctrl+Alt+T",
};

pub(super) const TOGGLE_MENU_BAR: MenuEntry = MenuEntry {
    label: "Modules: Menu bar",
    command: MenuCommand::ToggleMenuBar,
    shortcut: "Ctrl+Alt+M",
};

pub(super) const TOGGLE_STATUS_BAR: MenuEntry = MenuEntry {
    label: "Modules: Status bar",
    command: MenuCommand::ToggleStatusBar,
    shortcut: "Ctrl+Alt+S",
};

pub(super) const TOGGLE_SIDEBAR: MenuEntry = MenuEntry {
    label: "Modules: Sidebar",
    command: MenuCommand::ToggleSidebar,
    shortcut: "Ctrl+Alt+B",
};

pub(super) const TOGGLE_FULLSCREEN: MenuEntry = MenuEntry {
    label: "Toggle Fullscreen",
    command: MenuCommand::ToggleFullscreen,
    shortcut: "F11",
};

pub(super) const QUIT: MenuEntry = MenuEntry {
    label: "Quit",
    command: MenuCommand::Quit,
    shortcut: "Ctrl+Shift+Q",
};
