// SPDX-License-Identifier: GPL-3.0-or-later

//! Skin-specific menu ordering and profile menu heading labels.

use corvnox_skins::{MenuCommand, SkinId, menu_entries, profile};

#[test]
fn menu_ordering_is_skin_specific() {
    let lists: Vec<Vec<&str>> = SkinId::ALL
        .iter()
        .map(|&skin| menu_entries(skin).iter().map(|entry| entry.label).collect())
        .collect();
    for (index, left) in lists.iter().enumerate() {
        for right in &lists[index + 1..] {
            assert_ne!(left, right, "every skin needs its own menu order");
        }
    }
    for skin in SkinId::ALL {
        let entries = menu_entries(skin);
        assert!(
            entries
                .iter()
                .any(|entry| entry.command == MenuCommand::NextSkin)
        );
        assert!(
            entries
                .iter()
                .any(|entry| entry.command == MenuCommand::ToggleTabBar)
        );
        assert!(
            entries
                .iter()
                .any(|entry| entry.command == MenuCommand::ToggleMenuBar)
        );
    }
}

#[test]
fn profile_menu_labels_are_skin_specific_and_non_empty() {
    let mut all_labels = Vec::new();
    for skin in SkinId::ALL {
        let labels = profile(skin).menu_labels;
        assert!(!labels.is_empty(), "{skin}");
        assert!(labels.iter().all(|label| !label.trim().is_empty()));
        assert!(labels.contains(&"Modules"), "{skin}");
        assert!(labels.contains(&"Interface"), "{skin}");
        all_labels.push(labels);
    }
    for (index, left) in all_labels.iter().enumerate() {
        for right in &all_labels[index + 1..] {
            assert_ne!(left, right);
        }
    }
}
