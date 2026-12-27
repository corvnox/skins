// SPDX-License-Identifier: GPL-3.0-or-later

//! Owned, data-driven custom skin definitions with typed validation errors.

mod error;
mod limits;
mod model;
mod validate;

pub use error::SkinValidationError;
pub use limits::{
    MAX_LOGICAL_DIMENSION, MAX_MENU_LABEL_LEN, MAX_MENU_LABELS, MAX_REGISTRY_SKINS,
    MAX_SKIN_LABEL_LEN, MAX_SKIN_NAME_LEN, MAX_TITLE_SCALE,
};
pub use model::{CustomSkinProfile, SkinDefinition};
