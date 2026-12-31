// SPDX-License-Identifier: GPL-3.0-or-later

//! Registry entry pairing a stored definition with its built-in identity.

use crate::definition::SkinDefinition;
use crate::skin::SkinId;

/// One registry entry; `builtin` preserves built-in menu ordering.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::registry) struct RegistryEntry {
    pub(in crate::registry) builtin: Option<SkinId>,
    pub(in crate::registry) definition: SkinDefinition,
}
