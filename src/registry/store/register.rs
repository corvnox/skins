// SPDX-License-Identifier: GPL-3.0-or-later

//! Validation, duplicate rejection and capacity checks for skin registration.

use crate::definition::{MAX_REGISTRY_SKINS, SkinDefinition};
use crate::registry::error::RegistryError;

use super::entry::RegistryEntry;
use super::model::SkinRegistry;

impl SkinRegistry {
    /// Validates and registers a custom skin definition.
    ///
    /// Validation runs first, then duplicate-name rejection against built-ins
    /// and custom skins, then the [`MAX_REGISTRY_SKINS`] capacity check. On
    /// error the registry is left unchanged.
    pub fn register(&mut self, definition: SkinDefinition) -> Result<(), RegistryError> {
        definition.validate()?;
        if self.entry(&definition.name).is_some() {
            return Err(RegistryError::DuplicateName {
                name: definition.name,
            });
        }
        if self.entries.len() >= MAX_REGISTRY_SKINS {
            return Err(RegistryError::CapacityReached {
                max: MAX_REGISTRY_SKINS,
            });
        }
        self.entries.push(RegistryEntry {
            builtin: None,
            definition,
        });
        Ok(())
    }
}
