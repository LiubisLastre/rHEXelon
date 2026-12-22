# Fase 5 — editor automático: altura según el texto, doble clic, escala y desplazamiento

**Fecha:** 22‑12‑2026. **Estado:** D‑054 implementado y validado con pruebas automáticas, Clippy, formato y capturas de estados sembrados. El doble clic con ratón físico sigue pendiente de prueba manual: la entrada sintética de Computer Use no llega a winit.

> **Actualización D‑056 (22‑12‑2026):** el hueco de 4 px sobre la barra de arrastre y sus esquinas superiores redondeadas amplían el alto base en 4 px. Las ventanas pasan de 455×406–455×568 a **455×410–455×572**; las filas del editor (29 px + 27 px por fila, topes 1–7), su medición y el resto del comportamiento de esta ficha no cambian. Véase [barra de altura arrastrable](barra-altura-arrastrable.md) §10.

> **Actualización D‑069 (22‑12‑2026):** el rediseño de la ventana principal cambia el acabado y los tamaños de los controles, no el editor: las ventanas pasan a **455×448–455×610**; se conservan el editor de 29 px + 27 px por fila, sus topes 1–7, su ancho útil, el ajuste automático y la escala del texto. Véase [rediseño de la ventana principal](rediseno-ventana-principal.md).

## 1. Petición y alcance

A petición directa del usuario:

1. mientras escribe, la ventana debe crecer o decrecer automáticamente para que la operación siga viéndose al llegar al borde derecho;
2. un doble clic en la barra de arrastre debe alternar entre una sola fila y las filas necesarias para ver todo el contenido, con un máximo de **7 líneas**;
3. si la operación supera las 7 líneas, debe aparecer una barra de desplazamiento en el texto y ofrecerse una alternativa que escale automáticamente el tamaño de la letra para que siempre quepa en esas 7 líneas.

Es una decisión propia D‑054: no se ejecutó el oráculo ni se observó este comportamiento en HEXelon MAX. Se conserva el ancho fijo de 455 px y el crecimiento hacia abajo de D‑052; el editor ajusta el texto en varias filas visuales dentro de su ancho útil.

## 2. Altura automática (modo `Auto`)

- El editor usa `Wrapping::WordOrGlyph` y un ancho útil de **418 px** (editor de 438 px con 5 px de relleno a la izquierda y 15 px a la derecha; los 10 px sobrantes reservan el carril de la barra de desplazamiento).
- El texto se mide con el mismo sistema global de fuentes de iced (`cosmic-text`), a 23 px, con alto de línea fijo de 27 px, ajuste por palabra con reserva a glifos y el mismo ancho. El nuevo módulo `editor_layout.rs` construye un búfer por línea lógica del `text_editor` para contar filas visuales; así una línea vacía creada con Intro al final cuenta como fila aunque `cosmic-text` la descartaría al reconstruir una cadena terminada en salto de línea.
- `App` guarda `editor_normal_rows` (filas con letra normal), `editor_rows` (filas con la letra actual), `editor_font_size`, `editor_scroll_y` y un modo de altura: `Auto`, `SingleRow` o `Manual`.
- En modo `Auto`, cada cambio de contenido (teclado, botones, pegado, Intro, Borrar, deshacer/rehacer, Limpiar, sustituir por historial o prompter, etc.) recalcula las filas y fija `editor_lines = editor_rows.min(7)`. La ventana encoge y crece en ambos sentidos, con el mismo límite de 1 a 7 filas:
  - una línea: 455×406 px (editor de 29 px);
  - cada línea adicional: +27 px;
  - siete líneas: 455×568 px (editor de 191 px).
- La altura sigue siendo una decisión de interfaz no persistida. Restaurar una sesión parte del modo `Auto` y ajusta el alto a la expresión activa (hasta 7 filas); la letra vuelve a 23 px.
- Cambiar de calculadora recalcula las métricas de la nueva calculadora activa. En `Auto` ajusta el alto; en `Manual` o `SingleRow` conserva las filas elegidas, como antes.
- Arrastrar la barra fija el alto entre 1 y 7 líneas y pasa a modo `Manual`; mover el cursor o cambiar de pestaña no deshace esa elección. La siguiente edición del texto vuelve a `Auto` y ajusta la ventana, tal como pide el crecimiento/decrecimiento «mientras escribe».

