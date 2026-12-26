// SPDX-License-Identifier: GPL-3.0-or-later

//! Flat menu model coverage, labels, shortcuts and skin ordering.

use corvnox_skins::{MenuCommand, MenuEntry, SkinId, menu_entries, profile};

fn find<'a>(entries: &'a [MenuEntry], label: &str) -> &'a MenuEntry {
    entries
        .iter()
        .find(|entry| entry.label == label)
        .unwrap_or_else(|| panic!("missing menu label {label:?}"))
}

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

#[test]
fn required_interface_and_module_entries_are_present() {
    let expectations = [
        ("Interface: Next skin", MenuCommand::NextSkin, "Ctrl+Alt+]"),
        (
            "Interface: Previous skin",
            MenuCommand::PreviousSkin,
            "Ctrl+Alt+[",
        ),
        ("Modules: Tab bar", MenuCommand::ToggleTabBar, "Ctrl+Alt+T"),
        (
            "Modules: Menu bar",
            MenuCommand::ToggleMenuBar,
            "Ctrl+Alt+M",
        ),
        (
            "Modules: Status bar",
            MenuCommand::ToggleStatusBar,
            "Ctrl+Alt+S",
        ),
        ("Modules: Sidebar", MenuCommand::ToggleSidebar, "Ctrl+Alt+B"),
    ];
    for skin in SkinId::ALL {
        let entries = menu_entries(skin);
        for (label, command, shortcut) in expectations {
            let entry = find(entries, label);
            assert_eq!(entry.command, command, "{skin}: {label}");
            assert_eq!(entry.shortcut, shortcut, "{skin}: {label}");
        }
        for label in [
            "New Tab",
            "Close Tab",
            "Next Tab",
            "Previous Tab",
            "Split Vertically",
            "Split Horizontally",
            "Close Pane",
            "Copy",
            "Paste",
            "Command Palette",
            "Open Settings",
            "Toggle Fullscreen",
            "Quit",
        ] {
            find(entries, label);
        }
    }
}

#[test]
fn core_shortcuts_match_the_window_host_bindings() {
    let expected = [
        (MenuCommand::NewTab, "Ctrl+Shift+T"),
        (MenuCommand::CloseTab, "Ctrl+Shift+W"),
        (MenuCommand::NextTab, "Ctrl+Tab"),
        (MenuCommand::PreviousTab, "Ctrl+Shift+Tab"),
        (MenuCommand::SplitVertical, "Ctrl+Shift+D"),
        (MenuCommand::SplitHorizontal, "Ctrl+Shift+E"),
        (MenuCommand::ClosePane, "Ctrl+Shift+X"),
        (MenuCommand::Copy, "Ctrl+Shift+C"),
        (MenuCommand::Paste, "Ctrl+Shift+V"),
        (MenuCommand::TogglePalette, "Ctrl+Shift+P"),
        (MenuCommand::OpenSettings, "Ctrl+Shift+,"),
        (MenuCommand::ToggleFullscreen, "F11"),
        (MenuCommand::Quit, "Ctrl+Shift+Q"),
    ];
    for skin in SkinId::ALL {
        for (command, shortcut) in expected {
            let entry = menu_entries(skin)
                .iter()
                .find(|entry| entry.command == command)
                .expect("command present");
            assert_eq!(entry.shortcut, shortcut, "{skin}: {command:?}");
        }
    }
}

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
    // Interface and module controls exist regardless of whether the menu bar
    // is enabled by default for the skin.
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
