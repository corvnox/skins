// SPDX-License-Identifier: GPL-3.0-or-later

//! Titlebar control, drag and title rectangle geometry.

use corvnox_skins::{
    ControlSide, Rect, SkinId, TitlebarButton, button_rects, profile, titlebar_buttons,
    titlebar_drag_rect, titlebar_title_rect,
};

fn assert_inside(rect: Rect, window_width: u32, bar_height: u32, context: &str) {
    assert!(
        rect.x <= window_width,
        "{context}: x {} > {window_width}",
        rect.x
    );
    assert!(
        rect.right() <= window_width,
        "{context}: right {} > {window_width}",
        rect.right()
    );
    assert!(
        rect.y <= bar_height,
        "{context}: y {} > {bar_height}",
        rect.y
    );
    assert!(
        rect.bottom() <= bar_height,
        "{context}: bottom {} > {bar_height}",
        rect.bottom()
    );
}

#[test]
fn rect_helpers_use_half_open_bounds_and_saturate() {
    let rect = Rect::new(10, 20, 30, 40);
    assert_eq!(rect.right(), 40);
    assert_eq!(rect.bottom(), 60);
    assert!(!rect.is_empty());
    assert!(rect.contains_point(10.0, 20.0));
    assert!(rect.contains_point(39.9, 59.9));
    assert!(!rect.contains_point(40.0, 20.0));
    assert!(!rect.contains_point(10.0, 60.0));
    assert!(!rect.contains_point(9.99, 20.0));
    assert!(!rect.contains_point(f64::NAN, 20.0));
    assert!(!rect.contains_point(10.0, f64::INFINITY));
    assert!(!Rect::new(0, 0, 0, 10).contains_point(0.0, 0.0));
    assert!(!Rect::new(0, 0, 10, 0).contains_point(0.0, 0.0));

    let huge = Rect::new(u32::MAX - 1, u32::MAX - 2, 10, 10);
    assert_eq!(huge.right(), u32::MAX);
    assert_eq!(huge.bottom(), u32::MAX);

    let a = Rect::new(0, 0, 10, 10);
    let b = Rect::new(10, 0, 10, 10);
    assert!(!a.overlaps(b), "touching edges do not overlap");
    assert!(!b.overlaps(a));
    assert!(a.overlaps(Rect::new(9, 9, 10, 10)));
    assert!(!a.overlaps(Rect::new(5, 0, 0, 10)));
    assert!(!Rect::new(0, 0, 0, 0).overlaps(a));
}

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

    // A bar shorter than the requested control size clamps the button height.
    let squashed = titlebar_buttons(400, 6, controls, 1.0);
    for rect in squashed {
        assert_eq!(rect.height, 6);
        assert_eq!(rect.width, 6);
        assert_eq!(rect.y, 0);
        assert!(rect.bottom() <= 6);
    }
}

