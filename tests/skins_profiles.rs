// SPDX-License-Identifier: GPL-3.0-or-later

//! Skin identifiers, parsing, cycling and profile distinctions.

use std::str::FromStr;

use corvnox_skins::{AccentPosition, ControlSide, ControlStyle, SkinId, TabStyle, profile};

#[test]
fn ids_expose_stable_strings_labels_and_cycle() {
    assert_eq!(
        SkinId::ALL,
        [
            SkinId::MacOsTerminal,
            SkinId::Iterm2,
            SkinId::Kitty,
            SkinId::PowerShell,
        ]
    );
    assert_eq!(SkinId::default(), SkinId::Kitty);
    assert_eq!(SkinId::MacOsTerminal.as_str(), "macos-terminal");
    assert_eq!(SkinId::Iterm2.as_str(), "iterm2");
    assert_eq!(SkinId::Kitty.as_str(), "kitty");
    assert_eq!(SkinId::PowerShell.as_str(), "powershell");
    assert_eq!(SkinId::MacOsTerminal.label(), "macOS Terminal");
    assert_eq!(SkinId::Iterm2.label(), "iTerm2");
    assert_eq!(SkinId::Kitty.label(), "kitty");
    assert_eq!(SkinId::PowerShell.label(), "PowerShell");

    for (index, id) in SkinId::ALL.iter().copied().enumerate() {
        let next = SkinId::ALL[(index + 1) % SkinId::ALL.len()];
        let previous = SkinId::ALL[(index + SkinId::ALL.len() - 1) % SkinId::ALL.len()];
        assert_eq!(id.next(), next);
        assert_eq!(id.previous(), previous);
        assert_eq!(id.next().previous(), id);
        assert_eq!(id.previous().next(), id);
        assert_eq!(id.to_string(), id.as_str());
        assert_eq!(id.as_str().parse::<SkinId>(), Ok(id));
    }
    let mut current = SkinId::MacOsTerminal;
    for _ in 0..4 {
        current = current.next();
    }
    assert_eq!(current, SkinId::MacOsTerminal);
}

#[test]
fn parsing_accepts_documented_aliases_and_rejects_unknown_names() {
    for alias in ["macos", "mac", "macos-terminal", "terminal", "MACOS"] {
        assert_eq!(
            SkinId::from_str(alias),
            Ok(SkinId::MacOsTerminal),
            "{alias}"
        );
    }
    for alias in ["iterm", "iterm2", "iTerm2"] {
        assert_eq!(SkinId::from_str(alias), Ok(SkinId::Iterm2), "{alias}");
    }
    for alias in ["kitty", "KITTY", " kitty "] {
        assert_eq!(SkinId::from_str(alias), Ok(SkinId::Kitty), "{alias}");
    }
    for alias in ["powershell", "windows-terminal", "wt", "PowerShell"] {
        assert_eq!(SkinId::from_str(alias), Ok(SkinId::PowerShell), "{alias}");
    }

    for unknown in ["", "  ", "fish", "xterm", "macos terminal", "kitty2"] {
        let error = unknown
            .parse::<SkinId>()
            .expect_err("unknown skin must fail");
        assert_eq!(error, corvnox_skins::ParseSkinError);
        assert!(!error.to_string().is_empty());
    }
}

#[test]
fn profile_identity_matches_skin() {
    for id in SkinId::ALL {
        let skin = profile(id);
        assert_eq!(skin.id, id);
        assert_eq!(skin.label, id.label());
        assert!(!skin.menu_labels.is_empty());
        assert!(skin.menu_labels.iter().all(|label| !label.is_empty()));
        assert!(skin.tabs.min_width > 0);
        assert!(skin.tabs.min_width <= skin.tabs.max_width);
        assert!(skin.titlebar.height > 0);
        assert!(skin.titlebar.controls.size > 0);
        assert!(skin.spacing.pane_border > 0);
        assert!(skin.spacing.focus_border >= skin.spacing.pane_border);
    }
}

#[test]
fn profiles_are_visually_and_behaviourally_distinct() {
    let profiles: Vec<_> = SkinId::ALL.iter().copied().map(profile).collect();
    for (index, left) in profiles.iter().enumerate() {
        for right in &profiles[index + 1..] {
            assert_ne!(left, right, "profiles must differ pairwise");
            assert_ne!(left.tabs.style, right.tabs.style);
            assert_ne!(
                (
                    left.titlebar.height,
                    left.titlebar.controls.side,
                    left.titlebar.controls.style,
                    left.titlebar.controls.title_centered,
                    left.titlebar.controls.size,
                    left.titlebar.controls.spacing,
                    left.titlebar.controls.margin
                ),
                (
                    right.titlebar.height,
                    right.titlebar.controls.side,
                    right.titlebar.controls.style,
                    right.titlebar.controls.title_centered,
                    right.titlebar.controls.size,
                    right.titlebar.controls.spacing,
                    right.titlebar.controls.margin
                )
            );
            assert_ne!(left.menu_labels, right.menu_labels);
        }
    }
    // Every tab style is used once.
    for style in [
        TabStyle::MacRounded,
        TabStyle::ItermFlat,
        TabStyle::KittyCompact,
        TabStyle::WindowsSlanted,
    ] {
        assert_eq!(profiles.iter().filter(|p| p.tabs.style == style).count(), 1);
    }
}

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
    assert!(matches!(
        kitty.tabs.accent,
        AccentPosition::Top | AccentPosition::Bottom
    ));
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
