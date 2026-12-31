// SPDX-License-Identifier: GPL-3.0-or-later

//! Top-level validation order for owned skin definitions.

use crate::definition::error::SkinValidationError as Error;
use crate::definition::model::SkinDefinition;

use super::geometry::validate_geometry;
use super::text::{validate_label, validate_menu_labels, validate_name};

/// Validates a skin definition against all structural and bound rules.
pub(in crate::definition) fn validate(definition: &SkinDefinition) -> Result<(), Error> {
    validate_name(&definition.name)?;
    validate_label(&definition.label)?;
    validate_menu_labels(&definition.menu_labels)?;
    validate_geometry(definition)?;
    Ok(())
}
