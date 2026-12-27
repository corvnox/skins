# Requisitos y controles de calidad

[English](../en/04-requirements.md) | Español · [Índice](00-index.md)

## Requisitos funcionales

1. La API pública y el comportamiento existentes se mantienen: `SkinId` con
   incorporados, `profile(SkinId)`, `chrome_layout(SkinId, ...)`, `layout_tabs`,
   `titlebar_buttons`/`button_rects`/arrastre/título, `default_modules`,
   `menu_entries`, módulos y todas las pruebas existentes.
2. `SkinDefinition` con dueño modela skins propios arbitrarios con campos
   `String`/`Vec` para nombre, etiqueta, barra de título, pestañas, espaciado,
   módulos por defecto y etiquetas de menú; `CustomSkinProfile` es alias.
3. La validación devuelve `SkinValidationError` tipado para nombres,
   etiquetas y menús vacíos o demasiado largos, caracteres de control,
   caracteres inválidos, cantidades acotadas, límites de geometría y reglas de
   anchos/bordes invertidos.
4. Los enums de estilo `ControlSide`, `ControlStyle`, `TabStyle`,
   `AccentPosition` implementan `FromStr` y `Display` con cadenas canónicas y
   alias estables.
5. `SkinRegistry` guarda incorporados y definiciones propias, rechaza
   duplicados (incluidos incorporados) con error explícito, aplica capacidad
   acotada y ofrece `list`, `get`/`profile`, módulos, diseño de chrome/botones/
   pestañas y menú para ambos tipos de skin de forma determinista.
6. La geometría y el menú se comparten mediante `chrome_layout_with_height`,
   `default_modules_from_flags`, ayudantes existentes y conversiones
   `From<SkinId>`/`From<&SkinProfile>`.

## Requisitos no funcionales

- `no_std + alloc` puro; `#![forbid(unsafe_code)]`; `#![warn(missing_docs)]`.
- Cero dependencias (sin `[dependencies]`, dev ni build).
- Estructura RFMT: carpetas por responsabilidad, `mod.rs` solo cableado,
  reexportaciones explícitas en `lib.rs`, archivos fuente <=200 líneas.
- Resultados deterministas sin orden de iteración oculto ni estado global.
- Documentación bilingüe con paridad EN/ES, enlaces relativos y <=100 líneas
  por archivo.

## Seguridad y robustez

- Toda definición propia es no confiable hasta validarse; el registro valida
  antes de guardar y no cambia ante ningún error.
- El texto está acotado y se rechazan caracteres de control para evitar
  inyección o etiquetas falsificadas; los nombres son ASCII minúsculas.
- Las dimensiones están acotadas y las especificaciones inconsistentes se
  rechazan; las funciones de diseño siguen siendo saturadas y seguras en DPI.
- Sin acceso ambiental a archivos, red, procesos ni ejecución de código: el
  crate es solo datos/geometría pasiva; los hosts poseen confianza y guardado.
- Política de duplicados: error explícito (sin sobrescritura); capacidad
  acotada a 64 skins incluidos los cuatro incorporados.

## Matriz de pruebas

- `tests/custom_skins.rs`: registro propio, geometría/pestañas/botones/menú
  mediante registro, paridad incorporada, orden determinista, puentes.
- `tests/skin_validation.rs`: nombres/etiquetas/menú/geometría inválidos,
  alias de estilos, rechazo de duplicados, capacidad, registro intacto.
- `tests/style_parsing.rs`: ida y vuelta `FromStr`/`Display` de todos los enums.
- `tests/no_std_contract.rs`: contrato no_std/sin unsafe/cero dependencias.
- Las suites existentes `skins_profiles`, `menu`, `modules_layout`,
  `tab_layout`, `titlebar_geometry` deben seguir pasando sin cambios.

## Criterio de terminado

Desde `skins/`:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Todos los comandos y doc tests pasan, cada documento tiene <=100 líneas y las
rutas EN/ES se reflejan con enlaces relativos válidos.
