// SPDX-License-Identifier: GPL-3.0-or-later

//! Skin identifiers, reusable specs and built-in profiles.

mod builtin;
mod id;
mod profile;
mod spec;

pub use id::{ParseSkinError, SkinId};
pub use profile::profile;
pub use spec::{ControlsSpec, SkinProfile, SpacingSpec, TabSpec, TitlebarSpec};