#[test]
fn drag_title_and_buttons_are_disjoint_across_skins_and_sizes() {
    for skin in SkinId::ALL {
        let controls = profile(skin).titlebar.controls;
        for bar_height in [0_u32, 1, 12, 28, 32, 48] {
            for width in [0_u32, 1, 5, 20, 60, 120, 200, 320, 640, 800, 1600] {
                for scale in [0.5, 1.0, 1.25, 2.0, 3.0] {
                    let context = format!("{skin:?} width={width} bar={bar_height} scale={scale}");
                    let buttons = titlebar_buttons(width, bar_height, controls, scale);
                    let drag = titlebar_drag_rect(width, bar_height, controls, scale);
                    let title = titlebar_title_rect(width, bar_height, controls, scale);

                    assert_inside(drag, width, bar_height, &context);
                    assert_inside(title, width, bar_height, &context);
                    assert_eq!(drag.y, 0, "{context}");
                    assert_eq!(title.y, 0, "{context}");
                    assert_eq!(drag.height, bar_height, "{context}");
                    assert_eq!(title.height, bar_height, "{context}");
                    assert!(
                        !drag.overlaps(title),
                        "{context}: drag {drag:?} overlaps title {title:?}"
                    );
                    for button in buttons {
                        assert_inside(button, width, bar_height, &context);
                        assert!(
                            !drag.overlaps(button),
                            "{context}: drag {drag:?} overlaps button {button:?}"
                        );
                        assert!(
                            !title.overlaps(button),
                            "{context}: title {title:?} overlaps button {button:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn macos_title_is_centred_and_leaves_a_drag_strip() {
    let controls = profile(SkinId::MacOsTerminal).titlebar.controls;
    let title = titlebar_title_rect(800, 28, controls, 1.0);
    let drag = titlebar_drag_rect(800, 28, controls, 1.0);
    assert!(title.width > 0);
    assert_eq!(title.x + title.width / 2, 400);
    assert_eq!(title.x, 200);
    assert_eq!(title.width, 400);
    assert_eq!(drag.x, title.right());
    assert_eq!(drag.width, 200);
    assert!(drag.contains_point(700.0, 14.0));
    assert!(title.contains_point(400.0, 14.0));
    assert!(!drag.contains_point(400.0, 14.0));
    assert!(!title.contains_point(700.0, 14.0));

    // Centred titles stay centred on wider windows at higher DPI.
    let wide_title = titlebar_title_rect(1600, 56, controls, 2.0);
    assert_eq!(wide_title.x + wide_title.width / 2, 800);
    let wide_drag = titlebar_drag_rect(1600, 56, controls, 2.0);
    assert!(wide_drag.width > 0);
    assert!(!wide_drag.overlaps(wide_title));
}

#[test]
fn right_controls_with_left_title_leave_drag_between_title_and_controls() {
    let controls = profile(SkinId::Kitty).titlebar.controls;
    let title = titlebar_title_rect(800, 32, controls, 1.0);
    let drag = titlebar_drag_rect(800, 32, controls, 1.0);
    let buttons = titlebar_buttons(800, 32, controls, 1.0);
    assert_eq!(title.x, 0);
    assert!(title.width > 0);
    assert_eq!(drag.x, title.right());
    assert!(drag.width > 0);
    assert_eq!(drag.right(), buttons[0].x - controls.spacing);
    assert!(!drag.overlaps(title));
    for button in buttons {
        assert!(!drag.overlaps(button));
        assert!(!title.overlaps(button));
    }
}

#[test]
fn hidden_title_yields_empty_title_and_full_free_drag_area() {
    let mut controls = profile(SkinId::MacOsTerminal).titlebar.controls;
    controls.show_title = false;
    let title = titlebar_title_rect(800, 28, controls, 1.0);
    let drag = titlebar_drag_rect(800, 28, controls, 1.0);
    assert_eq!(title.width, 0);
    assert_eq!(title.x, 70);
    assert_eq!(drag, Rect::new(70, 0, 730, 28));
    assert!(!drag.overlaps(title));
    assert!(drag.contains_point(70.0, 0.0));
    assert!(drag.contains_point(799.9, 27.9));
    assert!(!drag.contains_point(800.0, 1.0));

    let mut right = profile(SkinId::Kitty).titlebar.controls;
    right.show_title = false;
    let right_drag = titlebar_drag_rect(800, 32, right, 1.0);
    let right_title = titlebar_title_rect(800, 32, right, 1.0);
    assert_eq!(right_title.width, 0);
    assert_eq!(right_title.x, 0);
    assert_eq!(right_drag.x, 0);
    assert_eq!(right_drag.right(), 738 - right.spacing);
    assert_eq!(right_drag.height, 32);
}

#[test]
fn centred_title_with_right_controls_still_partitions_the_bar() {
    let mut controls = profile(SkinId::Kitty).titlebar.controls;
    controls.title_centered = true;
    let title = titlebar_title_rect(800, 32, controls, 1.0);
    let drag = titlebar_drag_rect(800, 32, controls, 1.0);
    assert_eq!(title.x + title.width / 2, 400);
    assert!(title.width > 0);
    assert!(drag.width > 0);
    assert!(!drag.overlaps(title));
    assert_eq!(drag, Rect::new(0, 0, 200, 32));
}

#[test]
fn button_points_hit_expected_regions() {
    let controls = profile(SkinId::MacOsTerminal).titlebar.controls;
    let buttons = titlebar_buttons(800, 28, controls, 1.0);
    let drag = titlebar_drag_rect(800, 28, controls, 1.0);
    let title = titlebar_title_rect(800, 28, controls, 1.0);
    assert!(buttons[0].contains_point(11.0, 9.0));
    assert!(buttons[1].contains_point(31.0, 9.0));
    assert!(buttons[2].contains_point(51.0, 19.9));
    assert!(!buttons[2].contains_point(62.0, 19.9));
    assert!(drag.contains_point(650.0, 5.0));
    assert!(title.contains_point(250.0, 5.0));
    assert!(!drag.contains_point(f64::NAN, 5.0));
}
