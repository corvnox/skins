# corvnox-skins — index

English | [Español](../es/00-index.md) · [Docs root](../README.md)

## Purpose

`corvnox-skins` provides interchangeable terminal UI skins and attachable or
detachable UI modules for Corvnox Terminal. It is a pure `no_std + alloc`
data and geometry library: `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`,
zero dependencies, and no OS, window, renderer, input or font types.

The `window` application reads these values and owns all drawing, window
management, input routing and persistence.

## Documents

1. [Specification](01-specification.md) — built-ins, custom model, validation,
   style encoding, registry policy and shared geometry bridges.
2. [Build](02-build.md) — toolchain, RFMT layout, quality gates and tests.
3. [Usage](03-usage.md) — built-in examples, custom registration and parsing.
4. [Requirements](04-requirements.md) — functional, safety and test matrix.

## Public API

- Built-in `SkinId` (`MacOsTerminal`, `Iterm2`, `Kitty`, `PowerShell`) with
  `ALL`, `as_str`, `label`, `next`, `previous`, `Default` (`Kitty`), `FromStr`
  aliases and `Display`; `profile(skin) -> SkinProfile`.
- Reusable specs: `TitlebarSpec`, `ControlsSpec`, `TabSpec`, `SpacingSpec`.
- Style enums with `FromStr`/`Display`: `ControlSide`, `ControlStyle`,
  `TabStyle`, `AccentPosition`, with `ParseStyleError`.
- Custom model: owned `SkinDefinition` (alias `CustomSkinProfile`), validation
  via `validate()`, typed `SkinValidationError`, and public bound constants.
- Registry: `SkinRegistry::builtin`, `register`, `get`, `profile`, `list`,
  `contains`, `len`, `default_modules`, `chrome_layout`, `titlebar_buttons`,
  `layout_tabs`, `menu_entries`, with `RegistryError`.
- Modules: `ModuleId`, `ModuleSet`, `default_modules(skin)` and
  `default_modules_from_flags(menu, status, sidebar)`.
- Geometry: `ChromeLayout`, `chrome_layout`, `chrome_layout_with_height`,
  `Rect`, `TitlebarButton`, `titlebar_buttons`, `button_rects`,
  `titlebar_drag_rect`, `titlebar_title_rect`, `TabSlot`, `layout_tabs`.
- Menu: `MenuCommand`, `MenuEntry`, `menu_entries(skin)`.

## Built-in profiles

| Skin | Titlebar | Controls | Tabs | Menu | Status | Sidebar |
|---|---|---|---|---|---|---|
| macOS Terminal | 28 px, title centred | traffic lights, left | MacRounded, no accent | yes | no | no |
| iTerm2 | 30 px | glyphs, left | ItermFlat, separators, bottom indicator, close | yes | yes | no |
| kitty | 32 px | glyphs, right | KittyCompact, gaps, bottom indicator, close | no | no | no |
| PowerShell | 32 px | glyphs, right | WindowsSlanted, bottom accent, close | yes | yes | no |

`default_modules` always attaches the titlebar and tab bar, then the menu bar
and status bar when the profile enables them. The sidebar is opt-in for every
built-in skin. kitty is the default `SkinId`, and its default titlebar height
of 32 px preserves the existing `window` geometry.

## Geometry rules

- Window width, bar height and tab height arguments are physical pixels;
  logical profile values scale by the DPI factor and round to nearest.
- Non-finite or non-positive scales fall back to `1.0`; oversized values
  saturate at `u32::MAX`.
- Titlebar controls are ordered `[Minimize, Maximize, Close]` left to right.
  Spacing shrinks first, then button size, so tiny windows never overflow.
- Drag and title rectangles span the bar height, avoid buttons, and are
  disjoint. A hidden title has zero width.
- Tab slots clamp usable width to `[min_width, max_width]` with scaled
  `tab_gap`; dense strips may overflow for the host to clip or scroll.
- `chrome_layout` uses the skin titlebar height only in custom mode with the
  titlebar module attached; menu/status/sidebar are 24/22/200 logical px.

## Build and test

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## License

- Code: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentation: `CC-BY-SA-4.0` unless stated otherwise; code snippets inherit
  `GPL-3.0-or-later`.
