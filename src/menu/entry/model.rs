// SPDX-License-Identifier: GPL-3.0-or-later

//! Menu entry structure shared by all menu catalogues.

use super::super::command::MenuCommand;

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
