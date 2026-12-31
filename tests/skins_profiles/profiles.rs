// SPDX-License-Identifier: GPL-3.0-or-later

//! Profile identity and pairwise distinctness checks.

use corvnox_skins::{SkinId, TabStyle, profile};

#[test]
fn profile_identity_matches_skin() {
    for id in SkinId::ALL {
        let skin = profile(id);
        assert_eq!(skin.id, id);
        assert_eq!(skin.label, id.label());
        assert!(!skin.menu_labels.is_empty());
        assert!(skin.menu_labels.iter().all(|label| !label.is_empty()));
        assert!(skin.tabs.min_width > 0);
        assert!(skin.tabs.min_width <= skin.tabs.max_width);
        assert!(skin.titlebar.height > 0);
        assert!(skin.titlebar.controls.size > 0);
        assert!(skin.spacing.pane_border > 0);
        assert!(skin.spacing.focus_border >= skin.spacing.pane_border);
    }
}

#[test]
fn profiles_are_visually_and_behaviourally_distinct() {
    let profiles: Vec<_> = SkinId::ALL.iter().copied().map(profile).collect();
    for (index, left) in profiles.iter().enumerate() {
        for right in &profiles[index + 1..] {
            assert_ne!(left, right, "profiles must differ pairwise");
            assert_ne!(left.tabs.style, right.tabs.style);
            assert_ne!(
                (
                    left.titlebar.height,
                    left.titlebar.controls.side,
                    left.titlebar.controls.style,
                    left.titlebar.controls.title_centered,
                    left.titlebar.controls.size,
                    left.titlebar.controls.spacing,
                    left.titlebar.controls.margin
                ),
                (
                    right.titlebar.height,
                    right.titlebar.controls.side,
                    right.titlebar.controls.style,
                    right.titlebar.controls.title_centered,
                    right.titlebar.controls.size,
                    right.titlebar.controls.spacing,
                    right.titlebar.controls.margin
                )
            );
            assert_ne!(left.menu_labels, right.menu_labels);
        }
    }
    for style in [
        TabStyle::MacRounded,
        TabStyle::ItermFlat,
        TabStyle::KittyCompact,
        TabStyle::WindowsSlanted,
    ] {
        assert_eq!(profiles.iter().filter(|p| p.tabs.style == style).count(), 1);
    }
}
