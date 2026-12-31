// SPDX-License-Identifier: GPL-3.0-or-later

//! Unknown-name behavior for registry lookups.

use corvnox_skins::{ModuleSet, SkinRegistry};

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