## 3. Doble clic en la barra de arrastre

`Message::BeginEditorResize` sigue publicándose con la pulsación de la barra. `App::begin_editor_resize` lee el puntero (como antes) y reconoce un doble clic cuando la segunda pulsación llega **≤450 ms** después de la primera, a **≤4 px lógicos** de distancia, y la primera no fue un arrastre. Esos umbrales son propios; iced usa 300 ms en su detector de clics para textos. Salir de la barra entre ambas pulsaciones cancela el doble clic pendiente.

- La primera pulsación sigue iniciando el arrastre normal; si el usuario mueve más de 4 px se marca como arrastre y una pulsación posterior no se confunde con doble clic.
- La segunda pulsación de un doble clic no inicia otro arrastre: llama a `toggle_editor_height` y termina.
- `SingleRow` (plegado): una sola fila visible (455×406). Mientras esté en este modo, escribir o pegar no lo despliega; el texto se desplaza internamente y el cursor se mantiene visible. Es el modo compacto elegido explícitamente.
- Desde `SingleRow`, o desde cualquier estado con una sola fila visible, el siguiente doble clic pasa a `Auto` y muestra las filas necesarias hasta 7. Si el texto necesita una sola fila, el cambio de modo no se nota en la altura.
- Si el usuario había fijado un alto manual de, por ejemplo, dos filas y hace doble clic: se pliega a una fila; el siguiente doble clic la despliega a las filas necesarias (hasta 7), no a las dos manuales.
- El tooltip de la barra (sujeto a «Mostrar pistas») añade la indicación: «doble clic para mostrar todo (máx. 7 líneas)» con una fila visible o «doble clic para dejar una sola fila» con varias. No hay texto visible nuevo en la propia barra.

## 4. Desbordamiento, barra de desplazamiento y escala alternativa

### 4.1 Lista desplazable

El `text_editor` queda dentro de `scrollable` (altura fija de la ventana visible, `Id` propio `rhex-expression-editor`, estilo propio `theme::expression_scrollable`). El editor interior usa altura `Shrink` para que su contenido mida todas las filas; la lista recorta y dibuja la barra vertical cuando el contenido supera la ventana visible.

- La barra de desplazamiento solo aparece si `editor_rows > editor_lines`; es decir, también con un alto manual menor que el contenido o con el modo `SingleRow`. Con la letra normal y modo `Auto` eso ocurre exactamente cuando la operación supera las 7 filas.
- Carril de 6 px con 2 px de margen a cada lado, colores propios azul oscuro (se aclara/oscuriza al pasar el puntero o arrastrar), sin ocupar el texto: el ancho útil se redujo a 418 px para reservar su carril.
- La rueda sobre el texto sigue llegando como `Action::Scroll { lines }` del `text_editor`. En `on_editor_action` se intercepta: no se aplica al búfer interno, se suma `lines × 27` a `editor_scroll_y`, se limita al rango `[0, filas×27 − alto visible]` y se envía `scrollable::scroll_to`. La rueda sobre el carril o el arrastre del deslizador los gestiona la lista y avisan con `Message::EditorScrolled(y)`, que actualiza el mismo estado.
- Para que el cursor no quede oculto, cada acción de editor o cambio de contenido/altura/letra calcula su fila visual con `caret_visual_row` (por línea lógica y con el ajuste visual), lleva la ventana de desplazamiento a la fila del cursor si hace falta y envía `scrollable::scroll_to`. Al vaciar o reducir el texto el desplazamiento se limita de nuevo y vuelve a 0 si todo cabe.
- `EditorScrolled`, `Action::Scroll`, `ToggleEditorFitText`, arrastrar la barra y las pulsaciones de la barra no escriben sesión, ajustes, usuarios, teclados ni columna.

### 4.2 Alternativa de escala

Cuando la operación ocupa más de 7 filas con letra normal (`editor_normal_rows > 7`), o mientras la alternativa está activa, en la fila del mensaje de error (justo encima del editor) aparece a la derecha un botón propio:

- inactivo: **«Escalar texto a 7 líneas»**, fondo azul claro; al pulsarlo se activa;
- activo: **«Escalando texto»** en amarillo, como los demás conmutadores; al pulsarlo se desactiva.

