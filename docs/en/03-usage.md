# Usage — built-ins, custom skins and parsing

English | [Español](../es/03-usage.md) · [Index](00-index.md)

## Built-in skins (unchanged)

```rust
use corvnox_skins::{
    ModuleSet, SkinId, chrome_layout, default_modules, layout_tabs, menu_entries, profile,
};

let modules = default_modules(SkinId::Kitty);
let layout = chrome_layout(SkinId::Kitty, modules, true, 28, 1.0);
assert_eq!(layout.titlebar_height, 32);
let tabs = layout_tabs(800, 3, 0, &profile(SkinId::Kitty).tabs, 28, 1.0);
assert_eq!(tabs.len(), 3);
assert_eq!(menu_entries(SkinId::Kitty).len(), 19);
```

## Register a custom skin

Start from a built-in with `SkinDefinition::from(SkinId::Kitty)`, override
fields with owned data, validate, then register. The registry rejects invalid
or duplicate definitions without modifying existing entries.

```rust
use corvnox_skins::{
    RegistryError, SkinDefinition, SkinId, SkinRegistry, default_modules_from_flags,
};

fn demo(registry: &mut SkinRegistry) -> Result<(), RegistryError> {
    let mut skin = SkinDefinition::from(SkinId::Kitty);
    skin.name = String::from("aurora");
    skin.label = String::from("Aurora");
    skin.titlebar.height = 36;
    skin.titlebar.controls.side = "left".parse().expect("valid style");
    skin.titlebar.controls.style = "glyphs".parse().expect("valid style");
    skin.tabs.style = "flat".parse().expect("valid style");
    skin.tabs.accent = "bottom".parse().expect("valid style");
    skin.menu_enabled = true;
    skin.menu_labels = vec![
        String::from("File"),
        String::from("Edit"),
        String::from("Help"),
    ];
    skin.validate()?;
    registry.register(skin)?;
    Ok(())
}

let mut registry = SkinRegistry::builtin();
demo(&mut registry).expect("unique valid skin");
let modules = registry.default_modules("aurora").expect("registered");
assert_eq!(modules, default_modules_from_flags(true, false, false));
let layout = registry
    .chrome_layout("aurora", modules, true, 28, 1.0)
    .expect("layout");
assert_eq!(layout.titlebar_height, 36);
let tabs = registry
    .layout_tabs("aurora", 800, 2, 1, 36, 1.0)
    .expect("tabs");
assert_eq!(tabs.len(), 2);
assert_eq!(registry.menu_entries("aurora").map(<[_]>::len), Some(19));
assert_eq!(registry.list().len(), 5);
```

## Parsing user configuration

- Parse style strings with `.parse::<ControlSide>()`, `ControlStyle`,
  `TabStyle`, `AccentPosition`; accept `ParseStyleError` on unknown values.
- Persist canonical strings with `.to_string()` or `.as_str()`.
- Check `definition.validate()` to surface typed `SkinValidationError`s
  directly; `SkinValidationError` converts into `RegistryError::Invalid`.
- Handle `RegistryError::DuplicateName { name }` as an explicit conflict (no
  implicit override) and `CapacityReached { max }` at the 64-skin bound.
- Built-in names are reserved; built-in skins keep their menu order while
  custom skins use the canonical `MenuCommand::ALL` order.

## Security notes

Treat configuration as hostile input: bound text, reject control characters,
validate geometry ranges, and never bypass `SkinRegistry::register` checks.
This crate parses only passive data and performs no I/O, code execution,
network, filesystem or process access; the host owns trust prompts and
loading policy.
