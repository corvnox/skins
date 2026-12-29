// SPDX-License-Identifier: GPL-3.0-or-later

//! FromStr/Display round-trips and aliases for all skin style enums.

use std::str::FromStr;

use corvnox_skins::{AccentPosition, ControlSide, ControlStyle, ParseStyleError, TabStyle};

#[test]
fn control_side_parses_and_displays_canonically() {
    for (value, text) in [(ControlSide::Left, "left"), (ControlSide::Right, "right")] {
        assert_eq!(value.as_str(), text);
        assert_eq!(value.to_string(), text);
        assert_eq!(ControlSide::from_str(text), Ok(value));
        assert_eq!(ControlSide::from_str(&text.to_uppercase()), Ok(value));
        assert_eq!(ControlSide::from_str(&format!("  {text} ")), Ok(value));
    }
    assert_eq!("centre".parse::<ControlSide>(), Err(ParseStyleError));
}

#[test]
fn control_style_parses_and_displays_canonically() {
    for (value, text) in [
        (ControlStyle::TrafficLights, "traffic-lights"),
        (ControlStyle::Glyphs, "glyphs"),
        (ControlStyle::Dots, "dots"),
    ] {
        assert_eq!(value.to_string(), text);
        assert_eq!(ControlStyle::from_str(text), Ok(value));
    }
    for alias in ["traffic_lights", "traffic", "GLYPHS", "glyph", "dot"] {
        assert!(ControlStyle::from_str(alias).is_ok(), "{alias}");
    }
    assert_eq!("squares".parse::<ControlStyle>(), Err(ParseStyleError));
}

#[test]
fn tab_style_parses_and_displays_canonically() {
    for (value, text) in [
        (TabStyle::MacRounded, "mac-rounded"),
        (TabStyle::ItermFlat, "iterm-flat"),
        (TabStyle::KittyCompact, "kitty-compact"),
        (TabStyle::WindowsSlanted, "windows-slanted"),
    ] {
        assert_eq!(value.to_string(), text);
        assert_eq!(TabStyle::from_str(text), Ok(value));
    }
    for (alias, value) in [
        ("mac_rounded", TabStyle::MacRounded),
        ("rounded", TabStyle::MacRounded),
        ("iterm", TabStyle::ItermFlat),
        ("flat", TabStyle::ItermFlat),
        ("KITTY", TabStyle::KittyCompact),
        ("compact", TabStyle::KittyCompact),
        ("windows_slanted", TabStyle::WindowsSlanted),
        ("slanted", TabStyle::WindowsSlanted),
    ] {
        assert_eq!(TabStyle::from_str(alias), Ok(value), "{alias}");
    }
    assert_eq!("beveled".parse::<TabStyle>(), Err(ParseStyleError));
}

#[test]
fn accent_position_parses_and_displays_canonically() {
    for (value, text) in [
        (AccentPosition::None, "none"),
        (AccentPosition::Top, "top"),
        (AccentPosition::Bottom, "bottom"),
        (AccentPosition::Dot, "dot"),
    ] {
        assert_eq!(value.to_string(), text);
        assert_eq!(AccentPosition::from_str(text), Ok(value));
        assert_eq!(AccentPosition::from_str(&text.to_uppercase()), Ok(value));
    }
    for (alias, value) in [
        ("line", AccentPosition::Bottom),
        ("line-bottom", AccentPosition::Bottom),
        ("underline", AccentPosition::Bottom),
        ("line-top", AccentPosition::Top),
        ("bullet", AccentPosition::Dot),
        ("point", AccentPosition::Dot),
        ("off", AccentPosition::None),
    ] {
        assert_eq!(AccentPosition::from_str(alias), Ok(value), "{alias}");
    }
    assert_eq!("left".parse::<AccentPosition>(), Err(ParseStyleError));
    assert!(!ParseStyleError.to_string().is_empty());
}
