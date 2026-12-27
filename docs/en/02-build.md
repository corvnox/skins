# Build and structure

English | [Español](../es/02-build.md) · [Index](00-index.md)

## Constraints

- Pure `no_std + alloc`, `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`.
- Zero external crates: no `[dependencies]`, dev-dependencies or build scripts.
- Rust toolchain pinned to `1.100.0` in `rust-toolchain.toml`.
- No OS, window, renderer, input or font types; the `window` app owns hosts.
- Public API is explicit re-exports only in `src/lib.rs`; no globs.

## RFMT layout

The crate follows Responsibility-First Modular Tree; `mod.rs` files are wiring
only and every source file targets <=200 lines.

```text
src/
├── lib.rs                    entry: module wiring + explicit re-exports
├── scale.rs                  DPI normalization/rounding
├── style/                    style enums + FromStr/Display
│   ├── mod.rs
│   ├── error.rs              ParseStyleError + matcher
│   ├── controls.rs           ControlSide, ControlStyle
│   └── tabs.rs               TabStyle, AccentPosition
├── skin/                     built-in skin identifiers and static data
│   ├── mod.rs
│   ├── id.rs                 SkinId, ParseSkinError
│   ├── spec.rs               controls/titlebar/tab/spacing/profile specs
│   ├── profile.rs            profile(SkinId) dispatch
│   └── builtin/              per-skin constants, labels, wiring only mod.rs
├── modules/                  ModuleId, ModuleSet, default module helpers
├── menu/                     MenuCommand, MenuEntry, per-skin orderings
├── geometry/                 Rect, chrome, titlebar, tab geometry
│   ├── mod.rs
│   ├── rect.rs
│   ├── chrome.rs
│   ├── tabs.rs
│   └── titlebar/             buttons + drag/title regions
├── definition/               owned custom skin model
│   ├── mod.rs
│   ├── model.rs              SkinDefinition, CustomSkinProfile, bridges
│   ├── limits.rs             public bounds
│   ├── error.rs              SkinValidationError
│   └── validate.rs           validation rules
└── registry/                 built-in + custom registry
    ├── mod.rs
    ├── store.rs              bounded storage, register/get/list
    ├── lookup.rs             shared layout/menu/module lookups
    └── error.rs              RegistryError
```

Tests follow responsibilities in `tests/`: built-in profiles, modules/layout,
titlebar, tabs, menu, custom registration, validation/policy, style parsing
and the static no_std contract check.

## Quality gates

Run from `skins/`:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

CI (`.github/workflows/ci.yml`) runs the same three commands on push and pull
requests with Rust `1.100.0`, rustfmt and clippy. The crate's `#![no_std]`
attribute and `tests/no_std_contract.rs` guard the no_std/alloc, unsafe-free,
zero-dependency contract. Doc tests in `src/lib.rs` cover built-in and custom
registry usage.

## Boundaries

Do not add rendering, windowing, filesystem, network, process, clipboard or
persistence code here. Custom definitions are passive data validated by this
crate; hosts decide trust prompts, loading paths and integration policy.
Window repository changes are out of scope for this repository.
