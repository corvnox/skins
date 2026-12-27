// SPDX-License-Identifier: GPL-3.0-or-later

//! Registry duplicate rejection, built-in preservation and bounded capacity.

use corvnox_skins::{
    MAX_REGISTRY_SKINS, RegistryError, SkinDefinition, SkinId, SkinRegistry, profile,
};

fn custom() -> SkinDefinition {
    let mut definition = SkinDefinition::from(SkinId::Kitty);
    definition.name = String::from("custom");
    definition
}

#[test]
fn registry_rejects_duplicates_without_overriding_builtins() {
    let mut registry = SkinRegistry::builtin();
    let builtin = registry.get("kitty").expect("builtin").clone();
    assert_eq!(
        registry.register(builtin),
        Err(RegistryError::DuplicateName {
            name: String::from("kitty"),
        })
    );
    assert_eq!(
        registry.get("kitty"),
        Some(&SkinDefinition::from(SkinId::Kitty))
    );

    let custom = custom();
    registry.register(custom.clone()).expect("first custom");
    assert_eq!(
        registry.register(custom),
        Err(RegistryError::DuplicateName {
            name: String::from("custom"),
        })
    );
    assert_eq!(registry.len(), 5);
    assert_eq!(
        registry.list()[0].name,
        profile(SkinId::MacOsTerminal).id.as_str()
    );
}

#[test]
fn registry_enforces_bounded_capacity() {
    let mut registry = SkinRegistry::builtin();
    for index in 4..MAX_REGISTRY_SKINS {
        let mut definition = custom();
        definition.name = format!("custom-{index}");
        registry.register(definition).expect("within capacity");
    }
    assert_eq!(registry.len(), MAX_REGISTRY_SKINS);

    let mut overflow = custom();
    overflow.name = String::from("overflow");
    assert_eq!(
        registry.register(overflow),
        Err(RegistryError::CapacityReached {
            max: MAX_REGISTRY_SKINS,
        })
    );
    assert_eq!(registry.len(), MAX_REGISTRY_SKINS);
    assert!(!registry.contains("overflow"));
}
