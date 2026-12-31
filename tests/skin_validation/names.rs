// SPDX-License-Identifier: GPL-3.0-or-later

//! Skin name validation rules.

use corvnox_skins::{MAX_SKIN_NAME_LEN, SkinValidationError};

use super::definition::{assert_invalid, valid};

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
