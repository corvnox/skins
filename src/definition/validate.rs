// SPDX-License-Identifier: GPL-3.0-or-later

//! Validation rules for owned skin definitions.

use crate::definition::error::SkinValidationError as Error;
use crate::definition::limits::{
    MAX_LOGICAL_DIMENSION, MAX_MENU_LABEL_LEN, MAX_MENU_LABELS, MAX_SKIN_LABEL_LEN,
    MAX_SKIN_NAME_LEN, MAX_TITLE_SCALE,
};
use crate::definition::model::SkinDefinition;

/// Validates a skin definition against all structural and bound rules.
pub(super) fn validate(definition: &SkinDefinition) -> Result<(), Error> {
    validate_name(&definition.name)?;
    validate_label(&definition.label)?;
    validate_menu_labels(&definition.menu_labels)?;
    validate_geometry(definition)?;
    Ok(())
}

fn validate_name(name: &str) -> Result<(), Error> {
    if name.is_empty() {
        return Err(Error::EmptyName);
    }
    if name.len() > MAX_SKIN_NAME_LEN {
        return Err(Error::NameTooLong {
            len: name.len(),
            max: MAX_SKIN_NAME_LEN,
        });
    }
    for (index, ch) in name.chars().enumerate() {
        let allowed = ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-' || ch == '_';
        if !allowed {
            return Err(Error::InvalidNameChar { index, ch });
        }
    }
    let first = name.chars().next().unwrap_or_default();
    let last = name.chars().next_back().unwrap_or_default();
    if !first.is_ascii_alphanumeric() {
        return Err(Error::InvalidNameBoundary { ch: first });
    }
    if !last.is_ascii_alphanumeric() {
        return Err(Error::InvalidNameBoundary { ch: last });
    }
    Ok(())
}

fn validate_label(label: &str) -> Result<(), Error> {
    if label.trim().is_empty() {
        return Err(Error::EmptyLabel);
    }
    if label.len() > MAX_SKIN_LABEL_LEN {
        return Err(Error::LabelTooLong {
            len: label.len(),
            max: MAX_SKIN_LABEL_LEN,
        });
    }
    for ch in label.chars() {
        if ch.is_control() {
            return Err(Error::LabelControlChar { ch });
        }
    }
    Ok(())
}

fn validate_menu_labels(labels: &[alloc::string::String]) -> Result<(), Error> {
    if labels.is_empty() {
        return Err(Error::EmptyMenuLabels);
    }
    if labels.len() > MAX_MENU_LABELS {
        return Err(Error::TooManyMenuLabels {
            count: labels.len(),
            max: MAX_MENU_LABELS,
        });
    }
    for (index, label) in labels.iter().enumerate() {
        if label.trim().is_empty() {
            return Err(Error::EmptyMenuLabel { index });
        }
        if label.len() > MAX_MENU_LABEL_LEN {
            return Err(Error::MenuLabelTooLong {
                index,
                len: label.len(),
                max: MAX_MENU_LABEL_LEN,
            });
        }
        for ch in label.chars() {
            if ch.is_control() {
                return Err(Error::MenuLabelControlChar { index, ch });
            }
        }
    }
    Ok(())
}

fn validate_geometry(definition: &SkinDefinition) -> Result<(), Error> {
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
