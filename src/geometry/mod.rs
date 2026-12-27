// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure rectangle geometry for the titlebar, window controls and tab strip.

mod chrome;
mod rect;
mod tabs;
mod titlebar;

pub use chrome::{
    ChromeLayout, MENU_BAR_HEIGHT, SIDEBAR_WIDTH, STATUS_BAR_HEIGHT, chrome_layout,
    chrome_layout_with_height,
};
pub use rect::Rect;
pub use tabs::{TabSlot, layout_tabs};
pub use titlebar::{
    TitlebarButton, button_rects, titlebar_buttons, titlebar_drag_rect, titlebar_title_rect,
};
