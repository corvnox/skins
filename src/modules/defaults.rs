// SPDX-License-Identifier: GPL-3.0-or-later

//! Default module sets derived from profile flags.

use crate::modules::{ModuleId, ModuleSet};
use crate::skin::{SkinId, profile};

/// Default module set for explicit menu, status and sidebar flags.
///
/// The titlebar and tab bar are always attached. The menu bar, status bar and
/// sidebar follow the corresponding boolean flags. Custom skin hosts can pass
/// [`crate::SkinDefinition`] flags directly, or use this as a bridging helper.
#[must_use]
pub fn default_modules_from_flags(
    menu_enabled: bool,
    status_enabled: bool,
    sidebar_enabled: bool,
) -> ModuleSet {
    let mut set = ModuleSet::EMPTY
        .with(ModuleId::Titlebar)
        .with(ModuleId::TabBar);
    if menu_enabled {
        set.attach(ModuleId::MenuBar);
    }
    if status_enabled {
        set.attach(ModuleId::StatusBar);
    }
    if sidebar_enabled {
        set.attach(ModuleId::Sidebar);
    }
    set
}

/// Default module set for `skin`.
///
/// The titlebar and tab bar are always attached. The menu bar and status bar
/// follow the profile flags, and the sidebar follows its profile flag (all
/// built-in skins keep it detached by default).
#[must_use]
pub fn default_modules(skin: SkinId) -> ModuleSet {
    let profile = profile(skin);
    default_modules_from_flags(
        profile.menu_enabled,
        profile.status_enabled,
        profile.sidebar_enabled,
    )
}
