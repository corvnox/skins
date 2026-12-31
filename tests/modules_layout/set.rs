// SPDX-License-Identifier: GPL-3.0-or-later

//! Module identifier names, order and set operations.

use corvnox_skins::{ModuleId, ModuleSet};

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
