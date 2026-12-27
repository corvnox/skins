# Uso — incorporados, skins propios y análisis

[English](../en/03-usage.md) | Español · [Índice](00-index.md)

## Skins incorporados (sin cambios)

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

## Registrar un skin propio

Partir de un incorporado con `SkinDefinition::from(SkinId::Kitty)`, sobrescribir
campos con datos propios, validar y registrar. El registro rechaza
definiciones inválidas o duplicadas sin modificar las entradas existentes.

```rust
use corvnox_skins::{
    RegistryError, SkinDefinition, SkinId, SkinRegistry, default_modules_from_flags,
};

fn demo(registry: &mut SkinRegistry) -> Result<(), RegistryError> {
    let mut skin = SkinDefinition::from(SkinId::Kitty);
    skin.name = String::from("aurora");
    skin.label = String::from("Aurora");
    skin.titlebar.height = 36;
    skin.titlebar.controls.side = "left".parse().expect("estilo válido");
    skin.titlebar.controls.style = "glyphs".parse().expect("estilo válido");
    skin.tabs.style = "flat".parse().expect("estilo válido");
    skin.tabs.accent = "bottom".parse().expect("estilo válido");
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
demo(&mut registry).expect("skin único válido");
let modules = registry.default_modules("aurora").expect("registrado");
assert_eq!(modules, default_modules_from_flags(true, false, false));
let layout = registry
    .chrome_layout("aurora", modules, true, 28, 1.0)
    .expect("diseño");
assert_eq!(layout.titlebar_height, 36);
let tabs = registry
    .layout_tabs("aurora", 800, 2, 1, 36, 1.0)
    .expect("pestañas");
assert_eq!(tabs.len(), 2);
assert_eq!(registry.menu_entries("aurora").map(<[_]>::len), Some(19));
assert_eq!(registry.list().len(), 5);
```

## Análisis de configuración de usuario

- Analizar estilos con `.parse::<ControlSide>()`, `ControlStyle`, `TabStyle`,
  `AccentPosition`; manejar `ParseStyleError` en valores desconocidos.
- Persistir cadenas canónicas con `.to_string()` o `.as_str()`.
- Llamar a `definition.validate()` para exponer `SkinValidationError`; se
  convierte en `RegistryError::Invalid`.
- Manejar `RegistryError::DuplicateName { name }` como conflicto explícito
  (sin sobrescritura) y `CapacityReached { max }` en el límite de 64 skins.
- Los nombres incorporados están reservados; conservan su orden de menú y los
  propios usan el orden canónico de `MenuCommand::ALL`.

## Notas de seguridad

Tratar la configuración como entrada hostil: acotar texto, rechazar caracteres
de control, validar rangos de geometría y no saltar las comprobaciones de
`SkinRegistry::register`. Este crate solo analiza datos pasivos y no hace
E/S, ejecución de código, red, sistema de archivos ni procesos; el host posee
los avisos de confianza y la política de carga.
