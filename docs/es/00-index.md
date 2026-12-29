# corvnox-skins — índice

[English](../en/00-index.md) | Español · [Raíz de docs](../README.md)

## Propósito

`corvnox-skins` ofrece skins de interfaz intercambiables y módulos de interfaz
acoplables o desacoplables para Corvnox Terminal. Es una biblioteca pura de
datos y geometría `no_std + alloc`: `#![forbid(unsafe_code)]`,
`#![warn(missing_docs)]`, cero dependencias y sin tipos de sistema operativo,
ventanas, renderizador, entrada ni fuentes.

La aplicación `window` lee estos valores y se encarga del dibujado, la gestión
de ventanas, el enrutado de entrada y la persistencia.

## Documentos

1. [Especificación](01-specification.md) — incorporadas, modelo propio,
   validación, codificación de estilos, política del registro y geometría.
2. [Compilación](02-build.md) — toolchain, árbol RFMT, controles de calidad y
   pruebas.
3. [Uso](03-usage.md) — ejemplos incorporados, registro propio y análisis.
4. [Requisitos](04-requirements.md) — funcionales, seguridad y matriz de
   pruebas.

## API pública

- `SkinId` incorporado (`MacOsTerminal`, `Iterm2`, `Kitty`, `PowerShell`) con
  `ALL`, `as_str`, `label`, `next`, `previous`, `Default` (`Kitty`), alias en
  `FromStr` y `Display`; `profile(skin) -> SkinProfile`.
- Especificaciones reutilizables: `TitlebarSpec`, `ControlsSpec`, `TabSpec`,
  `SpacingSpec`.
- Enums de estilo con `FromStr`/`Display`: `ControlSide`, `ControlStyle`,
  `TabStyle`, `AccentPosition`, con `ParseStyleError`.
- Modelo propio: `SkinDefinition` con dueño (alias `CustomSkinProfile`),
  validación vía `validate()`, `SkinValidationError` tipado y constantes de
  límites públicas.
- Registro: `SkinRegistry::builtin`, `register`, `get`, `profile`, `list`,
  `contains`, `len`, `default_modules`, `chrome_layout`, `titlebar_buttons`,
  `layout_tabs`, `menu_entries`, con `RegistryError`.
- Módulos: `ModuleId`, `ModuleSet`, `default_modules(skin)` y
  `default_modules_from_flags(menu, status, sidebar)`.
- Geometría: `ChromeLayout`, `chrome_layout`, `chrome_layout_with_height`,
  `Rect`, `TitlebarButton`, `titlebar_buttons`, `button_rects`,
  `titlebar_drag_rect`, `titlebar_title_rect`, `TabSlot`, `layout_tabs`.
- Menú: `MenuCommand`, `MenuEntry`, `menu_entries(skin)`.

## Perfiles incorporados

| Skin | Barra de título | Controles | Pestañas | Menú | Estado | Barra lateral |
|---|---|---|---|---|---|---|
| macOS Terminal | 28 px, título centrado | semáforo, izquierda | MacRounded, sin acento | sí | no | no |
| iTerm2 | 30 px | glifos, izquierda | ItermFlat, separadores, indicador inferior, cerrar | sí | sí | no |
| kitty | 32 px | glifos, derecha | KittyCompact, huecos, indicador inferior, cerrar | no | no | no |
| PowerShell | 32 px | glifos, derecha | WindowsSlanted, acento inferior, cerrar | sí | sí | no |

`default_modules` acopla siempre la barra de título y la de pestañas; añade la
barra de menú y la de estado si el perfil las habilita. La barra lateral es
opcional en todos los skins incorporados. `SkinId::Kitty` es el valor por
defecto y su altura de título de 32 px conserva la geometría actual de
`window`.

## Reglas de geometría

- El ancho de ventana, la altura de barra y la altura de pestaña son píxeles
  físicos; los valores lógicos del perfil se escalan por DPI y se redondean.
- Las escalas no finitas o no positivas usan `1.0`; los valores enormes se
  saturan en `u32::MAX`.
- Los controles se ordenan `[Minimize, Maximize, Close]` de izquierda a
  derecha. Primero se reduce el espacio y después el tamaño, sin desbordar.
- Los rectángulos de arrastre y título ocupan la altura de la barra, evitan
  los botones y son disjuntos. Un título oculto tiene ancho cero.
- Las pestañas limitan el ancho útil a `[min_width, max_width]` con `tab_gap`
  escalado; las tiras densas pueden desbordar para que el host recorte.
- `chrome_layout` usa la altura de título del skin solo en modo personalizado
  con el módulo de título acoplado; menú/estado/lateral miden 24/22/200 px.

## Compilación y pruebas

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Licencia

- Código: `GPL-3.0-or-later` (`../../LICENSE`, `../../NOTICE`).
- Documentación: `CC-BY-SA-4.0` salvo que se indique otra cosa; los fragmentos
  de código heredan `GPL-3.0-or-later`.
