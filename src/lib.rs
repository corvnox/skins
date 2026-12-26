// SPDX-License-Identifier: GPL-3.0-or-later

//! Interchangeable terminal UI skins and attachable UI modules for Corvnox.
//!
//! This crate is a pure `no_std` data and geometry library: it describes
//! desktop window chrome (titlebar controls, tab strips, menu/menu-bar models,
//! module sets and DPI-scaled layout rectangles) without touching OS, window,
//! input, renderer or font types. The `window` application consumes these
//! values and draws them with its own backend.
//!
//! Four built-in profiles are available through [`SkinId`] and [`profile`]:
//!
//! | Skin | Titlebar | Controls | Tabs | Default modules |
//! |---|---|---|---|---|
//! | [`SkinId::MacOsTerminal`] | 28 px, centred title | traffic lights, left | rounded, soft accent | titlebar, tab bar, menu bar |
//! | [`SkinId::Iterm2`] | 30 px | glyphs, left | flat, separators | titlebar, tab bar, menu bar, status bar |
//! | [`SkinId::Kitty`] | 32 px | glyphs, right | compact, gaps | titlebar, tab bar |
//! | [`SkinId::PowerShell`] | 32 px | glyphs, right | slanted, bottom accent | titlebar, tab bar, menu bar, status bar |
//!
//! Layout helpers take physical pixel sizes for the window, bar and height
//! arguments and scale the logical profile metrics by the DPI factor. Invalid
//! scale values (zero, negative, non-finite) fall back to `1.0`.
//!
//! ```
//! use corvnox_skins::{
//!     ModuleSet, SkinId, chrome_layout, default_modules, profile,
//! };
//!
//! let skin = SkinId::Kitty;
//! let modules = default_modules(skin);
//! let layout = chrome_layout(skin, modules, true, 28, 1.0);
//! assert_eq!(layout.titlebar_height, 32);
//! assert_eq!(layout.tab_bar_height, 28);
//! assert_eq!(layout.menu_bar_height, 0);
//! assert!(modules.contains(corvnox_skins::ModuleId::Titlebar));
//! assert_eq!(profile(skin).tabs.tab_gap, 6);
//! assert_eq!(ModuleSet::ALL.count(), 5);
//! ```

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod geometry;
mod menu;
mod modules;
mod scale;
mod skin;

pub use geometry::{
    ChromeLayout, MENU_BAR_HEIGHT, Rect, SIDEBAR_WIDTH, STATUS_BAR_HEIGHT, TabSlot, TitlebarButton,
    button_rects, chrome_layout, layout_tabs, titlebar_buttons, titlebar_drag_rect,
    titlebar_title_rect,
};
pub use menu::{MenuCommand, MenuEntry, menu_entries};
pub use modules::{ModuleId, ModuleIter, ModuleSet, default_modules};
pub use skin::{
    AccentPosition, ControlSide, ControlStyle, ControlsSpec, ParseSkinError, SkinId, SkinProfile,
    SpacingSpec, TabSpec, TabStyle, TitlebarSpec, profile,
};
