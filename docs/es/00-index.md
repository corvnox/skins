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

## API pública

- `SkinId` (`MacOsTerminal`, `Iterm2`, `Kitty`, `PowerShell`) con `ALL`,
  `as_str`, `label`, `next`, `previous`, `Default` (`Kitty`), alias en
  `FromStr` (`macos`, `mac`, `macos-terminal`, `terminal`, `iterm`, `iterm2`,
  `kitty`, `powershell`, `windows-terminal`, `wt`) y `Display`.
- `profile(skin) -> SkinProfile` con `TitlebarSpec`, `ControlsSpec`,
  `TabSpec`, `SpacingSpec`, indicadores de módulos y `menu_labels`.
- `ModuleId` (`Titlebar`, `TabBar`, `MenuBar`, `StatusBar`, `Sidebar`),
  `ModuleSet` (bitset: `EMPTY`, `ALL`, `contains`, `attach`, `detach`, `toggle`,
  `with`, `iter`, `count`) y `default_modules(skin)`.
- `ChromeLayout` y `chrome_layout(skin, modules, titlebar_mode_custom,
  tab_bar_height_config, scale)`.
- `Rect`, `TitlebarButton`, `titlebar_buttons`, `button_rects`,
  `titlebar_drag_rect`, `titlebar_title_rect`.
- `TabSlot` y `layout_tabs(window_width, count, active, spec, height, scale)`.
- `MenuCommand`, `MenuEntry` y `menu_entries(skin)`.

## Perfiles incorporados

| Skin | Barra de título | Controles | Pestañas | Menú | Estado | Barra lateral |
|---|---|---|---|---|---|---|
| macOS Terminal | 28 px, título centrado | semáforo, izquierda | MacRounded, sin acento | sí | no | no |
| iTerm2 | 30 px | glifos, izquierda | ItermFlat, separadores, cerrar | sí | sí | no |
| kitty | 32 px | glifos, derecha | KittyCompact, huecos, cerrar | no | no | no |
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
  derecha. A la izquierda empiezan en `margin`; a la derecha terminan en
  `window_width - margin`. Primero se reduce el espacio y después el tamaño,
  sin desbordar ventanas diminutas.
- Los rectángulos de arrastre y título ocupan la altura de la barra, evitan
  los botones y son disjuntos entre sí. Un título oculto tiene ancho cero y
  deja el área libre al rectángulo de arrastre.
- Las pestañas usan el ancho útil por pestaña limitado a
  `[min_width, max_width]`, con `tab_gap` escalado entre slots. El ancho no baja
  de `min_width`, así que las tiras muy densas pueden desbordar para que el
  host las recorte o desplace.
- `chrome_layout` usa la altura de título del skin solo en modo personalizado
  con el módulo de título acoplado; menú, estado y barra lateral miden 24, 22 y
  200 px lógicos cuando están acoplados.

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
