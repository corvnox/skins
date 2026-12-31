// SPDX-License-Identifier: GPL-3.0-or-later

//! DPI scaling and invalid scale handling for tab layout.

use corvnox_skins::{SkinId, layout_tabs, profile};

fn xs(slots: &[corvnox_skins::TabSlot]) -> Vec<u32> {
    slots.iter().map(|tab| tab.x).collect()
}

#[test]
fn tabs_scale_widths_and_gaps_but_keep_physical_height() {
    let kitty = profile(SkinId::Kitty);
    let doubled = layout_tabs(1600, 3, 2, &kitty.tabs, 56, 2.0);
    assert_eq!(doubled.len(), 3);
    assert_eq!(xs(&doubled), [0, 372, 744]);
    assert_eq!(doubled[0].width, 360);
    assert_eq!(doubled[0].height, 56);
    assert!(doubled[2].active);
    assert_eq!(
        doubled[1].x - (doubled[0].x + doubled[0].width),
        kitty.tabs.tab_gap * 2
    );

    let fractional = layout_tabs(800, 4, 2, &kitty.tabs, 28, 1.5);
    assert_eq!(fractional.len(), 4);
    assert_eq!(fractional[0].width, 193);
    assert_eq!(xs(&fractional), [0, 202, 404, 606]);
    assert_eq!(fractional[3].x + fractional[3].width, 799);
    assert_eq!(fractional[0].height, 28);
    assert_eq!(fractional[1].x - fractional[0].x - fractional[0].width, 9);
}

#[test]
fn invalid_and_extreme_scales_are_safe() {
    let kitty = profile(SkinId::Kitty);
    let baseline = layout_tabs(800, 3, 0, &kitty.tabs, 28, 1.0);
    for scale in [0.0, -0.0, -3.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            layout_tabs(800, 3, 0, &kitty.tabs, 28, scale),
            baseline,
            "scale {scale}"
        );
    }

    let huge = layout_tabs(800, 3, 0, &kitty.tabs, 28, 1.0e300);
    assert_eq!(huge.len(), 3);
    assert_eq!(huge[0].height, 28);
    assert_eq!(huge[0].width, u32::MAX);

    let many = layout_tabs(800, 20, 5, &kitty.tabs, 28, 1.0);
    assert_eq!(many.len(), 20);
    assert!(many.iter().all(|tab| tab.width == kitty.tabs.min_width));
    assert_eq!(many.iter().filter(|tab| tab.active).count(), 1);
    assert!(many[5].active);

    let tiny = layout_tabs(1, 3, 0, &kitty.tabs, 28, 1.0);
    assert_eq!(tiny.len(), 3);
    assert!(tiny.iter().all(|tab| tab.width == kitty.tabs.min_width));
}
