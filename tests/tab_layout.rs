// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab strip layout across skins, gaps, widths and DPI scales.

use corvnox_skins::{AccentPosition, SkinId, TabSpec, TabStyle, layout_tabs, profile};

fn custom_spec(min_width: u32, max_width: u32, tab_gap: u32) -> TabSpec {
    TabSpec {
        style: TabStyle::KittyCompact,
        height: 28,
        max_width,
        min_width,
        show_close: true,
        accent: AccentPosition::Top,
        separator: false,
        active_mix: 235,
        inactive_mix: 120,
        active_accent_mix: 200,
        tab_gap,
    }
}

#[test]
fn tabs_are_laid_out_left_to_right_with_gaps_and_active_flag() {
    let kitty = profile(SkinId::Kitty);
    let tabs = layout_tabs(800, 3, 1, &kitty.tabs, 28, 1.0);
    assert_eq!(tabs.len(), 3);
    for (index, tab) in tabs.iter().enumerate() {
        assert_eq!(tab.width, 180);
        assert_eq!(tab.height, 28);
        assert_eq!(tab.y, 0);
        assert_eq!(tab.active, index == 1);
        assert_eq!(tab.x, index as u32 * (180 + kitty.tabs.tab_gap));
    }
    assert_eq!(xs(&tabs), [0, 186, 372]);
    assert_eq!(tabs[2].x + tabs[2].width, 552);

    let none_active = layout_tabs(800, 2, 99, &kitty.tabs, 28, 1.0);
    assert_eq!(none_active.len(), 2);
    assert!(none_active.iter().all(|tab| !tab.active));

    let single = layout_tabs(800, 1, 0, &kitty.tabs, 28, 1.0);
    assert_eq!(single.len(), 1);
    assert!(single[0].active);
    assert_eq!((single[0].x, single[0].width), (0, 180));
}

#[test]
fn empty_inputs_produce_no_slots() {
    let kitty = profile(SkinId::Kitty);
    assert!(layout_tabs(800, 0, 0, &kitty.tabs, 28, 1.0).is_empty());
    assert!(layout_tabs(0, 3, 0, &kitty.tabs, 28, 1.0).is_empty());
    assert!(layout_tabs(800, 3, 0, &kitty.tabs, 0, 1.0).is_empty());
    assert!(layout_tabs(0, 0, 0, &kitty.tabs, 0, 1.0).is_empty());
}

#[test]
fn tab_width_clamps_to_min_and_max_bounds() {
    let max_spec = custom_spec(100, 200, 10);
    let wide = layout_tabs(1000, 2, 0, &max_spec, 28, 1.0);
    assert_eq!(xs(&wide), [0, 210]);
    assert!(wide.iter().all(|tab| tab.width == 200));

    let middle_spec = custom_spec(100, 300, 0);
    let middle = layout_tabs(600, 3, 2, &middle_spec, 28, 1.0);
    assert_eq!(xs(&middle), [0, 200, 400]);
    assert!(middle.iter().all(|tab| tab.width == 200));
    assert_eq!(
        middle.iter().map(|tab| tab.active).collect::<Vec<_>>(),
        [false, false, true]
    );

    // When the per-tab share drops below the minimum, slots keep the minimum
    // width so the host can clip or scroll the overflowing strip.
    let min_spec = custom_spec(100, 300, 10);
    let narrow = layout_tabs(150, 3, 0, &min_spec, 28, 1.0);
    assert_eq!(narrow.len(), 3);
    assert_eq!(xs(&narrow), [0, 110, 220]);
    assert!(narrow.iter().all(|tab| tab.width == 100));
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
fn tab_layouts_differ_per_skin_and_preserve_spec_gaps() {
    let mut layouts = Vec::new();
    for id in SkinId::ALL {
        let skin = profile(id);
        let slots = layout_tabs(1000, 4, 2, &skin.tabs, skin.tabs.height, 1.0);
        assert_eq!(slots.len(), 4, "{id}");
        for (index, slot) in slots.iter().enumerate() {
            assert_eq!(slot.height, skin.tabs.height, "{id}");
            assert_eq!(slot.y, 0, "{id}");
            assert_eq!(slot.active, index == 2, "{id}");
            assert!(slot.width >= skin.tabs.min_width, "{id}");
            assert!(slot.width <= skin.tabs.max_width, "{id}");
            assert!(slot.x + slot.width <= 1000, "{id}");
        }
        for pair in slots.windows(2) {
            let gap = pair[1].x - (pair[0].x + pair[0].width);
            assert_eq!(gap, skin.tabs.tab_gap, "{id}");
        }
        layouts.push((id, slots));
    }

    let width_of = |id: SkinId| {
        layouts
            .iter()
            .find(|(skin, _)| *skin == id)
            .map(|(_, slots)| slots[0].width)
            .unwrap_or_default()
    };
    assert_eq!(width_of(SkinId::MacOsTerminal), 220);
    assert_eq!(width_of(SkinId::Iterm2), 240);
    assert_eq!(width_of(SkinId::Kitty), 180);
    assert_eq!(width_of(SkinId::PowerShell), 240);

    for (index, (left_id, left)) in layouts.iter().enumerate() {
        for (right_id, right) in &layouts[index + 1..] {
            assert_ne!(left, right, "{left_id} and {right_id} must differ");
        }
    }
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

fn xs(slots: &[corvnox_skins::TabSlot]) -> Vec<u32> {
    slots.iter().map(|tab| tab.x).collect()
}
