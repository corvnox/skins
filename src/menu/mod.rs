// SPDX-License-Identifier: GPL-3.0-or-later

//! Flat actionable menu model rendered by the host as menu buttons.

mod command;
mod entry;
mod order;

pub use command::MenuCommand;
pub use entry::MenuEntry;
pub(crate) use order::default_menu_entries;
pub use order::menu_entries;
