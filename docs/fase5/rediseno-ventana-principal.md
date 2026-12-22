# Rediseño de la ventana principal — D‑069

**Fecha:** 22‑12‑2026. **Estado:** implementado y validado con la suite, Clippy, formato, builds y capturas de estados sembrados. Queda pendiente la comprobación visual manual del hover y del foco con ratón y teclado físicos.

> **Actualización D‑070 (22‑12‑2026):** las franjas de utilidades y de conjuntos dejan de ser tarjetas claras y pasan a formar parte de un marco continuo azul petróleo con la barra superior y la pantalla azul; sus botones reutilizan las pastillas y conmutadores del visor. Las medidas exteriores 455×448–455×610 no cambian. Lo descrito aquí sobre esas dos franjas como tarjetas claras y sobre el reparto interno del visor corresponde al estado D‑069; véase [marco de la ventana principal](marco-ventana-principal.md).

## 1. Petición y diagnóstico

El usuario pidió «Embellece la ventana principal». La calculadora conservaba la composición de los primeros incrementos: tres franjas azul verdosas apiladas, controles de 15–21 px de alto, etiquetas de 10–11 px, pocos márgenes entre bloques y tarjetas grises muy planas. Después de D‑066 las ventanas secundarias ya usaban barra de título propia, fondo gris azulado, tarjetas claras redondeadas, bordes finos y controles más cómodos, pero la ventana principal seguía visualmente anticuada y poco emparentada con ellas.

Este incremento es una decisión propia de presentación (D‑069). No cambia cálculos, campos, mensajes, atajos, persistencia, textos ni flujos: se conserva la disposición funcional y se renueva el acabado. No se ejecutó el oráculo ni se tocaron datos del usuario.

## 2. Lenguaje visual aplicado

- **Fondo y tarjetas:** fondo gris azulado `#DAE3EA`; tarjetas `#F6F9FC` con borde azul grisáceo, radio 6–8 px y sombra corta. La pantalla azul del visor, la barra de título azul petróleo, la marca amarilla `rH` y los estados activos amarillos se mantienen como señas de identidad.
- **Visor:** cabecera azul petróleo de 24 px con esquinas superiores redondeadas; `grp` y `dec` pasan a ser pastillas claras de 20 px (amarilla cuando corresponde) y las bases siguen a la derecha, ahora de 42×20 px. La ayuda ocupa 18 px, el resultado 42 px, la fila de error 16 px y el editor conserva exactamente 29 px para la primera fila y 27 px por cada fila adicional. El error se muestra en rojo sobrio cuando existe.
- **Franja de utilidades:** deja de ser una banda azul verdosa y pasa a ser una tarjeta clara de 24 px con botones de 19 px para `hist`, `hist +`, `abc→Abc` y el selector angular segmentado `deg/rad/grad`.
- **Fila de conjuntos:** tarjeta clara de 24 px con Deshacer/Rehacer de 28×20 px y cinco botones de conjunto de 70×20 px que ocupan el ancho útil; el activo sigue en amarillo.
- **Botonera:** dos tarjetas claras de 142 px. Las teclas crecen de 21 a 24 px de alto; las funciones miden 56 px de ancho, las cifras 38 px y los rótulos pasan a 13 px (12 px en los nombres largos). `C` recupera el rojo efectivo en la letra, no solo en el estilo. El resto de teclas son claras con borde azul grisáceo y relieve suave.
- **Pie:** Funciones, Variables y la memoria usan botones de 26 px; el campo de memoria mide 128×26 px, tiene fondo azul muy claro y borde fino. La franja de arrastre de 18 px, su gesto, su asa y la separación de 4 px de D‑050 a D‑056 no cambian.
- **Barra de menús:** crece de 22 a 24 px; las pestañas 1–3 y los menús miden 22 px de alto, con radio 5 px, hover claro y estado abierto azul petróleo. Los paneles desplegables de D‑064 y sus iconos de D‑065 no cambian. El desplegable de decimales se reancla en `x = 60` para quedar bajo la nueva pastilla `dec`.
- **Tipografía:** controles principales de 11–13 px; se mantienen la ayuda de 11 px, el distintivo `info` de 10 px y los tamaños adaptativos del resultado (34/28/22/17 px).

## 3. Geometría resultante

El ancho sigue siendo **455 px** y la barra de título propia **30 px**. La barra de menús mide ahora 24 px y el cuerpo apilado 394 px con una fila visible:

| Bloque | Alto |
|---|---:|
| Visor con una fila de editor (106 + 29) | 135 px |
| Hueco | 3 px |
| Franja de utilidades | 24 px |
| Hueco | 2 px |
| Fila de Deshacer/Rehacer y conjuntos | 24 px |
| Hueco | 3 px |
| Botonera | 142 px |
| Hueco | 3 px |
| Pie de funciones y memoria | 36 px |
| Hueco sobre la barra de arrastre | 4 px |
| Barra de arrastre | 18 px |
| **Cuerpo bajo la barra de título** | **394 px** |

