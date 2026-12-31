// SPDX-License-Identifier: GPL-3.0-or-later

//! Default module sets derived from profile flags.

use corvnox_skins::{ModuleId, ModuleSet, SkinId, default_modules, profile};

#[test]
fn default_modules_follow_profile_flags() {
    let kitty = default_modules(SkinId::Kitty);
    assert_eq!(
        kitty,
        ModuleSet::EMPTY
            .with(ModuleId::Titlebar)
            .with(ModuleId::TabBar)
    );
    assert_eq!(kitty.count(), 2);
    assert!(!kitty.contains(ModuleId::MenuBar));
    assert!(!kitty.contains(ModuleId::StatusBar));
    assert!(!kitty.contains(ModuleId::Sidebar));

    let mac = default_modules(SkinId::MacOsTerminal);
    assert_eq!(mac.count(), 3);
    assert!(mac.contains(ModuleId::Titlebar));
    assert!(mac.contains(ModuleId::TabBar));
    assert!(mac.contains(ModuleId::MenuBar));
    assert!(!mac.contains(ModuleId::StatusBar));
    assert!(!mac.contains(ModuleId::Sidebar));

    for id in [SkinId::Iterm2, SkinId::PowerShell] {
        let set = default_modules(id);
        assert_eq!(set.count(), 4, "{id}");
        assert!(set.contains(ModuleId::Titlebar));
        assert!(set.contains(ModuleId::TabBar));
        assert!(set.contains(ModuleId::MenuBar));
        assert!(set.contains(ModuleId::StatusBar));
        assert!(!set.contains(ModuleId::Sidebar));
    }

    for id in SkinId::ALL {
        let p = profile(id);
        let set = default_modules(id);
        assert!(set.contains(ModuleId::Titlebar));
        assert!(set.contains(ModuleId::TabBar));
        assert_eq!(set.contains(ModuleId::MenuBar), p.menu_enabled);
        assert_eq!(set.contains(ModuleId::StatusBar), p.status_enabled);
        assert_eq!(set.contains(ModuleId::Sidebar), p.sidebar_enabled);
    }
}
