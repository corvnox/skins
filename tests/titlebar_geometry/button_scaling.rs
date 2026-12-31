// SPDX-License-Identifier: GPL-3.0-or-later

//! DPI scaling and clamping behavior for titlebar control buttons.

use corvnox_skins::{SkinId, profile, titlebar_buttons, titlebar_drag_rect, titlebar_title_rect};

#[test]
fn controls_scale_with_dpi_and_invalid_scale_falls_back_to_one() {
    let controls = profile(SkinId::MacOsTerminal).titlebar.controls;
    let doubled = titlebar_buttons(1600, 56, controls, 2.0);
    assert_eq!(
        doubled.map(|r| (r.x, r.y, r.width, r.height)),
        [(20, 16, 24, 24), (60, 16, 24, 24), (100, 16, 24, 24),]
    );
    let baseline = titlebar_buttons(800, 28, controls, 1.0);
    for invalid in [0.0, -0.0, -2.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(titlebar_buttons(800, 28, controls, invalid), baseline);
        assert_eq!(
            titlebar_drag_rect(800, 28, controls, invalid),
            titlebar_drag_rect(800, 28, controls, 1.0)
        );
        assert_eq!(
            titlebar_title_rect(800, 28, controls, invalid),
            titlebar_title_rect(800, 28, controls, 1.0)
        );
    }
}

#[test]
fn buttons_collapse_spacing_before_size_and_fit_absurd_scales() {
    let controls = profile(SkinId::MacOsTerminal).titlebar.controls;
    let tight = titlebar_buttons(60, 28, controls, 1.0);
    for rect in tight {
        assert!(rect.right() <= 60);
        assert_eq!(rect.width, rect.height);
    }
    assert_eq!(tight[2].right(), 60);

    let too_narrow = titlebar_buttons(20, 28, controls, 1.0);
    for rect in too_narrow {
        assert!(rect.right() <= 20);
        assert!(rect.width < controls.size);
    }

    for scale in [1.0e6, 1.0e12, 1.0e300] {
        for width in [0_u32, 1, 10, 800, u32::MAX] {
            for bar in [0_u32, 1, 32, u32::MAX] {
                for skin in SkinId::ALL {
                    let controls = profile(skin).titlebar.controls;
                    let rects = titlebar_buttons(width, bar, controls, scale);
                    for rect in rects {
                        assert!(rect.x <= width);
                        assert!(rect.right() <= width);
                        assert!(rect.y <= bar);
                        assert!(rect.bottom() <= bar);
                    }
                    let drag = titlebar_drag_rect(width, bar, controls, scale);
                    let title = titlebar_title_rect(width, bar, controls, scale);
                    assert!(drag.x <= width && drag.right() <= width);
                    assert!(title.x <= width && title.right() <= width);
                    assert!(drag.y <= bar && drag.bottom() <= bar);
                    assert!(title.y <= bar && title.bottom() <= bar);
                    assert!(!drag.overlaps(title));
                }
            }
        }
    }

    let squashed = titlebar_buttons(400, 6, controls, 1.0);
    for rect in squashed {
        assert_eq!(rect.height, 6);
        assert_eq!(rect.width, 6);
        assert_eq!(rect.y, 0);
        assert!(rect.bottom() <= 6);
    }
}
