// SPDX-License-Identifier: GPL-3.0-or-later

//! Static contract checks for the pure no_std, unsafe-free, zero-dependency crate.

use corvnox_skins::{SkinDefinition, SkinId};

const CARGO: &str = include_str!("../Cargo.toml");
const LIB: &str = include_str!("../src/lib.rs");

#[test]
fn crate_keeps_no_std_unsafe_forbid_and_zero_dependency_contracts() {
    assert!(LIB.contains("#![no_std]"));
    assert!(LIB.contains("#![forbid(unsafe_code)]"));
    assert!(LIB.contains("#![warn(missing_docs)]"));
    assert!(LIB.contains("extern crate alloc;"));
    assert!(
        !CARGO.contains("[dependencies]"),
        "crate must stay dependency-free"
    );
    assert!(!CARGO.contains("[build-dependencies]"));
    assert!(!CARGO.contains("[dev-dependencies]"));
}

#[test]
fn owned_definition_works_without_std_types_in_its_api() {
    let definition = SkinDefinition::from(SkinId::PowerShell);
    assert_eq!(definition.validate(), Ok(()));
    assert!(!definition.name.is_empty());
    assert!(!definition.menu_labels.is_empty());
}
