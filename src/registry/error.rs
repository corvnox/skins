// SPDX-License-Identifier: GPL-3.0-or-later

//! Typed errors returned by skin registration.

use alloc::string::String;
use core::fmt;

use crate::definition::SkinValidationError;

/// Error returned when registering a custom skin fails.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryError {
    /// The definition failed structural or bound validation.
    Invalid(SkinValidationError),
    /// A skin with the same name already exists (built-in or custom).
    DuplicateName {
        /// Rejected skin name.
        name: String,
    },
    /// The registry already holds the maximum number of skins.
    CapacityReached {
        /// Maximum number of skins including built-ins.
        max: usize,
    },
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(error) => write!(f, "invalid skin definition: {error}"),
            Self::DuplicateName { name } => {
                write!(f, "skin name already registered: {name}")
            }
            Self::CapacityReached { max } => {
                write!(f, "skin registry capacity reached (maximum {max})")
            }
        }
    }
}

impl core::error::Error for RegistryError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Invalid(error) => Some(error),
            Self::DuplicateName { .. } | Self::CapacityReached { .. } => None,
        }
    }
}

impl From<SkinValidationError> for RegistryError {
    fn from(error: SkinValidationError) -> Self {
        Self::Invalid(error)
    }
}
