// SPDX-License-Identifier: GPL-3.0-or-later

//! Read-only registry queries and deterministic listing.

use alloc::vec::Vec;

use crate::definition::SkinDefinition;

use super::model::SkinRegistry;

impl SkinRegistry {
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
}
