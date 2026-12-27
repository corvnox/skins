// SPDX-License-Identifier: GPL-3.0-or-later

//! Built-in skins preserved through registry-backed lookups.

use corvnox_skins::{
    SkinId, SkinRegistry, chrome_layout, default_modules, layout_tabs, menu_entries, profile,
    titlebar_buttons,
};

#[test]
fn builtins_are_preserved_through_registry_lookups() {
    let registry = SkinRegistry::builtin();
    for id in SkinId::ALL {
        let name = id.as_str();
        let stored = registry.get(name).expect("builtin present");
        let builtin = profile(id);
        assert_eq!(stored.name, name);
        assert_eq!(stored.label, builtin.label);
        assert_eq!(stored.titlebar, builtin.titlebar);
        assert_eq!(stored.tabs, builtin.tabs);
        assert_eq!(stored.spacing, builtin.spacing);
        assert_eq!(stored.menu_enabled, builtin.menu_enabled);
        assert_eq!(stored.status_enabled, builtin.status_enabled);
        assert_eq!(stored.sidebar_enabled, builtin.sidebar_enabled);
        let labels: Vec<&str> = stored.menu_labels.iter().map(String::as_str).collect();
        assert_eq!(labels, builtin.menu_labels);

        let modules = default_modules(id);
        assert_eq!(registry.default_modules(name), Some(modules));
        assert_eq!(
            registry.chrome_layout(name, modules, true, 28, 1.5),
            Some(chrome_layout(id, modules, true, 28, 1.5))
        );
        assert_eq!(
            registry.titlebar_buttons(name, 800, builtin.titlebar.height, 1.0),
            Some(titlebar_buttons(
                800,
                builtin.titlebar.height,
                builtin.titlebar.controls,
                1.0
            ))
        );
        assert_eq!(
            registry.layout_tabs(name, 800, 3, 1, 30, 1.0),
            Some(layout_tabs(800, 3, 1, &builtin.tabs, 30, 1.0))
        );
        assert_eq!(registry.menu_entries(name), Some(menu_entries(id)));
    }
}
