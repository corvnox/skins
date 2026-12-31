// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab and pane menu entry definitions.

use super::super::command::MenuCommand;
use super::model::MenuEntry;

pub(in crate::menu) const NEW_TAB: MenuEntry = MenuEntry {
    label: "New Tab",
    command: MenuCommand::NewTab,
    shortcut: "Ctrl+Shift+T",
};

pub(in crate::menu) const CLOSE_TAB: MenuEntry = MenuEntry {
    label: "Close Tab",
    command: MenuCommand::CloseTab,
    shortcut: "Ctrl+Shift+W",
};

pub(in crate::menu) const NEXT_TAB: MenuEntry = MenuEntry {
    label: "Next Tab",
    command: MenuCommand::NextTab,
    shortcut: "Ctrl+Tab",
};

pub(in crate::menu) const PREVIOUS_TAB: MenuEntry = MenuEntry {
    label: "Previous Tab",
    command: MenuCommand::PreviousTab,
    shortcut: "Ctrl+Shift+Tab",
};

pub(in crate::menu) const SPLIT_VERTICAL: MenuEntry = MenuEntry {
    label: "Split Vertically",
    command: MenuCommand::SplitVertical,
    shortcut: "Ctrl+Shift+D",
};

pub(in crate::menu) const SPLIT_HORIZONTAL: MenuEntry = MenuEntry {
    label: "Split Horizontally",
    command: MenuCommand::SplitHorizontal,
    shortcut: "Ctrl+Shift+E",
};

pub(in crate::menu) const CLOSE_PANE: MenuEntry = MenuEntry {
    label: "Close Pane",
    command: MenuCommand::ClosePane,
    shortcut: "Ctrl+Shift+X",
};
