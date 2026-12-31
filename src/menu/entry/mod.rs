// SPDX-License-Identifier: GPL-3.0-or-later

//! Menu entry type and the static entry catalogue.

mod actions;
mod interface;
mod model;
mod tabs;

pub(super) use actions::{COPY, OPEN_SETTINGS, PASTE, TOGGLE_PALETTE};
pub(super) use interface::{
    NEXT_SKIN, PREVIOUS_SKIN, QUIT, TOGGLE_FULLSCREEN, TOGGLE_MENU_BAR, TOGGLE_SIDEBAR,
    TOGGLE_STATUS_BAR, TOGGLE_TAB_BAR,
};
pub use model::MenuEntry;
pub(super) use tabs::{
    CLOSE_PANE, CLOSE_TAB, NEW_TAB, NEXT_TAB, PREVIOUS_TAB, SPLIT_HORIZONTAL, SPLIT_VERTICAL,
};
