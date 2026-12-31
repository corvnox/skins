// SPDX-License-Identifier: GPL-3.0-or-later

//! Application interface and module-toggle menu entry definitions.

use super::super::command::MenuCommand;
use super::model::MenuEntry;

pub(in crate::menu) const NEXT_SKIN: MenuEntry = MenuEntry {
    label: "Interface: Next skin",
    command: MenuCommand::NextSkin,
    shortcut: "Ctrl+Alt+]",
};

pub(in crate::menu) const PREVIOUS_SKIN: MenuEntry = MenuEntry {
    label: "Interface: Previous skin",
    command: MenuCommand::PreviousSkin,
    shortcut: "Ctrl+Alt+[",
};

pub(in crate::menu) const TOGGLE_TAB_BAR: MenuEntry = MenuEntry {
    label: "Modules: Tab bar",
    command: MenuCommand::ToggleTabBar,
    shortcut: "Ctrl+Alt+T",
};

pub(in crate::menu) const TOGGLE_MENU_BAR: MenuEntry = MenuEntry {
    label: "Modules: Menu bar",
    command: MenuCommand::ToggleMenuBar,
    shortcut: "Ctrl+Alt+M",
};

pub(in crate::menu) const TOGGLE_STATUS_BAR: MenuEntry = MenuEntry {
    label: "Modules: Status bar",
    command: MenuCommand::ToggleStatusBar,
    shortcut: "Ctrl+Alt+S",
};

pub(in crate::menu) const TOGGLE_SIDEBAR: MenuEntry = MenuEntry {
    label: "Modules: Sidebar",
    command: MenuCommand::ToggleSidebar,
    shortcut: "Ctrl+Alt+B",
};

pub(in crate::menu) const TOGGLE_FULLSCREEN: MenuEntry = MenuEntry {
    label: "Toggle Fullscreen",
    command: MenuCommand::ToggleFullscreen,
    shortcut: "F11",
};

pub(in crate::menu) const QUIT: MenuEntry = MenuEntry {
    label: "Quit",
    command: MenuCommand::Quit,
    shortcut: "Ctrl+Shift+Q",
};
