# Requirements and quality gates

English | [Español](../es/04-requirements.md) · [Index](00-index.md)

## Functional requirements

1. Existing public API and behavior stay intact: `SkinId` enum built-ins,
   `profile(SkinId)`, `chrome_layout(SkinId, ...)`, `layout_tabs`,
   `titlebar_buttons`/`button_rects`/drag/title, `default_modules`,
   `menu_entries`, modules and all existing tests.
2. Owned `SkinDefinition` models arbitrary custom skins with `String`/`Vec`
   fields for name, label, titlebar, tabs, spacing, module defaults and menu
   labels; `CustomSkinProfile` is a convenience alias.
3. Validation returns typed `SkinValidationError` values for empty/oversized
   names, labels and menu labels, control characters, invalid name characters,
   bounded counts, geometry bounds and inverted width/border rules.
4. Style enums `ControlSide`, `ControlStyle`, `TabStyle`, `AccentPosition`
   implement `FromStr` and `Display` with stable canonical strings and aliases.
5. `SkinRegistry` holds built-ins plus custom definitions, rejects duplicates
   (including built-ins) with an explicit error, enforces a bounded capacity,
   and offers deterministic `list`, `get`/`profile`, module/chrome/button/tab
   layout and menu lookups for both kinds of skin.
6. Geometry and menu logic stay shared through bridges
   `chrome_layout_with_height`, `default_modules_from_flags`, existing helpers
   and `From<SkinId>`/`From<&SkinProfile>` conversions.

## Non-functional requirements

- Pure `no_std + alloc`; `#![forbid(unsafe_code)]`; `#![warn(missing_docs)]`.
- Zero dependencies (no `[dependencies]`, dev or build dependencies).
- RFMT structure: responsibility folders, `mod.rs` wiring only, explicit
  re-exports in `lib.rs`, source files targeting <=200 lines.
- Deterministic results independent of iteration order; no hidden global state.
- Bilingual docs with EN/ES path parity, relative links and <=100 lines/file.

## Security and robustness

- All custom definitions are untrusted until validated; registration validates
  before storing and leaves the registry unchanged on any error.
- Text is bounded and control characters are rejected to prevent injection or
  spoofed labels; names are restricted to lowercase ASCII identifiers.
- Geometry dimensions are bounded and inconsistent specs are rejected before
  layout; existing layout functions remain saturating and DPI-safe.
- No ambient filesystem, network, process or code execution: the crate is
  passive data/geometry only; hosts own trust prompts and persistence.
- Duplicate policy is explicit error (no override); capacity is bounded at 64
  skins including the four built-ins.

## Test matrix

- `tests/custom_skins.rs`: custom registration, geometry/tabs/buttons/menu
  through the registry, built-in parity, deterministic order, bridges.
- `tests/skin_validation.rs`: invalid names/labels/menu/geometry, style
  enums via aliases, duplicate rejection, capacity bound, unchanged registry.
- `tests/style_parsing.rs`: `FromStr`/`Display` round-trips for all enums.
- `tests/no_std_contract.rs`: no_std/unsafe-forbid/zero-dependency contract.
- Existing `skins_profiles`, `menu`, `modules_layout`, `tab_layout`,
  `titlebar_geometry` suites must keep passing unchanged.

## Definition of done

From `skins/`:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

All commands pass, doctests pass, every documentation file is <=100 lines,
and EN/ES documentation paths mirror each other with valid relative links.
