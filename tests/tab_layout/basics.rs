// SPDX-License-Identifier: GPL-3.0-or-later

//! Basic tab slot ordering, empty inputs and width clamping.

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

fn xs(slots: &[corvnox_skins::TabSlot]) -> Vec<u32> {
    slots.iter().map(|tab| tab.x).collect()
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

    let min_spec = custom_spec(100, 300, 10);
    let narrow = layout_tabs(150, 3, 0, &min_spec, 28, 1.0);
    assert_eq!(narrow.len(), 3);
    assert_eq!(xs(&narrow), [0, 110, 220]);
    assert!(narrow.iter().all(|tab| tab.width == 100));
}
