// SPDX-License-Identifier: GPL-3.0-or-later

//! Skin identifier strings, cycling and alias parsing.

use std::str::FromStr;

use corvnox_skins::{ParseSkinError, SkinId};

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
        assert_eq!(error, ParseSkinError);
        assert!(!error.to_string().is_empty());
    }
}
