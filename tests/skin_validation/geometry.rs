// SPDX-License-Identifier: GPL-3.0-or-later

//! Geometry bounds and consistency validation rules.

use corvnox_skins::{MAX_LOGICAL_DIMENSION, MAX_TITLE_SCALE, SkinValidationError};

use super::definition::{assert_invalid, valid};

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
