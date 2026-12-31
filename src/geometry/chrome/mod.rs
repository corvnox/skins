// SPDX-License-Identifier: GPL-3.0-or-later

//! Chrome bar heights shared by built-in and custom skins.

mod compute;
mod model;

pub use compute::{chrome_layout, chrome_layout_with_height};
pub use model::{ChromeLayout, MENU_BAR_HEIGHT, SIDEBAR_WIDTH, STATUS_BAR_HEIGHT};
