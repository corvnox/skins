// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-skin tab layout distinctions and spec gap preservation.

use corvnox_skins::{SkinId, layout_tabs, profile};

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
