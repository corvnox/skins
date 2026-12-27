# Especificación — skins, definiciones propias y registro

[English](../en/01-specification.md) | Español · [Índice](00-index.md)

## Capas base y extensión

Los skins incorporados siguen siendo la base: `SkinId` (`MacOsTerminal`,
`Iterm2`, `Kitty`, `PowerShell`), `profile(SkinId)`, `chrome_layout(SkinId,
...)`, `layout_tabs`, `titlebar_buttons`, `default_modules`, `menu_entries` y
todos los perfiles/pruebas existentes no cambian. Los skins propios son
valores declarativos orientados a datos, sin código ejecutable.

## Modelo propio con dueño

`SkinDefinition` (alias `CustomSkinProfile`) posee todo el texto y las
colecciones:

| Campo | Tipo | Significado |
|---|---|---|
| `name` | `String` | id de máquina estable en minúsculas |
| `label` | `String` | nombre legible para menús/ajustes |
| `titlebar` | `TitlebarSpec` | altura, controles, mezclas, escala de título |
| `tabs` | `TabSpec` | estilo, anchos, altura, hueco, acento, mezclas |
| `spacing` | `SpacingSpec` | relleno, huecos, bordes, radio de esquina |
| `menu_enabled` / `status_enabled` / `sidebar_enabled` | `bool` | módulos por defecto |
| `menu_labels` | `Vec<String>` | encabezados de la barra de menú |

Puentes: `SkinDefinition::from(SkinId)`, `from(&SkinProfile)` y
`from(SkinProfile)` convierten incorporados a forma propia. `validate()`
aplica las mismas reglas que el registro al registrar.

## Validación y límites

La validación es pura y devuelve `SkinValidationError` (Copy, Eq, implementa
`Display` y `core::error::Error`). Los límites son constantes públicas:

- `name`: 1..=`MAX_SKIN_NAME_LEN` (64) bytes, ASCII `[a-z0-9_-]`, empieza y
  termina alfanumérico. Rechaza vacío, largo, mayúsculas/espacios/control y
  `-`/`_` en los extremos.
- `label`: no vacío tras recortar, <=`MAX_SKIN_LABEL_LEN` (80) bytes, sin
  caracteres de control.
- `menu_labels`: cantidad 1..=`MAX_MENU_LABELS` (32); cada uno no vacío tras
  recortar, <=`MAX_MENU_LABEL_LEN` (48) bytes, sin control.
- geometría: dimensiones lógicas <=`MAX_LOGICAL_DIMENSION` (4096);
  `title_scale` 1..=`MAX_TITLE_SCALE` (16); tamaños de título/control/pestaña/
  borde no nulos; `tabs.max_width >= tabs.min_width`;
  `spacing.focus_border >= spacing.pane_border`.

## Codificación de estilos

`ControlSide`, `ControlStyle`, `TabStyle` y `AccentPosition` implementan
`FromStr` (`ParseStyleError`) y `Display`. El análisis recorta espacios ASCII
y acepta alias sin distinguir mayúsculas; `Display` emite kebab-case canónico:

| Enum | Valores canónicos | Alias aceptados |
|---|---|---|
| `ControlSide` | `left`, `right` | — |
| `ControlStyle` | `traffic-lights`, `glyphs`, `dots` | `traffic_lights`, `traffic`, `glyph`, `dot` |
| `TabStyle` | `mac-rounded`, `iterm-flat`, `kitty-compact`, `windows-slanted` | formas con `_`, `mac`, `rounded`, `iterm`, `flat`, `kitty`, `compact`, `windows`, `slanted` |
| `AccentPosition` | `none`, `top`, `bottom` | — |

`as_str()` devuelve la misma cadena canónica en cada enum.

## Registro

`SkinRegistry::builtin()` siembra los cuatro incorporados en orden
`SkinId::ALL`. `register(def) -> Result<(), RegistryError>` valida primero,
luego rechaza duplicados y después aplica `MAX_REGISTRY_SKINS` (64, incluidos
incorporados). Variantes de error: `Invalid(SkinValidationError)`,
`DuplicateName { name }`, `CapacityReached { max }`. Las llamadas fallidas
dejan el registro intacto.

Política: error explícito, nunca sobrescritura implícita. Los nombres
incorporados no se pueden reemplazar; los nombres propios son únicos.
`list()` es determinista (incorporados y luego orden de registro),
`get(name)`/`profile(name)` buscan exacto y sensible a mayúsculas, y
`contains`, `len`, `is_empty` inspeccionan pertenencia.

Consultas para incorporados y propios: `default_modules`, `chrome_layout`,
`titlebar_buttons`, `layout_tabs`, `menu_entries`. Los incorporados conservan
su orden de menú; los propios usan el orden canónico de `MenuCommand::ALL`. La
geometría compartida se reutiliza con `chrome_layout_with_height`,
`default_modules_from_flags`, `layout_tabs`, `titlebar_buttons` y
`menu_entries`; no se duplica lógica de geometría ni de menú.
