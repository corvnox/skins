// SPDX-License-Identifier: GPL-3.0-or-later

//! Custom skin registration and registry-backed layout, menu and profile lookups.

use corvnox_skins::{
    CustomSkinProfile, MenuCommand, ModuleId, ModuleSet, SkinDefinition, SkinId, SkinRegistry,
    chrome_layout_with_height, default_modules_from_flags, layout_tabs, profile, titlebar_buttons,
};

fn custom_definition() -> SkinDefinition {
    let mut definition = SkinDefinition::from(SkinId::Iterm2);
    definition.name = String::from("neo");
    definition.label = String::from("Neo");
    definition.titlebar.height = 44;
    definition.tabs.min_width = 100;
    definition.tabs.max_width = 200;
    definition.tabs.tab_gap = 5;
    definition.menu_enabled = false;
    definition.status_enabled = false;
    definition.sidebar_enabled = true;
    definition.menu_labels = vec![
        String::from("File"),
        String::from("Edit"),
        String::from("View"),
        String::from("Help"),
    ];
    definition
}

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

#[test]
fn unknown_names_return_none_for_registry_lookups() {
    let registry = SkinRegistry::builtin();
    assert!(registry.get("missing").is_none());
    assert!(registry.profile("missing").is_none());
    assert!(registry.default_modules("missing").is_none());
    assert!(
        registry
            .chrome_layout("missing", ModuleSet::ALL, true, 28, 1.0)
            .is_none()
    );
    assert!(registry.titlebar_buttons("missing", 800, 32, 1.0).is_none());
    assert!(
        registry
            .layout_tabs("missing", 800, 2, 0, 30, 1.0)
            .is_none()
    );
    assert!(registry.menu_entries("missing").is_none());
    assert!(
        registry.get("Kitty").is_none(),
        "lookup is exact and case-sensitive"
    );
}

#[test]
fn list_is_deterministic_and_keeps_builtins_first() {
    let mut registry = SkinRegistry::builtin();
    let names = |registry: &SkinRegistry| -> Vec<String> {
        registry
            .list()
            .iter()
            .map(|definition| definition.name.clone())
            .collect()
    };
    assert_eq!(
        names(&registry),
        vec![
            String::from("macos-terminal"),
            String::from("iterm2"),
            String::from("kitty"),
            String::from("powershell"),
        ]
    );
    assert_eq!(registry, SkinRegistry::default());

    let mut zeta = custom_definition();
    zeta.name = String::from("zeta");
    let mut alpha = custom_definition();
    alpha.name = String::from("alpha");
    registry.register(zeta).expect("zeta");
    registry.register(alpha).expect("alpha");

    let first = names(&registry);
    assert_eq!(
        first,
        vec![
            String::from("macos-terminal"),
            String::from("iterm2"),
            String::from("kitty"),
            String::from("powershell"),
            String::from("zeta"),
            String::from("alpha"),
        ]
    );
    assert_eq!(names(&registry), first);
}

#[test]
fn definition_bridges_convert_builtins_to_owned_profiles() {
    for id in SkinId::ALL {
        let from_id: CustomSkinProfile = SkinDefinition::from(id);
        let from_profile = SkinDefinition::from(profile(id));
        assert_eq!(from_id, from_profile);
        assert_eq!(from_id.validate(), Ok(()));
    }
}
