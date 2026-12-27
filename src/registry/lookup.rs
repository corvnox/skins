// SPDX-License-Identifier: GPL-3.0-or-later

//! Layout, module and menu lookups shared by built-in and custom skins.

use alloc::vec::Vec;

use crate::geometry::{
    ChromeLayout, Rect, TabSlot, chrome_layout_with_height, layout_tabs, titlebar_buttons,
};
use crate::menu::{MenuEntry, default_menu_entries, menu_entries as builtin_menu_entries};
use crate::modules::{ModuleSet, default_modules_from_flags};
use crate::registry::SkinRegistry;

impl SkinRegistry {
    /// Returns the default module set for `name`, or `None` if unknown.
    #[must_use]
    pub fn default_modules(&self, name: &str) -> Option<ModuleSet> {
        let definition = self.get(name)?;
        Some(default_modules_from_flags(
            definition.menu_enabled,
            definition.status_enabled,
            definition.sidebar_enabled,
        ))
    }

    /// Computes chrome layout for `name` using the shared geometry rules.
    #[must_use]
    pub fn chrome_layout(
        &self,
        name: &str,
        modules: ModuleSet,
        titlebar_mode_custom: bool,
        tab_bar_height_config: u32,
        scale: f64,
    ) -> Option<ChromeLayout> {
        let definition = self.get(name)?;
        Some(chrome_layout_with_height(
            definition.titlebar.height,
            modules,
            titlebar_mode_custom,
            tab_bar_height_config,
            scale,
        ))
    }

    /// Computes the three titlebar button rectangles for `name`.
    #[must_use]
    pub fn titlebar_buttons(
        &self,
        name: &str,
        window_width: u32,
        bar_height: u32,
        scale: f64,
    ) -> Option<[Rect; 3]> {
        let definition = self.get(name)?;
        Some(titlebar_buttons(
            window_width,
            bar_height,
            definition.titlebar.controls,
            scale,
        ))
    }

    /// Lays out `count` tab slots for `name` using its tab spec.
    #[must_use]
    pub fn layout_tabs(
        &self,
        name: &str,
        window_width: u32,
        count: usize,
        active: usize,
        height: u32,
        scale: f64,
    ) -> Option<Vec<TabSlot>> {
        let definition = self.get(name)?;
        Some(layout_tabs(
            window_width,
            count,
            active,
            &definition.tabs,
            height,
            scale,
        ))
    }

    /// Returns the flat menu entries for `name`, or `None` if unknown.
    ///
    /// Built-in skins keep their skin-specific ordering; custom skins use the
    /// canonical [`crate::MenuCommand::ALL`] order.
    #[must_use]
    pub fn menu_entries(&self, name: &str) -> Option<&'static [MenuEntry]> {
        let entry = self.entry(name)?;
        Some(match entry.builtin {
            Some(id) => builtin_menu_entries(id),
            None => default_menu_entries(),
        })
    }
}
