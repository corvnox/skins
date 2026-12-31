// SPDX-License-Identifier: GPL-3.0-or-later

//! Registry-backed layout, menu and profile lookups for custom skins.

use corvnox_skins::{
    MenuCommand, ModuleId, ModuleSet, SkinRegistry, chrome_layout_with_height,
    default_modules_from_flags, layout_tabs, titlebar_buttons,
};

use super::definition::custom_definition;

#[test]
fn registering_custom_skin_enables_layout_menu_and_profile_lookups() {
    let definition = custom_definition();
    let mut registry = SkinRegistry::builtin();
    assert_eq!(registry.len(), 4);
    assert!(!registry.contains("neo"));
    registry
        .register(definition.clone())
        .expect("valid custom skin");

    assert_eq!(registry.len(), 5);
    assert!(registry.contains("neo"));
    let stored = registry.get("neo").expect("registered skin");
    assert_eq!(stored, &definition);
    assert_eq!(registry.profile("neo"), Some(&definition));

    let modules = registry
        .default_modules("neo")
        .expect("custom default modules");
    assert_eq!(modules, default_modules_from_flags(false, false, true));
    assert_eq!(
        modules,
        ModuleSet::EMPTY
            .with(ModuleId::Titlebar)
            .with(ModuleId::TabBar)
            .with(ModuleId::Sidebar)
    );
    assert_eq!(modules.count(), 3);

    let layout = registry
        .chrome_layout("neo", ModuleSet::ALL, true, 30, 1.0)
        .expect("custom chrome layout");
    assert_eq!(
        layout,
        chrome_layout_with_height(definition.titlebar.height, ModuleSet::ALL, true, 30, 1.0)
    );
    assert_eq!(layout.titlebar_height, 44);
    assert_eq!(layout.tab_bar_height, 30);
    assert_eq!(layout.menu_bar_height, 24);
    assert_eq!(layout.status_bar_height, 22);
    assert_eq!(layout.sidebar_width, 200);

    let double = registry
        .chrome_layout("neo", ModuleSet::ALL, true, 30, 2.0)
        .expect("scaled layout");
    assert_eq!(double.titlebar_height, 88);
    assert_eq!(double.tab_bar_height, 60);

    let buttons = registry
        .titlebar_buttons("neo", 800, 44, 1.0)
        .expect("custom buttons");
    assert_eq!(
        buttons,
        titlebar_buttons(800, 44, definition.titlebar.controls, 1.0)
    );

    let tabs = registry
        .layout_tabs("neo", 800, 3, 0, 44, 1.0)
        .expect("custom tab layout");
    assert_eq!(tabs, layout_tabs(800, 3, 0, &definition.tabs, 44, 1.0));
    assert_eq!(tabs.len(), 3);
    assert_eq!(tabs[0].width, 200);

    let menu = registry.menu_entries("neo").expect("custom menu");
    assert_eq!(menu.len(), MenuCommand::ALL.len());
    for (entry, command) in menu.iter().zip(MenuCommand::ALL) {
        assert_eq!(entry.command, command);
        assert!(!entry.label.is_empty());
        assert!(!entry.shortcut.is_empty());
    }
}
