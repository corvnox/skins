// SPDX-License-Identifier: GPL-3.0-or-later

//! Menu command coverage, labels and shortcut uniqueness.

use corvnox_skins::{MenuCommand, SkinId, menu_entries};

#[test]
fn command_list_covers_all_variants() {
    assert_eq!(MenuCommand::ALL.len(), 19);
    for (index, command) in MenuCommand::ALL.iter().enumerate() {
        assert!(
            !MenuCommand::ALL[..index].contains(command),
            "duplicate command {command:?}"
        );
    }
}

#[test]
fn every_skin_menu_covers_every_command_exactly_once() {
    for skin in SkinId::ALL {
        let entries = menu_entries(skin);
        assert_eq!(entries.len(), MenuCommand::ALL.len(), "{skin}");
        for command in MenuCommand::ALL {
            let count = entries
                .iter()
                .filter(|entry| entry.command == command)
                .count();
            assert_eq!(count, 1, "{skin}: command {command:?}");
        }
    }
}

#[test]
fn menu_labels_and_shortcuts_are_non_empty_and_unique() {
    for skin in SkinId::ALL {
        let entries = menu_entries(skin);
        for entry in entries {
            assert!(!entry.label.trim().is_empty(), "{skin}: empty label");
            assert!(
                !entry.shortcut.trim().is_empty(),
                "{skin}: empty shortcut for {}",
                entry.label
            );
        }
        for (index, entry) in entries.iter().enumerate() {
            for other in &entries[index + 1..] {
                assert_ne!(entry.label, other.label, "{skin}: duplicate label");
                assert_ne!(
                    entry.shortcut, other.shortcut,
                    "{skin}: duplicate shortcut for {}",
                    entry.label
                );
            }
        }
    }
}
