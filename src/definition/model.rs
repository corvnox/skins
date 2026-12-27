// SPDX-License-Identifier: GPL-3.0-or-later

//! Owned custom skin definition and bridges from built-in profiles.

use alloc::string::String;
use alloc::vec::Vec;

use crate::definition::error::SkinValidationError;
use crate::definition::validate::validate;
use crate::skin::{SkinId, SkinProfile, SpacingSpec, TabSpec, TitlebarSpec, profile};

/// Owned, data-driven description of a custom terminal UI skin.
///
/// Unlike the static built-in [`SkinProfile`], every text field is owned so
/// definitions can be loaded from user configuration. Construct the value,
/// call [`SkinDefinition::validate`], then register it in a
/// [`crate::SkinRegistry`]. The registry validates again and rejects duplicate
/// names.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SkinDefinition {
    /// Stable lowercase machine name (`[a-z0-9_-]`, alphanumeric ends).
    pub name: String,
    /// Human readable label shown in menus and settings.
    pub label: String,
    /// Titlebar geometry, controls and title presentation.
    pub titlebar: TitlebarSpec,
    /// Tab strip geometry and decoration.
    pub tabs: TabSpec,
    /// Pane spacing and border metrics.
    pub spacing: SpacingSpec,
    /// Whether the menu bar module is enabled by default.
    pub menu_enabled: bool,
    /// Whether the status bar module is enabled by default.
    pub status_enabled: bool,
    /// Whether the sidebar module is enabled by default.
    pub sidebar_enabled: bool,
    /// Top-level menu headings shown by the menu bar for this skin.
    pub menu_labels: Vec<String>,
}

/// Convenience alias for an owned custom skin definition.
pub type CustomSkinProfile = SkinDefinition;

impl SkinDefinition {
    /// Validates this definition and returns a typed error on the first fault.
    ///
    /// Checks name and label length/characters, menu label count and
    /// characters, and geometry bounds and consistency. See
    /// [`crate::SkinValidationError`] for every rule.
    pub fn validate(&self) -> Result<(), SkinValidationError> {
        validate(self)
    }
}

impl From<&SkinProfile> for SkinDefinition {
    fn from(profile: &SkinProfile) -> Self {
        Self {
            name: String::from(profile.id.as_str()),
            label: String::from(profile.label),
            titlebar: profile.titlebar,
            tabs: profile.tabs,
            spacing: profile.spacing,
            menu_enabled: profile.menu_enabled,
            status_enabled: profile.status_enabled,
            sidebar_enabled: profile.sidebar_enabled,
            menu_labels: profile
                .menu_labels
                .iter()
                .map(|label| String::from(*label))
                .collect(),
        }
    }
}

impl From<SkinProfile> for SkinDefinition {
    fn from(profile: SkinProfile) -> Self {
        Self::from(&profile)
    }
}

impl From<SkinId> for SkinDefinition {
    fn from(id: SkinId) -> Self {
        Self::from(profile(id))
    }
}
