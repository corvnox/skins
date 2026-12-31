// SPDX-License-Identifier: GPL-3.0-or-later

//! Titlebar window-control buttons and their clamped layout.

mod api;
mod button;
mod layout;

pub use api::{button_rects, titlebar_buttons};
pub use button::TitlebarButton;
pub(in crate::geometry::titlebar) use layout::button_layout;
