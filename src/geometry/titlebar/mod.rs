// SPDX-License-Identifier: GPL-3.0-or-later

//! Titlebar controls, drag region and title text geometry.

mod buttons;
mod regions;

pub use buttons::{TitlebarButton, button_rects, titlebar_buttons};
pub use regions::{titlebar_drag_rect, titlebar_title_rect};
