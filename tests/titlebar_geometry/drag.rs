// SPDX-License-Identifier: GPL-3.0-or-later

//! Disjointness of drag, title and buttons across skins and sizes.

use corvnox_skins::{SkinId, profile, titlebar_buttons, titlebar_drag_rect, titlebar_title_rect};

use super::bounds::assert_inside;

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
