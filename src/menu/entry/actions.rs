// SPDX-License-Identifier: GPL-3.0-or-later

//! Clipboard, palette and settings menu entry definitions.

use super::super::command::MenuCommand;
use super::model::MenuEntry;

pub(in crate::menu) const COPY: MenuEntry = MenuEntry {
    label: "Copy",
    command: MenuCommand::Copy,
    shortcut: "Ctrl+Shift+C",
};

pub(in crate::menu) const PASTE: MenuEntry = MenuEntry {
    label: "Paste",
    command: MenuCommand::Paste,
    shortcut: "Ctrl+Shift+V",
};

pub(in crate::menu) const TOGGLE_PALETTE: MenuEntry = MenuEntry {
    label: "Command Palette",
    command: MenuCommand::TogglePalette,
    shortcut: "Ctrl+Shift+P",
};

pub(in crate::menu) const OPEN_SETTINGS: MenuEntry = MenuEntry {
    label: "Open Settings",
    command: MenuCommand::OpenSettings,
    shortcut: "Ctrl+Shift+,",
};
