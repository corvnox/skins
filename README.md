# corvnox-skins

Interchangeable terminal UI skins, chrome profiles and attachable/detachable UI
modules for Corvnox Terminal. A pure `no_std + alloc`, `unsafe`-free data and
geometry library with **zero dependencies**; the `window` application consumes
its values and owns all OS, window, renderer and font integration.

## Built-in skins

| `SkinId` | Label | Titlebar | Controls | Tabs | Default modules |
|---|---|---|---|---|---|
| `MacOsTerminal` | macOS Terminal | 28 px, centred title | traffic lights, left | rounded, soft/none accent | titlebar, tab bar, menu bar |
| `Iterm2` | iTerm2 | 30 px | glyphs, left | flat, separators, close | titlebar, tab bar, menu bar, status bar |
| `Kitty` (default) | kitty | 32 px | glyphs, right | compact, gaps, close | titlebar, tab bar |
| `PowerShell` | PowerShell | 32 px | glyphs, right | slanted, bottom accent, close | titlebar, tab bar, menu bar, status bar |

`SkinId` parses case-insensitive aliases (`macos`, `mac`, `macos-terminal`,
`terminal`, `iterm`, `iterm2`, `kitty`, `powershell`, `windows-terminal`, `wt`)
and cycles with `next`/`previous`.

## What is in the crate

- **Profiles** — `SkinId`, `profile`, `SkinProfile`, `TitlebarSpec`,
  `ControlsSpec`, `TabSpec`, `SpacingSpec` and style enums.
- **Modules** — `ModuleId`, `ModuleSet` (attach, detach, toggle, `with`, `iter`,
  `count`) and `default_modules(skin)`.
- **Chrome layout** — `chrome_layout(skin, modules, titlebar_mode_custom,
  tab_bar_height_config, scale)` returning physical heights and sidebar width.
- **Titlebar geometry** — `titlebar_buttons`, `button_rects`, `Rect`,
  `TitlebarButton`, `titlebar_drag_rect` and `titlebar_title_rect`.
- **Tab layout** — `layout_tabs` returning `TabSlot`s with scaled min/max widths
  and gaps.
- **Menu model** — flat actionable `MenuEntry` list per skin covering all
  `MenuCommand`s, including `Interface: Next skin` and `Modules: Tab bar`.

Geometry input dimensions (window width, bar height, tab height) are physical
pixels; logical profile metrics are scaled by the DPI factor. Invalid scales
(zero, negative, NaN, infinite) fall back to `1.0`, and all results saturate
instead of overflowing. Titlebar buttons shrink to avoid overflowing tiny
windows; drag and title rectangles never overlap buttons or each other.

## Layout

- `src/lib.rs` — public re-exports and crate docs.
- `src/skin.rs` — `SkinId` and built-in profiles.
- `src/modules.rs` — module ids, bitset and default module sets.
- `src/geometry.rs` — rects, chrome/titlebar/tab layout helpers.
- `src/menu.rs` — menu commands, entries and per-skin ordering.
- `src/scale.rs` — internal DPI normalization/rounding.
- `tests/` — profile, module, layout, titlebar, tab and menu integration tests.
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
