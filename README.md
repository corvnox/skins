# corvnox-skins

Interchangeable terminal UI skins, custom skin definitions, chrome profiles and
attachable/detachable UI modules for Corvnox Terminal. A pure `no_std + alloc`,
`unsafe`-free data and geometry library with **zero dependencies**; the
`window` application consumes its values and owns all OS, window, renderer and
font integration.

## Built-in skins
| `SkinId` | Label | Titlebar | Controls | Tabs | Default modules |
|---|---|---|---|---|---|
| `MacOsTerminal` | macOS Terminal | 28 px, centred title | traffic lights, left | rounded, no accent | titlebar, tab bar, menu bar |
| `Iterm2` | iTerm2 | 30 px | glyphs, left | flat, separators, bottom indicator, close | titlebar, tab bar, menu bar, status bar |
| `Kitty` (default) | kitty | 32 px | glyphs, right | compact, gaps, bottom indicator, close | titlebar, tab bar |
| `PowerShell` | PowerShell | 32 px | glyphs, right | slanted, bottom accent, close | titlebar, tab bar, menu bar, status bar |

`SkinId` parses case-insensitive aliases (`macos`, `mac`, `macos-terminal`,
`terminal`, `iterm`, `iterm2`, `kitty`, `powershell`, `windows-terminal`, `wt`)
and cycles with `next`/`previous`. Built-ins remain the base API: `profile`,
`chrome_layout`, `layout_tabs`, `titlebar_buttons`, `default_modules` and
`menu_entries` are unchanged.

## Custom skins and registry
`SkinDefinition` (alias `CustomSkinProfile`) is an owned, data-driven skin:
`name`, `label`, `titlebar`, `tabs`, `spacing`, module flags and `menu_labels`.
`validate()` returns typed `SkinValidationError`s; style enums (`ControlSide`,
`ControlStyle`, `TabStyle`, `AccentPosition`) implement `FromStr`/`Display`.
`SkinRegistry` starts with the four built-ins, appends custom skins, rejects
duplicates (including built-ins) explicitly, and is bounded to
`MAX_REGISTRY_SKINS` (64 total). Lookups (`default_modules`, `chrome_layout`,
`titlebar_buttons`, `layout_tabs`, `menu_entries`, `profile`) work for both
built-in and custom skins.

```rust
use corvnox_skins::{SkinDefinition, SkinId, SkinRegistry};

let mut registry = SkinRegistry::builtin();
let mut skin = SkinDefinition::from(SkinId::Kitty);
skin.name = String::from("aurora");
skin.label = String::from("Aurora");
skin.titlebar.height = 36;
skin.titlebar.controls.side = "left".parse().expect("valid style");
skin.tabs.style = "flat".parse().expect("valid style");
skin.validate().expect("valid definition");
registry.register(skin).expect("unique custom skin");

let modules = registry.default_modules("aurora").expect("registered");
let layout = registry
    .chrome_layout("aurora", modules, true, 28, 1.0)
    .expect("layout");
assert_eq!(layout.titlebar_height, 36);
assert!(registry.menu_entries("aurora").is_some());
```

## What is in the crate
- **Profiles** — `SkinId`, `profile`, `SkinProfile`, `TitlebarSpec`,
  `ControlsSpec`, `TabSpec`, `SpacingSpec`; style enums with parsing/display.
- **Custom definitions** — `SkinDefinition`/`CustomSkinProfile`, limits and
  `SkinValidationError`, conversions from `SkinId`/`SkinProfile`.
- **Registry** — `SkinRegistry`, `RegistryError`, shared lookup helpers for
  modules, chrome, titlebar buttons, tabs and menus.
- **Modules** — `ModuleId`, `ModuleSet`, `default_modules(skin)` and
  `default_modules_from_flags(menu, status, sidebar)`.
- **Geometry** — `chrome_layout`, `chrome_layout_with_height`, `Rect`,
  `TitlebarButton`, `titlebar_buttons`, `button_rects`, drag/title rects,
  `TabSlot`, `layout_tabs`.
- **Menu** — flat `MenuEntry` list per skin covering all `MenuCommand`s.
  Geometry inputs are physical pixels; logical metrics scale by DPI; invalid
  scales fall back to `1.0` and results saturate instead of overflowing.

## Layout
- `src/lib.rs` — explicit public re-exports and crate docs.
- `src/style/` — style enums with `FromStr`/`Display`.
- `src/skin/` — `SkinId`, specs, built-in profiles split per skin.
- `src/modules/` — module ids, bitset, default module helpers.
- `src/geometry/` — rects, chrome, titlebar and tab layout helpers.
- `src/menu/` — commands, entries and per-skin ordering.
- `src/definition/` — `SkinDefinition`, validation, limits and errors.
- `src/registry/` — bounded registry storage, lookups and errors.
- `src/scale.rs` — internal DPI normalization/rounding.
- `tests/` — built-in, custom, validation, style and no_std contract tests.
- `docs/` — bilingual documentation.

## Build and test

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Documentation

[`docs/README.md`](docs/README.md):
[English index](docs/en/00-index.md) · [Índice en español](docs/es/00-index.md).

## License

Code: GPL-3.0-or-later (`LICENSE`, `NOTICE`). Docs: CC-BY-SA-4.0 unless stated
otherwise; code snippets inherit GPL-3.0-or-later.