El botón tiene tooltip propio. Con la alternativa activa, `App::sync_editor_layout` busca por bisección el mayor tamaño de letra entre 23 px y 0,1 px con el que el contenido ocupa como mucho 7 filas visuales. El alto de línea sigue siendo 27 px; solo cambia el tamaño de la letra. El resultado se guarda en `editor_font_size` y se aplica al `text_editor`; en modo `Auto` la ventana se ajusta a las filas resultantes (≤7), de modo que el texto siempre queda visible y no aparece barra de desplazamiento. Si al seguir escribiendo hace falta más espacio, la letra se reduce de nuevo; al borrar vuelve a crecer. Si el texto vuelve a caber con 23 px, se usa 23 px aunque la alternativa siga activa. Al desactivarla se restaura la letra normal y, si vuelve a superar las filas visibles, reaparecen la barra de desplazamiento y la propia alternativa.

La alternativa y el tamaño de letra no se persisten: son estado de la sesión. El mínimo de 0,1 px es una salvaguarda extrema para textos desmesurados; si ni siquiera así cupiera en 7 filas, el editor conserva la letra mínima y la barra de desplazamiento como respaldo (no se garantiza para textos de decenas de miles de caracteres). En operaciones normales la búsqueda se detiene en tamaños legibles.

## 5. Archivos

- `crates/rhex-app/src/editor_layout.rs` (nuevo): constantes de letra/ancho/alto de línea/máximo, `visual_line_count` (una línea lógica), `content_visual_rows` (todo el contenido del `text_editor`), `fit_font_size`, `caret_visual_row` y unitarias.
- `crates/rhex-app/src/app.rs`: `EditorHeightMode`, `EditorBarPress`, `start_y` en el arrastre, detección de doble clic, `toggle_editor_height`, `sync_editor_layout`, `ensure_editor_caret_visible`, `editor_scroll_task`, campos y getters (`editor_font_size`, `editor_fit_text_enabled`, `editor_normal_rows`, `editor_rows`, `editor_scroll_offset`, `editor_fit_option_visible`, `editor_needs_scroll`), mensajes `EditorScrolled(f32)` y `ToggleEditorFitText`, integración en `update`, `restore_persisted`, `on_editor_action` (incluida la intercepción de `Action::Scroll`) y eliminación de `ensure_editor_capacity`. `MAX_EDITOR_LINES` pasa de 10 a 7.
- `crates/rhex-app/src/view.rs`: editor dentro de `scrollable` con estilo y anchos nuevos, `Wrapping::WordOrGlyph`, tamaño de letra dinámico, botón `editor_fit_toggle`, tooltip de la barra con la indicación del doble clic.
- `crates/rhex-app/src/theme.rs`: `expression_scrollable` y `editor_fit_toggle`.
- `crates/rhex-app/tests/titlebar_editor_layout.rs`: expectativas de tope 7 y pruebas nuevas (véase §6).
- `docs/fase5/barra-altura-arrastrable.md` y `docs/fase5/barra-titulo-y-editor.md`: notas de actualización hacia esta ficha.

