// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded storage value for built-in and custom skins.

use alloc::vec::Vec;

use crate::definition::SkinDefinition;
use crate::skin::SkinId;

use super::entry::RegistryEntry;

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
    pub(super) entries: Vec<RegistryEntry>,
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

    pub(in crate::registry) fn entry(&self, name: &str) -> Option<&RegistryEntry> {
        self.entries
            .iter()
            .find(|entry| entry.definition.name == name)
    }
}
