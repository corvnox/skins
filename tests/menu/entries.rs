// SPDX-License-Identifier: GPL-3.0-or-later

//! Interface and module menu entry expectations.

use corvnox_skins::{MenuCommand, MenuEntry, SkinId, menu_entries};

fn find<'a>(entries: &'a [MenuEntry], label: &str) -> &'a MenuEntry {
    entries
        .iter()
        .find(|entry| entry.label == label)
        .unwrap_or_else(|| panic!("missing menu label {label:?}"))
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
