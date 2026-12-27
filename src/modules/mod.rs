// SPDX-License-Identifier: GPL-3.0-or-later

//! Attachable and detachable terminal UI modules.

mod defaults;
mod id;
mod set;

pub use defaults::{default_modules, default_modules_from_flags};
pub use id::ModuleId;
pub use set::{ModuleIter, ModuleSet};
