// SPDX-License-Identifier: GPL-3.0-or-later

//! Skin label and menu label validation rules.

use corvnox_skins::{MAX_MENU_LABEL_LEN, MAX_MENU_LABELS, MAX_SKIN_LABEL_LEN, SkinValidationError};

use super::definition::{assert_invalid, valid};

#[test]
fn labels_and_menu_labels_are_bounded_and_control_free() {
    let mut definition = valid();
    definition.label = String::from("  ");
    assert_invalid(definition, SkinValidationError::EmptyLabel);

    let mut definition = valid();
    definition.label = "x".repeat(MAX_SKIN_LABEL_LEN + 1);
    assert_invalid(
        definition,
        SkinValidationError::LabelTooLong {
            len: MAX_SKIN_LABEL_LEN + 1,
            max: MAX_SKIN_LABEL_LEN,
        },
    );

    let mut definition = valid();
    definition.label = String::from("bad\nlabel");
    assert_invalid(
        definition,
        SkinValidationError::LabelControlChar { ch: '\n' },
    );

    let mut definition = valid();
    definition.menu_labels = Vec::new();
    assert_invalid(definition, SkinValidationError::EmptyMenuLabels);

    let mut definition = valid();
    definition.menu_labels = vec![String::from("File"); MAX_MENU_LABELS + 1];
    assert_invalid(
        definition,
        SkinValidationError::TooManyMenuLabels {
            count: MAX_MENU_LABELS + 1,
            max: MAX_MENU_LABELS,
        },
    );

    let mut definition = valid();
    definition.menu_labels = vec![String::from("File"), String::from(" ")];
    assert_invalid(definition, SkinValidationError::EmptyMenuLabel { index: 1 });

    let mut definition = valid();
    definition.menu_labels = vec!["x".repeat(MAX_MENU_LABEL_LEN + 1)];
    assert_invalid(
        definition,
        SkinValidationError::MenuLabelTooLong {
            index: 0,
            len: MAX_MENU_LABEL_LEN + 1,
            max: MAX_MENU_LABEL_LEN,
        },
    );

    let mut definition = valid();
    definition.menu_labels = vec![String::from("File"), String::from("Ed\tit")];
    assert_invalid(
        definition,
        SkinValidationError::MenuLabelControlChar { index: 1, ch: '\t' },
    );
}
