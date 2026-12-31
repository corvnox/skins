// SPDX-License-Identifier: GPL-3.0-or-later

//! Chrome bar heights and profile-specific titlebar heights.

use corvnox_skins::{
    ChromeLayout, MENU_BAR_HEIGHT, ModuleSet, SIDEBAR_WIDTH, STATUS_BAR_HEIGHT, SkinId,
    chrome_layout, default_modules,
};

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
