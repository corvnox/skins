// SPDX-License-Identifier: GPL-3.0-or-later

//! Default chrome layout geometry for the kitty skin.

use corvnox_skins::{ChromeLayout, ModuleId, ModuleSet, SkinId, chrome_layout, default_modules};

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
