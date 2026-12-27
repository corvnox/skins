# Specification — skins, custom definitions and registry

English | [Español](../es/01-specification.md) · [Index](00-index.md)

## Base and extension layers

Built-in skins remain the base: `SkinId` (`MacOsTerminal`, `Iterm2`, `Kitty`,
`PowerShell`), `profile(SkinId)`, `chrome_layout(SkinId, ...)`,
`layout_tabs`, `titlebar_buttons`, `default_modules`, `menu_entries` and all
existing profiles/tests stay unchanged. Custom skins are declarative,
data-driven values with no executable code.

## Owned custom model

`SkinDefinition` (alias `CustomSkinProfile`) owns all text and collections:

| Field | Type | Meaning |
|---|---|---|
| `name` | `String` | stable lowercase machine id |
| `label` | `String` | human-readable menu/settings name |
| `titlebar` | `TitlebarSpec` | height, controls, mixes, title scale |
| `tabs` | `TabSpec` | tab style, widths, height, gap, accent, mixes |
| `spacing` | `SpacingSpec` | padding, gaps, borders, corner radius |
| `menu_enabled` / `status_enabled` / `sidebar_enabled` | `bool` | default modules |
| `menu_labels` | `Vec<String>` | top-level menu-bar headings |

Bridges: `SkinDefinition::from(SkinId)`, `from(&SkinProfile)` and
`from(SkinProfile)` convert built-ins to owned form. `validate()` runs the
same rules the registry enforces on registration.

## Validation and bounds

Validation is pure and returns `SkinValidationError` (Copy, Eq, implements
`Display` and `core::error::Error`). Limits are public constants:

- `name`: 1..=`MAX_SKIN_NAME_LEN` (64) bytes, ASCII `[a-z0-9_-]`, starts and
  ends alphanumeric. Rejects empty, too long, uppercase/space/control chars
  and boundary `-`/`_`.
- `label`: non-empty after trim, <=`MAX_SKIN_LABEL_LEN` (80) bytes, no
  control characters.
- `menu_labels`: count 1..=`MAX_MENU_LABELS` (32); each non-empty after trim,
  <=`MAX_MENU_LABEL_LEN` (48) bytes, no control characters.
- geometry: logical dimensions <=`MAX_LOGICAL_DIMENSION` (4096);
  `title_scale` 1..=`MAX_TITLE_SCALE` (16); titlebar/control/tab/pane-border
  sizes non-zero; `tabs.max_width >= tabs.min_width`;
  `spacing.focus_border >= spacing.pane_border`.

## Style encoding

`ControlSide`, `ControlStyle`, `TabStyle` and `AccentPosition` implement
`FromStr` (`ParseStyleError`) and `Display`. Parsing trims ASCII whitespace
and matches aliases case-insensitively; `Display` emits canonical kebab-case:

| Enum | Canonical values | Accepted aliases |
|---|---|---|
| `ControlSide` | `left`, `right` | — |
| `ControlStyle` | `traffic-lights`, `glyphs`, `dots` | `traffic_lights`, `traffic`, `glyph`, `dot` |
| `TabStyle` | `mac-rounded`, `iterm-flat`, `kitty-compact`, `windows-slanted` | underscore forms, `mac`, `rounded`, `iterm`, `flat`, `kitty`, `compact`, `windows`, `slanted` |
| `AccentPosition` | `none`, `top`, `bottom` | — |

`as_str()` returns the same canonical string on each enum.

## Registry

`SkinRegistry::builtin()` seeds the four built-ins in `SkinId::ALL` order.
`register(def) -> Result<(), RegistryError>` validates first, then rejects
duplicates, then enforces `MAX_REGISTRY_SKINS` (64, including built-ins).
Error variants: `Invalid(SkinValidationError)`, `DuplicateName { name }`,
`CapacityReached { max }`. Failed calls leave the registry unchanged.

Policy: explicit error, never implicit override. Built-in names cannot be
replaced; custom names are unique. `list()` is deterministic (built-ins then
registration order), `get(name)`/`profile(name)` do exact case-sensitive
lookup, and `contains`, `len`, `is_empty` inspect membership.

Lookups for both built-in and custom skins: `default_modules`, `chrome_layout`,
`titlebar_buttons`, `layout_tabs`, `menu_entries`. Built-ins keep their
skin-specific menu order; custom skins use the canonical `MenuCommand::ALL`
order. Shared geometry is reused through `chrome_layout_with_height`,
`default_modules_from_flags`, `layout_tabs`, `titlebar_buttons` and
`menu_entries` — no geometry or menu logic is duplicated.
