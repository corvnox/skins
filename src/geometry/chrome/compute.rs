// SPDX-License-Identifier: GPL-3.0-or-later

//! Chrome dimension computation shared by built-in and custom skins.

use crate::modules::{ModuleId, ModuleSet};
use crate::scale::{normalize_scale, scaled_px};
use crate::skin::{SkinId, profile};

use super::model::{ChromeLayout, MENU_BAR_HEIGHT, SIDEBAR_WIDTH, STATUS_BAR_HEIGHT};

/// Computes the physical chrome dimensions for `skin` and attached modules.
///
/// `scale` is the DPI factor; non-finite or non-positive values fall back to
/// `1.0`. Logical pixel values are scaled and rounded to the nearest pixel and
/// saturate at the `u32` bounds. The titlebar height comes from `skin` and is
/// only present when `titlebar_mode_custom` is true and the titlebar module is
/// attached; when present it is at least one pixel. The tab bar uses
/// `tab_bar_height_config` as its logical height. Menu bar, status bar and
/// sidebar use [`MENU_BAR_HEIGHT`], [`STATUS_BAR_HEIGHT`] and
/// [`SIDEBAR_WIDTH`] respectively when their modules are attached.
#[must_use]
pub fn chrome_layout(
    skin: SkinId,
    modules: ModuleSet,
    titlebar_mode_custom: bool,
    tab_bar_height_config: u32,
    scale: f64,
) -> ChromeLayout {
    chrome_layout_with_height(
        profile(skin).titlebar.height,
        modules,
        titlebar_mode_custom,
        tab_bar_height_config,
        scale,
    )
}

/// Computes chrome dimensions from a logical titlebar height.
///
/// This is the shared bridge for custom [`crate::SkinDefinition`] values: pass
/// `definition.titlebar.height` and the same module, mode, tab-height and
/// scale arguments as [`chrome_layout`]. All scale, rounding, saturation and
/// module-detachment rules are identical to [`chrome_layout`].
#[must_use]
pub fn chrome_layout_with_height(
    titlebar_height_logical: u32,
    modules: ModuleSet,
    titlebar_mode_custom: bool,
    tab_bar_height_config: u32,
    scale: f64,
) -> ChromeLayout {
    let factor = normalize_scale(scale);
    let titlebar_height = if titlebar_mode_custom && modules.contains(ModuleId::Titlebar) {
        scaled_px(titlebar_height_logical, factor).max(1)
    } else {
        0
    };
    let tab_bar_height = if modules.contains(ModuleId::TabBar) {
        scaled_px(tab_bar_height_config, factor)
    } else {
        0
    };
    let menu_bar_height = if modules.contains(ModuleId::MenuBar) {
        scaled_px(MENU_BAR_HEIGHT, factor)
    } else {
        0
    };
    let status_bar_height = if modules.contains(ModuleId::StatusBar) {
        scaled_px(STATUS_BAR_HEIGHT, factor)
    } else {
        0
    };
    let sidebar_width = if modules.contains(ModuleId::Sidebar) {
        scaled_px(SIDEBAR_WIDTH, factor)
    } else {
        0
    };
    ChromeLayout {
        titlebar_height,
        tab_bar_height,
        menu_bar_height,
        status_bar_height,
        sidebar_width,
    }
}
