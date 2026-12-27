# Compilación y estructura

[English](../en/02-build.md) | Español · [Índice](00-index.md)

## Restricciones

- `no_std + alloc` puro, `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`.
- Cero crates externos: sin `[dependencies]`, dev-dependencies ni build scripts.
- Toolchain Rust fijada a `1.100.0` en `rust-toolchain.toml`.
- Sin tipos de sistema operativo, ventanas, renderizador, entrada ni fuentes;
  la app `window` posee los hosts.
- La API pública usa solo reexportaciones explícitas en `src/lib.rs`; sin
  globs.

## Árbol RFMT

El crate sigue Responsibility-First Modular Tree; los `mod.rs` son solo
cableado y cada archivo fuente apunta a <=200 líneas.

```text
src/
├── lib.rs                    entrada: módulos + reexportaciones explícitas
├── scale.rs                  normalización/redondeo DPI
├── style/                    enums de estilo + FromStr/Display
│   ├── mod.rs
│   ├── error.rs              ParseStyleError + comparador
│   ├── controls.rs           ControlSide, ControlStyle
│   └── tabs.rs               TabStyle, AccentPosition
├── skin/                     identificadores y datos estáticos incorporados
│   ├── mod.rs
│   ├── id.rs                 SkinId, ParseSkinError
│   ├── spec.rs               specs de controles/título/pestañas/espaciado
│   ├── profile.rs            despacho profile(SkinId)
│   └── builtin/              constantes por skin, etiquetas, mod.rs cableado
├── modules/                  ModuleId, ModuleSet, módulos por defecto
├── menu/                     MenuCommand, MenuEntry, órdenes por skin
├── geometry/                 Rect, chrome, título, pestañas
│   ├── mod.rs
│   ├── rect.rs
│   ├── chrome.rs
│   ├── tabs.rs
│   └── titlebar/             botones + regiones de arrastre/título
├── definition/               modelo propio de skin
│   ├── mod.rs
│   ├── model.rs              SkinDefinition, CustomSkinProfile, puentes
│   ├── limits.rs             límites públicos
│   ├── error.rs              SkinValidationError
│   └── validate.rs           reglas de validación
└── registry/                 registro de incorporados + propios
    ├── mod.rs
    ├── store.rs              almacenamiento acotado, register/get/list
    ├── lookup.rs             consultas compartidas de diseño/menú/módulos
    └── error.rs              RegistryError
```

Las pruebas siguen responsabilidades en `tests/`: perfiles incorporados,
módulos/diseño, título, pestañas, menú, registro propio, validación/política,
análisis de estilos y el contrato estático no_std.

## Controles de calidad

Ejecutar desde `skins/`:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

CI (`.github/workflows/ci.yml`) ejecuta los mismos tres comandos en push y
pull requests con Rust `1.100.0`, rustfmt y clippy. El atributo `#![no_std]`
y `tests/no_std_contract.rs` protegen el contrato no_std/alloc, sin unsafe y
cero dependencias. Las doc tests de `src/lib.rs` cubren uso incorporado y
registro propio.

## Límites

No añadir renderizado, ventanas, sistema de archivos, red, procesos,
portapapeles ni persistencia aquí. Las definiciones propias son datos pasivos
validados por este crate; los hosts deciden confianza, rutas de carga e
integración. Los cambios en el repositorio `window` quedan fuera de alcance.
