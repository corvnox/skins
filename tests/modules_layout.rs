// SPDX-License-Identifier: GPL-3.0-or-later

//! Module sets, defaults per skin and DPI-scaled chrome layout.

use corvnox_skins::{
    ChromeLayout, MENU_BAR_HEIGHT, ModuleId, ModuleSet, SIDEBAR_WIDTH, STATUS_BAR_HEIGHT, SkinId,
    chrome_layout, default_modules, profile,
};

#[test]
fn module_ids_have_stable_names_and_order() {
    assert_eq!(
        ModuleId::ALL,
        [
            ModuleId::Titlebar,
            ModuleId::TabBar,
            ModuleId::MenuBar,
            ModuleId::StatusBar,
            ModuleId::Sidebar,
        ]
    );
    let names: Vec<_> = ModuleId::ALL.iter().map(|m| m.as_str()).collect();
    assert_eq!(
        names,
        ["titlebar", "tab-bar", "menu-bar", "status-bar", "sidebar"]
    );
    let labels: Vec<_> = ModuleId::ALL.iter().map(|m| m.label()).collect();
    assert_eq!(
        labels,
        ["Titlebar", "Tab bar", "Menu bar", "Status bar", "Sidebar"]
    );
    for module in ModuleId::ALL {
        assert!(!module.as_str().is_empty());
        assert!(!module.label().is_empty());
    }
}

#[test]
fn module_set_attach_detach_and_toggle_are_idempotent() {
    let mut set = ModuleSet::EMPTY;
    assert!(set.is_empty());
    assert_eq!(set.count(), 0);
    assert_eq!(set, ModuleSet::default());
    assert_eq!(set.iter().collect::<Vec<_>>(), Vec::new());
    assert_eq!(ModuleSet::ALL.count(), 5);
    assert_eq!(ModuleSet::ALL.iter().collect::<Vec<_>>(), ModuleId::ALL);

    for module in ModuleId::ALL {
        assert!(!set.contains(module));
        assert!(set.attach(module), "first attach changes the set");
        assert!(set.contains(module));
        assert!(!set.attach(module), "second attach is a no-op");
        assert!(set.detach(module), "first detach changes the set");
        assert!(!set.contains(module));
        assert!(!set.detach(module), "second detach is a no-op");
        assert!(set.count() <= ModuleId::ALL.len());
    }

    let mut set = ModuleSet::EMPTY
        .with(ModuleId::TabBar)
        .with(ModuleId::Sidebar);
    assert_eq!(set.count(), 2);
    assert_eq!(
        set.iter().collect::<Vec<_>>(),
        vec![ModuleId::TabBar, ModuleId::Sidebar]
    );
    assert!(!set.attach(ModuleId::Sidebar));
    assert!(set.attach(ModuleId::MenuBar));
    assert!(!set.attach(ModuleId::MenuBar));
    assert!(set.detach(ModuleId::Sidebar));
    assert!(!set.detach(ModuleId::Sidebar));

    let mut set = ModuleSet::EMPTY;
    assert!(set.toggle(ModuleId::MenuBar));
    assert!(set.contains(ModuleId::MenuBar));
    assert!(set.toggle(ModuleId::MenuBar));
    assert!(!set.contains(ModuleId::MenuBar));
    assert_eq!(set.count(), 0);

    let paired = ModuleSet::EMPTY
        .with(ModuleId::Titlebar)
        .with(ModuleId::StatusBar);
    assert_eq!(
        paired.iter().collect::<Vec<_>>(),
        vec![ModuleId::Titlebar, ModuleId::StatusBar]
    );
    assert_eq!(
        paired.into_iter().collect::<Vec<_>>(),
        vec![ModuleId::Titlebar, ModuleId::StatusBar]
    );
    assert_eq!(paired.count(), 2);
}

#[test]
fn with_returns_modified_copy_and_original_is_untouched() {
    let original = ModuleSet::EMPTY.with(ModuleId::Titlebar);
    let extended = original.with(ModuleId::TabBar);
    assert!(!original.contains(ModuleId::TabBar));
    assert!(extended.contains(ModuleId::Titlebar));
    assert!(extended.contains(ModuleId::TabBar));
    assert_eq!(original.count(), 1);
    assert_eq!(extended.count(), 2);
}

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

#[test]
fn chrome_layout_kitty_defaults_keep_window_geometry() {
    let modules = default_modules(SkinId::Kitty);
    let layout = chrome_layout(SkinId::Kitty, modules, true, 28, 1.0);
    assert_eq!(
        layout,
        ChromeLayout {
            titlebar_height: 32,
            tab_bar_height: 28,
            menu_bar_height: 0,
            status_bar_height: 0,
            sidebar_width: 0,
        }
    );

    let native = chrome_layout(SkinId::Kitty, modules, false, 28, 1.0);
    assert_eq!(native.titlebar_height, 0);
    assert_eq!(native.tab_bar_height, 28);

    let without_titlebar = {
        let mut set = modules;
        assert!(set.detach(ModuleId::Titlebar));
        chrome_layout(SkinId::Kitty, set, true, 28, 1.0)
    };
    assert_eq!(without_titlebar.titlebar_height, 0);
    assert_eq!(without_titlebar.tab_bar_height, 28);

    let all_modules_custom = chrome_layout(SkinId::Kitty, ModuleSet::ALL, true, 28, 1.0);
    assert_eq!(all_modules_custom.titlebar_height, 32);
}

