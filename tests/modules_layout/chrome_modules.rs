// SPDX-License-Identifier: GPL-3.0-or-later

//! Module detachment and titlebar visibility effects on chrome layout.

use corvnox_skins::{ModuleId, ModuleSet, SkinId, chrome_layout};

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
