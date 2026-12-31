// SPDX-License-Identifier: GPL-3.0-or-later

//! Module identifier names and canonical order.

use corvnox_skins::ModuleId;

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
