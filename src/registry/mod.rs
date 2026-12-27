// SPDX-License-Identifier: GPL-3.0-or-later

//! Registry holding built-in and custom skin definitions.

mod error;
mod lookup;
mod store;

pub use error::RegistryError;
pub use store::SkinRegistry;
