// SPDX-License-Identifier: GPL-3.0-or-later

//! Built-in profile data split by skin; `mod.rs` wiring only.

mod iterm2;
mod kitty;
mod labels;
mod macos;
mod powershell;

pub(super) use iterm2::PROFILE as ITERM2_PROFILE;
pub(super) use kitty::PROFILE as KITTY_PROFILE;
pub(super) use macos::PROFILE as MACOS_TERMINAL_PROFILE;
pub(super) use powershell::PROFILE as POWERSHELL_PROFILE;
