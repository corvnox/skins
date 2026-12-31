// SPDX-License-Identifier: GPL-3.0-or-later

//! Button metadata and left/right side anchoring.

use corvnox_skins::{ControlSide, SkinId, TitlebarButton, button_rects, profile, titlebar_buttons};

#[test]
fn titlebar_button_metadata_is_non_empty() {
    assert_eq!(
        TitlebarButton::ALL,
        [
            TitlebarButton::Minimize,
            TitlebarButton::Maximize,
            TitlebarButton::Close,
        ]
    );
    for button in TitlebarButton::ALL {
        assert!(!button.label().is_empty());
        assert!(!button.icon().is_empty());
    }
}

#[test]
fn left_controls_are_anchored_to_the_left_margin() {
    let controls = profile(SkinId::MacOsTerminal).titlebar.controls;
    let rects = titlebar_buttons(800, 28, controls, 1.0);
    assert_eq!(
        rects.map(|r| (r.x, r.y, r.width, r.height)),
        [(10, 8, 12, 12), (30, 8, 12, 12), (50, 8, 12, 12),]
    );
    assert_eq!(rects[0].x, controls.margin);
    assert_eq!(rects[1].x, rects[0].right() + controls.spacing);
    assert_eq!(rects[2].x, rects[1].right() + controls.spacing);

    let paired = button_rects(800, 28, controls, 1.0);
    assert_eq!(paired[0], (TitlebarButton::Minimize, rects[0]));
    assert_eq!(paired[1], (TitlebarButton::Maximize, rects[1]));
    assert_eq!(paired[2], (TitlebarButton::Close, rects[2]));
}

#[test]
fn right_controls_are_anchored_to_the_right_margin() {
    for skin in [SkinId::Kitty, SkinId::PowerShell] {
        let controls = profile(skin).titlebar.controls;
        assert_eq!(controls.side, ControlSide::Right);
        let rects = titlebar_buttons(800, 32, controls, 1.0);
        let expected_side = controls.size;
        let expected_gap = controls.spacing;
        assert_eq!(rects[2].right(), 800 - controls.margin);
        assert_eq!(rects[1].right() + expected_gap, rects[2].x);
        assert_eq!(rects[0].right() + expected_gap, rects[1].x);
        for rect in rects {
            assert_eq!(rect.width, expected_side);
            assert_eq!(rect.height, expected_side);
            assert_eq!(rect.y, (32 - expected_side) / 2);
        }
    }

    let kitty = titlebar_buttons(800, 32, profile(SkinId::Kitty).titlebar.controls, 1.0);
    assert_eq!(kitty.map(|r| r.x), [738, 758, 778]);
    assert_eq!(kitty[2].right(), 792);

    let shell = titlebar_buttons(800, 32, profile(SkinId::PowerShell).titlebar.controls, 1.0);
    assert_eq!(shell.map(|r| r.x), [738, 758, 778]);
    assert_eq!(shell[2].right(), 794);
}
