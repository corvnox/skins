// SPDX-License-Identifier: GPL-3.0-or-later

//! Module identifiers and their stable names.

/// One attachable UI module.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ModuleId {
    /// Client-side titlebar strip with window controls and title.
    Titlebar,
    /// Tab strip listing open tabs.
    TabBar,
    /// Menu bar with actionable commands.
    MenuBar,
    /// Bottom status bar.
    StatusBar,
    /// Side panel.
    Sidebar,
}

impl ModuleId {
    /// Every module in canonical bit order.
    pub const ALL: [ModuleId; 5] = [
        ModuleId::Titlebar,
        ModuleId::TabBar,
        ModuleId::MenuBar,
        ModuleId::StatusBar,
        ModuleId::Sidebar,
    ];

    /// Stable machine identifier for configuration files and command names.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            ModuleId::Titlebar => "titlebar",
            ModuleId::TabBar => "tab-bar",
            ModuleId::MenuBar => "menu-bar",
            ModuleId::StatusBar => "status-bar",
            ModuleId::Sidebar => "sidebar",
        }
    }

    /// Human readable module name for menus and settings.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            ModuleId::Titlebar => "Titlebar",
            ModuleId::TabBar => "Tab bar",
            ModuleId::MenuBar => "Menu bar",
            ModuleId::StatusBar => "Status bar",
            ModuleId::Sidebar => "Sidebar",
        }
    }

    pub(super) const fn mask(self) -> u8 {
        1 << (self as u8)
    }
}
