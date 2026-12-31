// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-skin profile briefs for the built-in skins.

use corvnox_skins::{AccentPosition, ControlSide, ControlStyle, SkinId, TabStyle, profile};

#[test]
fn macos_terminal_profile_matches_its_brief() {
    let mac = profile(SkinId::MacOsTerminal);
    assert_eq!(mac.titlebar.height, 28);
    assert_eq!(mac.titlebar.controls.side, ControlSide::Left);
    assert_eq!(mac.titlebar.controls.style, ControlStyle::TrafficLights);
    assert!(mac.titlebar.controls.title_centered);
    assert!(mac.titlebar.show_title);
    assert!(mac.titlebar.controls.show_title);
    assert_eq!(mac.tabs.style, TabStyle::MacRounded);
    assert_eq!(mac.tabs.accent, AccentPosition::None);
    assert!(mac.tabs.active_accent_mix <= 128, "soft accent");
    assert!(mac.menu_enabled);
    assert!(!mac.status_enabled);
    assert!(!mac.sidebar_enabled);
    assert!(mac.spacing.corner_radius >= 8, "rounded spacing");
    assert!(!mac.tabs.show_close);
    assert!(!mac.tabs.separator);
}

#[test]
fn iterm2_profile_matches_its_brief() {
    let iterm = profile(SkinId::Iterm2);
    assert_eq!(iterm.titlebar.height, 30);
    assert_eq!(iterm.titlebar.controls.side, ControlSide::Left);
    assert_eq!(iterm.titlebar.controls.style, ControlStyle::Glyphs);
    assert_eq!(iterm.tabs.style, TabStyle::ItermFlat);
    assert!(iterm.tabs.separator);
    assert!(iterm.tabs.show_close);
    assert!(iterm.menu_enabled);
    assert!(iterm.status_enabled);
    assert!(!iterm.sidebar_enabled);
    assert_eq!(iterm.tabs.tab_gap, 0);
}

#[test]
fn kitty_profile_preserves_default_titlebar_geometry() {
    let kitty = profile(SkinId::Kitty);
    assert_eq!(kitty.titlebar.height, 32);
    assert_eq!(kitty.titlebar.controls.side, ControlSide::Right);
    assert_eq!(kitty.titlebar.controls.style, ControlStyle::Glyphs);
    assert_eq!(kitty.tabs.style, TabStyle::KittyCompact);
    assert!(kitty.tabs.show_close);
    assert!(kitty.tabs.tab_gap > 0);
    assert_eq!(kitty.tabs.accent, AccentPosition::Bottom);
    assert!(!kitty.menu_enabled);
    assert!(!kitty.status_enabled);
    assert!(!kitty.sidebar_enabled);
    assert_eq!(kitty.spacing.corner_radius, 0);
}

#[test]
fn powershell_profile_matches_its_brief() {
    let shell = profile(SkinId::PowerShell);
    assert_eq!(shell.titlebar.height, 32);
    assert_eq!(shell.titlebar.controls.side, ControlSide::Right);
    assert_eq!(shell.titlebar.controls.style, ControlStyle::Glyphs);
    assert_eq!(shell.tabs.style, TabStyle::WindowsSlanted);
    assert_eq!(shell.tabs.accent, AccentPosition::Bottom);
    assert!(shell.tabs.show_close);
    assert!(shell.menu_enabled);
    assert!(shell.status_enabled);
    assert!(!shell.sidebar_enabled);
    assert!(!shell.titlebar.controls.title_centered);
}
