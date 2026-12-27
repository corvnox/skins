// SPDX-License-Identifier: GPL-3.0-or-later

//! Hard limits enforced when validating custom skin definitions.

/// Maximum length in bytes of a custom skin name.
pub const MAX_SKIN_NAME_LEN: usize = 64;

/// Maximum length in bytes of a custom skin label.
pub const MAX_SKIN_LABEL_LEN: usize = 80;

/// Maximum number of menu headings a custom skin may declare.
pub const MAX_MENU_LABELS: usize = 32;

/// Maximum length in bytes of a single menu heading.
pub const MAX_MENU_LABEL_LEN: usize = 48;

/// Maximum logical pixel value accepted for geometry fields.
pub const MAX_LOGICAL_DIMENSION: u32 = 4096;

/// Maximum title text scale accepted for a custom skin.
pub const MAX_TITLE_SCALE: u32 = 16;

/// Maximum number of skins held by a registry, including built-ins.
pub const MAX_REGISTRY_SKINS: usize = 64;
