// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared validation fixture and registry rejection assertions.

use corvnox_skins::{RegistryError, SkinDefinition, SkinId, SkinRegistry, SkinValidationError};

pub(super) fn valid() -> SkinDefinition {
    let mut definition = SkinDefinition::from(SkinId::Kitty);
    definition.name = String::from("custom");
    definition
}

pub(super) fn assert_invalid(definition: SkinDefinition, expected: SkinValidationError) {
    assert_eq!(definition.validate(), Err(expected));
    let mut registry = SkinRegistry::builtin();
    assert_eq!(
        registry.register(definition),
        Err(RegistryError::Invalid(expected))
    );
    assert_eq!(registry.len(), 4);
}