`BASE_BODY_HEIGHT` pasa de 380 a **418 px** (24 de la barra de menús + 394 del cuerpo). La ventana mide **455×448** con una fila y **455×610** con siete; ambas crecen 38 px respecto de D‑056. Cada fila adicional del editor sigue sumando 27 px, `editor_height_for_lines(1) = 29`, `editor_height_for_lines(7) = 191` y el texto mantiene su ancho útil de 418 px. La altura del editor continúa siendo automática/manual según D‑054 y no se persiste.

## 4. Arquitectura e implementación

- `crates/rhex-app/src/app.rs`: `BASE_BODY_HEIGHT` = 418; se actualizan las expectativas de `window_layout_tests` (448 con una fila y 610 con siete).
- `crates/rhex-app/src/theme.rs`: se rehacen `window_background`, `display_panel`, `strip`, `tab_bar`, `keypad_panel`, `status_toggle`, `calculator_tab`, `keypad_button`, `keypad_button_red`, `utility_button`, `angle_button` y `menu_bar_button`. Se añaden `display_toolbar`, `display_chip`, `memory_field`, las sombras `panel_shadow`/`control_shadow` y la constante de texto deshabilitado. Se retira `bottom_button` (el pie usa ahora `secondary_button`).
- `crates/rhex-app/src/view.rs`: `display_section`, `strip_row`, `digits_button`, `grouping_button`, `tab_row`, `keypad_section`, `slot_button`, `key_button_with_hint`, `bottom_section` y `menu_bar` aplican las nuevas medidas y estilos. `base_view` intercala los huecos entre bloques. `KEYBOARD_SET_WIDTH = 70` y `DIGITS_MENU_LEFT = 60` documentan los dos anclajes nuevos; `menu_bar` usa `MENU_BAR_HEIGHT = 24`.
- `crates/rhex-app/src/lib.rs`: se actualiza la documentación de `run` con el tamaño 455×448–455×610.

Los nuevos estilos son propios y se construyen en código; no se añadieron recursos, dependencias ni textos traducibles. Las ventanas secundarias no se modifican; comparten la misma paleta de tarjetas y el mismo lenguaje de botones.

## 5. Validación

- **234 pruebas verdes** en debug y release: 41 del núcleo (incluye 1 doctest), 20 de `rhex-platform` y 173 de `rhex-app` (43 unitarias y 130 de integración). La geometría actualizada queda fijada por las unitarias existentes de `window_layout_tests`; no hay pruebas nuevas porque el cambio es de presentación.
- 657/657 expresiones del oráculo y 310/310 cadenas de unidades; `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --offline -- -D warnings` y builds debug/release limpios.
- La app real se abrió con Computer Use y midió **455×448**, sin modal de error de carga y con la nueva apariencia. Computer Use agotó después la aprobación del ejecutable temporal de capturas; las capturas de estados sembrados se tomaron con `PrintWindow` desde un proceso auxiliar y el harness temporal se eliminó, como en D‑066.
- Se revisaron visualmente español, inglés, menú Herramientas abierto, menú Edición en inglés, desplegable de decimales, error rojo y una expresión larga que ocupa dos filas (455×475). Se comprobó que el desplegable de decimales nace pegado al borde inferior y al borde izquierdo de `dec`, y que los bloques inferiores no se recortan ni se solapan.
- Falta la prueba manual con ratón y teclado físicos del hover, el foco y el clic en los controles rediseñados; la lógica y los mensajes asociados no cambiaron y están cubiertos por la suite.

## 6. Capturas

- [Antes del rediseño](capturas/ventana-principal-antes-d069.png)
- [Ventana principal rediseñada, español](capturas/ventana-principal-rediseno.png)
- [Ventana principal rediseñada, inglés](capturas/ventana-principal-rediseno-ingles.png)
- [Menú Herramientas abierto](capturas/ventana-principal-rediseno-menu.png)
- [Menú Edición en inglés](capturas/ventana-principal-rediseno-menu-edicion-ingles.png)
- [Desplegable de decimales bajo `dec`](capturas/ventana-principal-rediseno-decimales.png)
- [Error en rojo](capturas/ventana-principal-rediseno-error.png)
- [Expresión de dos filas; ventana 455×475](capturas/ventana-principal-rediseno-multilinea.png)

## 7. Límites y notas de vigencia

- La anchura de 455 px se conserva para no alterar la disposición fiel de la calculadora; el rediseño gana aire vertical y claridad, no un nuevo tamaño de pantalla ni redimensionado libre.
- Las referencias de D‑049 a D‑056 y D‑064/D‑065 a 455×410–455×572 son históricas: D‑069 sustituye la geometría y los estilos de la ventana principal por 455×448–455×610. El comportamiento del editor, la barra de arrastre, los menús y sus paneles permanece.
- El cambio es una decisión propia de presentación; no se contrastó con el original ni se modificaron recursos del mismo. La marca y la licencia públicas siguen pendientes (P‑001).
