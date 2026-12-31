// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared custom definition fixture and built-in conversion bridge tests.

use corvnox_skins::{CustomSkinProfile, SkinDefinition, SkinId, profile};

pub(super) fn custom_definition() -> SkinDefinition {
    let mut definition = SkinDefinition::from(SkinId::Iterm2);
    definition.name = String::from("neo");
    definition.label = String::from("Neo");
    definition.titlebar.height = 44;
    definition.tabs.min_width = 100;
    definition.tabs.max_width = 200;
    definition.tabs.tab_gap = 5;
    definition.menu_enabled = false;
    definition.status_enabled = false;
    definition.sidebar_enabled = true;
    definition.menu_labels = vec![
        String::from("File"),
        String::from("Edit"),
        String::from("View"),
        String::from("Help"),
    ];
    definition
}

#[test]
fn definition_bridges_convert_builtins_to_owned_profiles() {
    for id in SkinId::ALL {
        let from_id: CustomSkinProfile = SkinDefinition::from(id);
        let from_profile = SkinDefinition::from(profile(id));
        assert_eq!(from_id, from_profile);
        assert_eq!(from_id.validate(), Ok(()));
    }
}
