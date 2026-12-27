// SPDX-License-Identifier: GPL-3.0-or-later

//! Style enums shared by built-in and custom skins, with string parsing and
//! display.
//!
//! Canonical strings are lowercase kebab-case. Parsing trims ASCII whitespace
//! and accepts documented aliases case-insensitively; display always emits the
//! canonical form so configuration round-trips are stable.

mod controls;
mod error;
mod tabs;

pub use controls::{ControlSide, ControlStyle};
pub use error::ParseStyleError;
pub use tabs::{AccentPosition, TabStyle};
