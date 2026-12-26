# corvnox-skins — index

English | [Español](../es/00-index.md) · [Docs root](../README.md)

## Purpose

`corvnox-skins` provides interchangeable terminal UI skins and attachable or
detachable UI modules for Corvnox Terminal. It is a pure `no_std + alloc`
data and geometry library: `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`,
zero dependencies, and no OS, window, renderer, input or font types.

The `window` application reads these values and owns all drawing, window
management, input routing and persistence.

## Public API

- `SkinId` (`MacOsTerminal`, `Iterm2`, `Kitty`, `PowerShell`) with `ALL`,
  `as_str`, `label`, `next`, `previous`, `Default` (`Kitty`), `FromStr`
  aliases (`macos`, `mac`, `macos-terminal`, `terminal`, `iterm`, `iterm2`,
  `kitty`, `powershell`, `windows-terminal`, `wt`) and `Display`.
- `profile(skin) -> SkinProfile` containing `TitlebarSpec`, `ControlsSpec`,
  `TabSpec`, `SpacingSpec`, module flags and `menu_labels`.
- `ModuleId` (`Titlebar`, `TabBar`, `MenuBar`, `StatusBar`, `Sidebar`),
  `ModuleSet` (bitset: `EMPTY`, `ALL`, `contains`, `attach`, `detach`,
  `toggle`, `with`, `iter`, `count`) and `default_modules(skin)`.
- `ChromeLayout` and `chrome_layout(skin, modules, titlebar_mode_custom,
  tab_bar_height_config, scale)`.
- `Rect`, `TitlebarButton`, `titlebar_buttons`, `button_rects`,
  `titlebar_drag_rect`, `titlebar_title_rect`.
- `TabSlot` and `layout_tabs(window_width, count, active, spec, height, scale)`.
- `MenuCommand`, `MenuEntry` and `menu_entries(skin)`.

## Built-in profiles

| Skin | Titlebar | Controls | Tabs | Menu | Status | Sidebar |
|---|---|---|---|---|---|---|
| macOS Terminal | 28 px, title centred | traffic lights, left | MacRounded, no accent | yes | no | no |
| iTerm2 | 30 px | glyphs, left | ItermFlat, separators, close | yes | yes | no |
| kitty | 32 px | glyphs, right | KittyCompact, gaps, close | no | no | no |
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
  Left controls start at `margin`; right controls end at
  `window_width - margin`. Spacing shrinks first, then button size, so tiny
  windows never overflow.
- The drag and title rectangles span the bar height, avoid buttons, and are
  disjoint from each other. A hidden title has zero width and leaves the free
  area to the drag rectangle.
- Tab slots use the usable width per tab clamped to
  `[min_width, max_width]`, with scaled `tab_gap` between consecutive slots.
  Widths stop shrinking at `min_width`, so very dense strips may overflow for
  the host to clip or scroll.
- `chrome_layout` uses the skin titlebar height only in custom titlebar mode
  with the titlebar module attached; menu bar, status bar and sidebar are
  24 px, 22 px and 200 px logically when attached.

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
