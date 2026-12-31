// SPDX-License-Identifier: GPL-3.0-or-later

//! Deterministic registry listing order.

use corvnox_skins::SkinRegistry;

use super::definition::custom_definition;

#[test]
fn list_is_deterministic_and_keeps_builtins_first() {
    let mut registry = SkinRegistry::builtin();
    let names = |registry: &SkinRegistry| -> Vec<String> {
        registry
            .list()
            .iter()
            .map(|definition| definition.name.clone())
            .collect()
    };
    assert_eq!(
        names(&registry),
        vec![
            String::from("macos-terminal"),
            String::from("iterm2"),
            String::from("kitty"),
            String::from("powershell"),
        ]
    );
    assert_eq!(registry, SkinRegistry::default());

    let mut zeta = custom_definition();
    zeta.name = String::from("zeta");
    let mut alpha = custom_definition();
    alpha.name = String::from("alpha");
    registry.register(zeta).expect("zeta");
    registry.register(alpha).expect("alpha");

    let first = names(&registry);
    assert_eq!(
        first,
        vec![
            String::from("macos-terminal"),
            String::from("iterm2"),
            String::from("kitty"),
            String::from("powershell"),
            String::from("zeta"),
            String::from("alpha"),
        ]
    );
    assert_eq!(names(&registry), first);
}
