// SPDX-License-Identifier: GPL-3.0-or-later

//! Text field validation for names, labels and menu headings.

use crate::definition::error::SkinValidationError as Error;
use crate::definition::limits::{
    MAX_MENU_LABEL_LEN, MAX_MENU_LABELS, MAX_SKIN_LABEL_LEN, MAX_SKIN_NAME_LEN,
};

pub(super) fn validate_name(name: &str) -> Result<(), Error> {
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

pub(super) fn validate_label(label: &str) -> Result<(), Error> {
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

pub(super) fn validate_menu_labels(labels: &[alloc::string::String]) -> Result<(), Error> {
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
