// SPDX-License-Identifier: GPL-3.0-or-later

//! Title positioning, hidden titles and hit points.

use corvnox_skins::{
    Rect, SkinId, profile, titlebar_buttons, titlebar_drag_rect, titlebar_title_rect,
};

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

    let wide_title = titlebar_title_rect(1600, 56, controls, 2.0);
    assert_eq!(wide_title.x + wide_title.width / 2, 800);
    let wide_drag = titlebar_drag_rect(1600, 56, controls, 2.0);
    assert!(wide_drag.width > 0);
    assert!(!wide_drag.overlaps(wide_title));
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