#[test]
fn chrome_layout_uses_every_module_and_profile_height() {
    let all = chrome_layout(SkinId::Kitty, ModuleSet::ALL, true, 40, 1.0);
    assert_eq!(
        all,
        ChromeLayout {
            titlebar_height: 32,
            tab_bar_height: 40,
            menu_bar_height: MENU_BAR_HEIGHT,
            status_bar_height: STATUS_BAR_HEIGHT,
            sidebar_width: SIDEBAR_WIDTH,
        }
    );
    assert_eq!(MENU_BAR_HEIGHT, 24);
    assert_eq!(STATUS_BAR_HEIGHT, 22);
    assert_eq!(SIDEBAR_WIDTH, 200);

    for (id, height) in [
        (SkinId::MacOsTerminal, 28),
        (SkinId::Iterm2, 30),
        (SkinId::Kitty, 32),
        (SkinId::PowerShell, 32),
    ] {
        let layout = chrome_layout(id, ModuleSet::ALL, true, 30, 1.0);
        assert_eq!(layout.titlebar_height, height, "{id}");
        assert_eq!(layout.tab_bar_height, 30, "{id}");
        assert_eq!(layout.menu_bar_height, 24, "{id}");
        assert_eq!(layout.status_bar_height, 22, "{id}");
        assert_eq!(layout.sidebar_width, 200, "{id}");
    }

    let custom = chrome_layout(
        SkinId::PowerShell,
        default_modules(SkinId::PowerShell),
        true,
        32,
        1.0,
    );
    assert_eq!(
        custom,
        ChromeLayout {
            titlebar_height: 32,
            tab_bar_height: 32,
            menu_bar_height: 24,
            status_bar_height: 22,
            sidebar_width: 0,
        }
    );
}

#[test]
fn chrome_layout_scales_every_field() {
    let double = chrome_layout(SkinId::Kitty, ModuleSet::ALL, true, 28, 2.0);
    assert_eq!(double.titlebar_height, 64);
    assert_eq!(double.tab_bar_height, 56);
    assert_eq!(double.menu_bar_height, 48);
    assert_eq!(double.status_bar_height, 44);
    assert_eq!(double.sidebar_width, 400);

    let fractional = chrome_layout(SkinId::Kitty, ModuleSet::ALL, true, 28, 1.5);
    assert_eq!(fractional.titlebar_height, 48);
    assert_eq!(fractional.tab_bar_height, 42);
    assert_eq!(fractional.menu_bar_height, 36);
    assert_eq!(fractional.status_bar_height, 33);
    assert_eq!(fractional.sidebar_width, 300);

    let mac_double = chrome_layout(SkinId::MacOsTerminal, ModuleSet::ALL, true, 30, 2.0);
    assert_eq!(mac_double.titlebar_height, 56);
    let shell_double = chrome_layout(SkinId::PowerShell, ModuleSet::ALL, true, 30, 2.0);
    assert_eq!(shell_double.titlebar_height, 64);
}

#[test]
fn chrome_layout_zeroes_detached_modules_independently() {
    let base = ModuleSet::ALL;
    let cases = [
        (ModuleId::Titlebar, 0_usize),
        (ModuleId::TabBar, 1),
        (ModuleId::MenuBar, 2),
        (ModuleId::StatusBar, 3),
        (ModuleId::Sidebar, 4),
    ];
    for (module, field) in cases {
        let mut set = base;
        assert!(set.detach(module));
        let layout = chrome_layout(SkinId::PowerShell, set, true, 30, 1.0);
        let values = [
            layout.titlebar_height,
            layout.tab_bar_height,
            layout.menu_bar_height,
            layout.status_bar_height,
            layout.sidebar_width,
        ];
        assert_eq!(values[field], 0, "detached {module:?}");
        for (index, value) in values.iter().enumerate() {
            if index != field {
                assert!(*value > 0, "{module:?} left field {index} zero");
            }
        }
    }

    let zero_tab = chrome_layout(
        SkinId::Kitty,
        ModuleSet::EMPTY.with(ModuleId::TabBar),
        true,
        0,
        1.0,
    );
    assert_eq!(zero_tab.tab_bar_height, 0);
    assert_eq!(zero_tab.titlebar_height, 0);

    let hidden = chrome_layout(SkinId::Kitty, ModuleSet::ALL, false, 28, 1.0);
    assert_eq!(hidden.titlebar_height, 0);
    assert_eq!(hidden.tab_bar_height, 28);
}

#[test]
fn chrome_layout_scale_is_dpi_safe() {
    let baseline = chrome_layout(SkinId::Kitty, ModuleSet::ALL, true, 28, 1.0);
    for scale in [
        0.0,
        -0.0,
        -1.0,
        -100.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        let layout = chrome_layout(SkinId::Kitty, ModuleSet::ALL, true, 28, scale);
        assert_eq!(layout, baseline, "scale {scale}");
    }

    let huge = chrome_layout(SkinId::Kitty, ModuleSet::ALL, true, 28, 1.0e12);
    assert_eq!(huge.titlebar_height, u32::MAX);
    assert_eq!(huge.tab_bar_height, u32::MAX);
    assert_eq!(huge.menu_bar_height, u32::MAX);
    assert_eq!(huge.status_bar_height, u32::MAX);
    assert_eq!(huge.sidebar_width, u32::MAX);

    // Very small positive scales never panic; an attached titlebar stays
    // visible (at least one pixel) while the other bars round to zero.
    let tiny = chrome_layout(SkinId::Kitty, ModuleSet::ALL, true, 28, 0.000_001);
    assert_eq!(tiny.titlebar_height, 1);
    assert_eq!(tiny.tab_bar_height, 0);
    assert_eq!(tiny.menu_bar_height, 0);
    assert_eq!(tiny.status_bar_height, 0);
    assert_eq!(tiny.sidebar_width, 0);
}
