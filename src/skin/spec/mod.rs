// SPDX-License-Identifier: GPL-3.0-or-later

//! Reusable geometry, decoration and module-default specs shared by built-in
//! and custom skin definitions.

mod controls;
mod profile;
mod spacing;
mod tabs;
mod titlebar;

pub use controls::ControlsSpec;
pub use profile::SkinProfile;
pub use spacing::SpacingSpec;
pub use tabs::TabSpec;
pub use titlebar::TitlebarSpec;
