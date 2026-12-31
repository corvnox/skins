// SPDX-License-Identifier: GPL-3.0-or-later

//! Core shortcut bindings shared with the window host.

use corvnox_skins::{MenuCommand, SkinId, menu_entries};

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
