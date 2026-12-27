// SPDX-License-Identifier: GPL-3.0-or-later

//! Validation rules, style parsing and registry duplicate/capacity policies.

use corvnox_skins::{
    MAX_LOGICAL_DIMENSION, MAX_MENU_LABEL_LEN, MAX_MENU_LABELS, MAX_SKIN_LABEL_LEN,
    MAX_SKIN_NAME_LEN, MAX_TITLE_SCALE, RegistryError, SkinDefinition, SkinId, SkinRegistry,
    SkinValidationError,
};

fn valid() -> SkinDefinition {
    let mut definition = SkinDefinition::from(SkinId::Kitty);
    definition.name = String::from("custom");
    definition
}

fn assert_invalid(definition: SkinDefinition, expected: SkinValidationError) {
    assert_eq!(definition.validate(), Err(expected));
    let mut registry = SkinRegistry::builtin();
    assert_eq!(
        registry.register(definition),
        Err(RegistryError::Invalid(expected))
    );
    assert_eq!(registry.len(), 4);
}

#[test]
fn invalid_names_are_rejected_with_typed_errors() {
    let mut definition = valid();
    definition.name = String::new();
    assert_invalid(definition, SkinValidationError::EmptyName);

    let mut definition = valid();
    definition.name = "a".repeat(MAX_SKIN_NAME_LEN + 1);
    assert_invalid(
        definition,
        SkinValidationError::NameTooLong {
            len: MAX_SKIN_NAME_LEN + 1,
            max: MAX_SKIN_NAME_LEN,
        },
    );

    let mut definition = valid();
    definition.name = String::from("Bad");
    assert_invalid(
        definition,
        SkinValidationError::InvalidNameChar { index: 0, ch: 'B' },
    );

    let mut definition = valid();
    definition.name = String::from("bad name");
    assert_invalid(
        definition,
        SkinValidationError::InvalidNameChar { index: 3, ch: ' ' },
    );

    for name in ["-bad", "bad-"] {
        let mut definition = valid();
        definition.name = String::from(name);
        assert_invalid(
            definition,
            SkinValidationError::InvalidNameBoundary { ch: '-' },
        );
    }

    let mut definition = valid();
    definition.name = String::from("good-name_2");
    assert_eq!(definition.validate(), Ok(()));
}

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

#[test]
fn geometry_bounds_and_consistency_are_validated() {
    let mut definition = valid();
    definition.titlebar.height = 0;
    assert_invalid(definition, SkinValidationError::ZeroTitlebarHeight);

    let mut definition = valid();
    definition.titlebar.height = MAX_LOGICAL_DIMENSION + 1;
    assert_invalid(
        definition,
        SkinValidationError::DimensionTooLarge {
            field: "titlebar.height",
            value: MAX_LOGICAL_DIMENSION + 1,
            max: MAX_LOGICAL_DIMENSION,
        },
    );

    let mut definition = valid();
    definition.titlebar.controls.size = 0;
    assert_invalid(definition, SkinValidationError::ZeroControlSize);

    let mut definition = valid();
    definition.titlebar.title_scale = 0;
    assert_invalid(definition, SkinValidationError::ZeroTitleScale);

    let mut definition = valid();
    definition.titlebar.title_scale = MAX_TITLE_SCALE + 1;
    assert_invalid(
        definition,
        SkinValidationError::DimensionTooLarge {
            field: "titlebar.title_scale",
            value: MAX_TITLE_SCALE + 1,
            max: MAX_TITLE_SCALE,
        },
    );

    let mut definition = valid();
    definition.tabs.height = 0;
    assert_invalid(definition, SkinValidationError::ZeroTabHeight);

    let mut definition = valid();
    definition.tabs.min_width = 0;
    assert_invalid(definition, SkinValidationError::ZeroTabMinWidth);

    let mut definition = valid();
    definition.tabs.min_width = 200;
    definition.tabs.max_width = 100;
    assert_invalid(
        definition,
        SkinValidationError::InvertedTabWidths { min: 200, max: 100 },
    );

    let mut definition = valid();
    definition.spacing.pane_border = 0;
    assert_invalid(definition, SkinValidationError::ZeroPaneBorder);

    let mut definition = valid();
    definition.spacing.pane_border = 3;
    definition.spacing.focus_border = 2;
    assert_invalid(
        definition,
        SkinValidationError::InvertedBorderWidths { pane: 3, focus: 2 },
    );
}
