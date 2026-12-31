// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-skin menu orderings and the canonical custom-skin ordering.

mod default;
mod iterm2;
mod kitty;
mod lookup;
mod powershell;

pub(crate) use lookup::default_menu_entries;
pub use lookup::menu_entries;
