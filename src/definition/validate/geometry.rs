// SPDX-License-Identifier: GPL-3.0-or-later

//! Geometry bounds and consistency validation.

use crate::definition::error::SkinValidationError as Error;
use crate::definition::limits::{MAX_LOGICAL_DIMENSION, MAX_TITLE_SCALE};
use crate::definition::model::SkinDefinition;

pub(super) fn validate_geometry(definition: &SkinDefinition) -> Result<(), Error> {
    let titlebar = definition.titlebar;
    if titlebar.height == 0 {
        return Err(Error::ZeroTitlebarHeight);
    }
    check_dimension("titlebar.height", titlebar.height)?;
    let controls = titlebar.controls;
    if controls.size == 0 {
        return Err(Error::ZeroControlSize);
    }
    check_dimension("titlebar.controls.size", controls.size)?;
    check_dimension("titlebar.controls.spacing", controls.spacing)?;
    check_dimension("titlebar.controls.margin", controls.margin)?;
    if titlebar.title_scale == 0 {
        return Err(Error::ZeroTitleScale);
    }
    if titlebar.title_scale > MAX_TITLE_SCALE {
        return Err(Error::DimensionTooLarge {
            field: "titlebar.title_scale",
            value: titlebar.title_scale,
            max: MAX_TITLE_SCALE,
        });
    }

    let tabs = definition.tabs;
    if tabs.height == 0 {
        return Err(Error::ZeroTabHeight);
    }
    check_dimension("tabs.height", tabs.height)?;
    if tabs.min_width == 0 {
        return Err(Error::ZeroTabMinWidth);
    }
    check_dimension("tabs.min_width", tabs.min_width)?;
    check_dimension("tabs.max_width", tabs.max_width)?;
    if tabs.max_width < tabs.min_width {
        return Err(Error::InvertedTabWidths {
            min: tabs.min_width,
            max: tabs.max_width,
        });
    }
    check_dimension("tabs.tab_gap", tabs.tab_gap)?;

    let spacing = definition.spacing;
    check_dimension("spacing.padding", spacing.padding)?;
    check_dimension("spacing.pane_gap", spacing.pane_gap)?;
    if spacing.pane_border == 0 {
        return Err(Error::ZeroPaneBorder);
    }
    check_dimension("spacing.pane_border", spacing.pane_border)?;
    check_dimension("spacing.focus_border", spacing.focus_border)?;
    if spacing.focus_border < spacing.pane_border {
        return Err(Error::InvertedBorderWidths {
            pane: spacing.pane_border,
            focus: spacing.focus_border,
        });
    }
    check_dimension("spacing.corner_radius", spacing.corner_radius)?;
    Ok(())
}

fn check_dimension(field: &'static str, value: u32) -> Result<(), Error> {
    if value > MAX_LOGICAL_DIMENSION {
        Err(Error::DimensionTooLarge {
            field,
            value,
            max: MAX_LOGICAL_DIMENSION,
        })
    } else {
        Ok(())
    }
}
