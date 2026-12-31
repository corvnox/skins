// SPDX-License-Identifier: GPL-3.0-or-later

//! Validation rules for owned skin definitions.

mod geometry;
mod rules;
mod text;

pub(in crate::definition) use rules::validate;