## 6. Validación

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
cargo test --workspace --release --offline
cargo build -p rhex-app --offline
```

Resultado: **172 pruebas verdes en debug y release** (40 del núcleo incluyendo 1 doctest, 16 de `rhex-platform` y 116 de `rhex-app`), 657/657 expresiones y 310/310 unidades, Clippy `-D warnings`, formato y builds debug/release limpios.

Pruebas nuevas o actualizadas:

- `editor_layout.rs` (4 unitarias): filas de texto vacío, saltos de línea y línea vacía final de Intro; ajuste de una operación larga en varias filas; la escala elige el mayor tamaño que cabe en 7 filas y es estable; la fila visual del cursor tiene en cuenta el ajuste.
- `titlebar_editor_layout.rs`:
  - `escribir_hasta_el_borde_derecho_crece_la_ventana_y_borrar_la_encoge`: inserción sin saltos que al llegar al borde pasa a 2 y 3 filas, borrado que devuelve a 1, Intro al final que abre fila vacía visible, borrar el salto y pegar un bloque largo.
  - `doble_clic_en_la_barra_alterna_una_fila_y_las_necesarias_hasta_siete`: 3 filas → 1 → 3; escribir plegado no despliega; 12 filas → tope 7 ↔ 1; tras alto manual de 2 filas, el doble clic pliega a 1 y despliega a 7.
  - `un_arrastre_no_se_confunde_con_doble_clic`: un arrastre real de 100 px seguido de pulsación inmediata inicia otro arrastre.
  - `mas_de_siete_filas_muestra_barra_y_ofrece_escalar_el_texto`: sin opción con pocas filas; con 12 filas aparece, la ventana queda en 7 y hay exceso; al activar la escala la letra baja de 23 px, caben ≤7 filas y no hay desplazamiento; 80 caracteres más reajustan la letra sin superar 7 filas; al vaciar vuelve a 23 px; la opción sigue visible mientras está activa y se oculta al desactivarla; sin escala el texto largo vuelve a necesitar desplazamiento.
  - `la_barra_de_desplazamiento_sigue_al_cursor_y_respeta_el_rango`: desplazamiento al final al escribir; cursor al inicio → 0; `Action::Scroll` ±; límites; volver al final; `EditorScrolled`; rango con una fila plegada.
  - `desplazar_y_alternar_la_escala_no_escriben_archivos_de_sesion_o_ajustes`.
  - Se actualizaron las expectativas de `arrastrar_la_barra…` (tope 7 en vez de 10), `intro_y_pegado…` (llega a 7) y las dos unitarias de geometría de `app.rs` (siete líneas = 191 px de editor y 455×568 de ventana).

### Capturas de estados sembrados

Se usó temporalmente un ejemplo que sembraba el estado con los mismos mensajes públicos y conservaba las tareas iniciales (para que el `scroll_to` del cursor se aplicara de verdad); se eliminó después y se reconstruyó el binario principal. No se tocó `%APPDATA%`.

- [Tres filas por ajuste automático, sin saltos de línea](../fase2/capturas/ventana-editor-auto-tres-filas.png): ventana real de 455×460; el texto de 80 dígitos se ve en 3 filas completas y sin barra de desplazamiento.
- [Diez filas visuales con el tope de 7 y barra de desplazamiento](../fase2/capturas/ventana-editor-siete-filas-barra.png): ventana 455×568; 7 filas visibles, barra a la derecha con el deslizador abajo (desplazamiento 79 px sobre 10 filas) y botón «Escalar texto a 7 líneas».
- [Escala automática activa](../fase2/capturas/ventana-editor-escala-automatica.png): el mismo texto de 10 filas pasa a 7 con letra de 18,033 px, sin barra de desplazamiento, botón «Escalando texto» amarillo y ventana 455×568.
- [Plegado a una fila con doble clic](../fase2/capturas/ventana-editor-una-fila-plegada.png): ventana 455×406; se ve la última fila («890») junto al cursor, la barra de desplazamiento a la derecha (desplazamiento 241 px) y el botón de escala.

La ventana real abierta por Computer Use midió 455×460, 455×568 y 455×406 en esos estados, coherente con la geometría de 27 px por fila. El intento de doble clic sintético de CUA sobre la barra no llegó a winit (la ventana siguió en 406 px), como ya ocurría con otros clics; las transiciones de doble clic y arrastre quedan cubiertas por las pruebas de estado, pero **falta la prueba manual con ratón físico**.

## 7. Límites y pendientes

- Falta confirmar manualmente con ratón y teclado reales: escribir hasta el borde derecho y ver la ventana crecer/decrecer al teclear y borrar; doble clic en la barra (1 ↔ filas necesarias, tope 7); arrastrar la barra; rueda y arrastre de la barra de desplazamiento; pulsar «Escalar texto a 7 líneas» / «Escalando texto»; y que el botón no interfiera con la escritura.
- Los umbrales de doble clic (450 ms y 4 px), el paso de 27 px, el alto de línea fijo al escalar, el mínimo de 0,1 px, el ancho útil de 418 px, los textos y los colores son decisiones propias D‑054.
- El ancho de la ventana no cambia: el crecimiento horizontal se resuelve ajustando el texto a una nueva fila visual. Si se desea otra conducta (por ejemplo, ensanchar la ventana), es una decisión de producto distinta.
- El escalado no persiste y el mínimo de 0,1 px no garantiza textos astronómicos; en ese caso queda la barra de desplazamiento.
- El modo `SingleRow` no despliega al escribir por diseño (es el modo compacto); para volver al ajuste automático hay que hacer doble clic de nuevo.
- El alto de 7 filas puede no caber en monitores muy pequeños; `position_for_resize` recoloca la ventana dentro del área de trabajo como en D‑049.
