// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded deterministic storage for built-in and custom skins.

use alloc::vec::Vec;

use crate::definition::{MAX_REGISTRY_SKINS, SkinDefinition};
use crate::registry::error::RegistryError;
use crate::skin::SkinId;

/// One registry entry; `builtin` preserves built-in menu ordering.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RegistryEntry {
    pub(super) builtin: Option<SkinId>,
    pub(super) definition: SkinDefinition,
}

/// Bounded collection of built-in and registered custom skins.
///
/// `builtin()` starts with the four built-ins in [`SkinId::ALL`] order.
/// Registrations are appended in call order, so [`SkinRegistry::list`] is
/// deterministic: built-ins first, then custom skins in registration order.
/// Duplicate names (including built-in names) are rejected with
/// [`RegistryError::DuplicateName`]; there is no implicit override. To replace
/// a custom skin, build a fresh registry or choose a new name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkinRegistry {
    entries: Vec<RegistryEntry>,
}

impl Default for SkinRegistry {
    fn default() -> Self {
        Self::builtin()
    }
}

impl SkinRegistry {
    /// Creates a registry seeded with the four built-in skins.
    #[must_use]
    pub fn builtin() -> Self {
        let entries = SkinId::ALL
            .iter()
            .map(|&id| RegistryEntry {
                builtin: Some(id),
                definition: SkinDefinition::from(id),
            })
            .collect();
        Self { entries }
    }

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

    /// Returns the stored definition for exact `name`, if present.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&SkinDefinition> {
        self.entry(name).map(|entry| &entry.definition)
    }

    /// Returns a profile lookup view for `name`, if present.
    ///
    /// For built-ins the returned owned definition mirrors [`crate::profile`];
    /// for custom skins it is the registered definition.
    #[must_use]
    pub fn profile(&self, name: &str) -> Option<&SkinDefinition> {
        self.get(name)
    }

    /// Lists all skins in deterministic order: built-ins then custom skins.
    #[must_use]
    pub fn list(&self) -> Vec<&SkinDefinition> {
        self.entries.iter().map(|entry| &entry.definition).collect()
    }

    /// Whether a skin with exact `name` is registered.
    #[must_use]
    pub fn contains(&self, name: &str) -> bool {
        self.entry(name).is_some()
    }

    /// Number of skins currently in the registry.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the registry is empty (never true for [`SkinRegistry::builtin`]).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub(super) fn entry(&self, name: &str) -> Option<&RegistryEntry> {
        self.entries
            .iter()
            .find(|entry| entry.definition.name == name)
    }
}
