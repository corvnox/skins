// SPDX-License-Identifier: GPL-3.0-or-later

//! Overflow safety for control buttons across tiny windows.

use corvnox_skins::{SkinId, profile, titlebar_buttons};

use super::bounds::assert_inside;

#[test]
fn buttons_never_overflow_tiny_windows() {
    for skin in SkinId::ALL {
        let controls = profile(skin).titlebar.controls;
        for bar_height in [0_u32, 1, 2, 5, 12, 28, 32] {
            for width in 0..=120_u32 {
                let rects = titlebar_buttons(width, bar_height, controls, 1.0);
                let context = format!("{skin:?} width={width} bar={bar_height}");
                for rect in rects {
                    assert_inside(rect, width, bar_height, &context);
                    assert_eq!(rect.width, rect.height, "{context}: square buttons");
                }
                for (index, left) in rects.iter().enumerate() {
                    for right in &rects[index + 1..] {
                        assert!(
                            !left.overlaps(*right),
                            "{context}: buttons overlap {left:?} {right:?}"
                        );
                    }
                }
            }
        }
    }
}
