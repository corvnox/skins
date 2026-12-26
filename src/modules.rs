// SPDX-License-Identifier: GPL-3.0-or-later

//! Attachable and detachable terminal UI modules.

use crate::skin::{SkinId, profile};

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

    const fn mask(self) -> u8 {
        1 << (self as u8)
    }
}

/// A compact set of attached UI modules.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ModuleSet(u8);

impl ModuleSet {
    /// No modules attached.
    pub const EMPTY: Self = Self(0);

    /// Every module attached.
    pub const ALL: Self = Self(0b1_1111);

    /// Whether `module` is attached.
    #[must_use]
    pub const fn contains(self, module: ModuleId) -> bool {
        self.0 & module.mask() != 0
    }

    /// Attaches `module`; returns `true` when the set changed.
    pub fn attach(&mut self, module: ModuleId) -> bool {
        let previous = self.0;
        self.0 |= module.mask();
        self.0 != previous
    }

    /// Detaches `module`; returns `true` when the set changed.
    pub fn detach(&mut self, module: ModuleId) -> bool {
        let previous = self.0;
        self.0 &= !module.mask();
        self.0 != previous
    }

    /// Flips `module`; returns `true` when the set changed.
    pub fn toggle(&mut self, module: ModuleId) -> bool {
        let previous = self.0;
        self.0 ^= module.mask();
        self.0 != previous
    }

    /// Returns a copy of the set with `module` attached.
    #[must_use]
    pub fn with(mut self, module: ModuleId) -> Self {
        self.attach(module);
        self
    }

    /// Iterates over attached modules in [`ModuleId::ALL`] order.
    pub fn iter(self) -> impl Iterator<Item = ModuleId> {
        self.into_iter()
    }

    /// Number of attached modules.
    #[must_use]
    pub fn count(self) -> usize {
        self.0.count_ones() as usize
    }

    /// Whether no module is attached.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// Iterator over the attached modules of a [`ModuleSet`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ModuleIter {
    bits: u8,
    index: usize,
}

impl Iterator for ModuleIter {
    type Item = ModuleId;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(&module) = ModuleId::ALL.get(self.index) {
            self.index += 1;
            if self.bits & module.mask() != 0 {
                return Some(module);
            }
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = ModuleId::ALL[self.index..]
            .iter()
            .filter(|module| self.bits & module.mask() != 0)
            .count();
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for ModuleIter {}

impl IntoIterator for ModuleSet {
    type Item = ModuleId;
    type IntoIter = ModuleIter;

    fn into_iter(self) -> Self::IntoIter {
        ModuleIter {
            bits: self.0,
            index: 0,
        }
    }
}

/// Default module set for `skin`.
///
/// The titlebar and tab bar are always attached. The menu bar and status bar
/// follow the profile flags, and the sidebar follows its profile flag (all
/// built-in skins keep it detached by default).
#[must_use]
pub fn default_modules(skin: SkinId) -> ModuleSet {
    let profile = profile(skin);
    let mut set = ModuleSet::EMPTY
        .with(ModuleId::Titlebar)
        .with(ModuleId::TabBar);
    if profile.menu_enabled {
        set.attach(ModuleId::MenuBar);
    }
    if profile.status_enabled {
        set.attach(ModuleId::StatusBar);
    }
    if profile.sidebar_enabled {
        set.attach(ModuleId::Sidebar);
    }
    set
}
