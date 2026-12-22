# Fase 5 — barra horizontal de arrastre para la altura del editor

**Fecha:** 21‑12‑2026; **ajustes D‑051, D‑052 y D‑053:** 22‑12‑2026. **Estado:** D‑050 implementado. Pruebas automáticas, Clippy, formato y capturas de estados sembrados verificados; el arrastre con ratón físico queda pendiente de prueba manual del usuario. El 22‑12‑2026 se aplicó D‑051: la barra ya no muestra leyenda, el asa queda centrada y el texto pasó a la pista (§7). D‑052 restablece el crecimiento hacia abajo: la ventana conserva el borde superior y solo se desplaza hacia arriba lo necesario si no cabe (§8). D‑053 invierte el gesto para que sea directo: mover el puntero hacia abajo agranda la ventana y hacia arriba la encoge, en proporción a su crecimiento (§9). **Actualización D‑054 (22‑12‑2026):** el tope de líneas pasa de 10 a 7; la ventana crece o decrece automáticamente con las filas visuales del texto mientras se escribe, el doble clic en la barra alterna entre una fila y las necesarias (≤7), y al superar 7 filas hay barra de desplazamiento y una alternativa de escala automática del texto. El arrastre de esta ficha se conserva con el nuevo tope; véase [editor automático](editor-automatico.md). **Actualización D‑056 (22‑12‑2026):** la barra se separa 4 px de los botones superiores y cambia sus esquinas redondeadas a la parte superior, con la base recta; la ventana pasa a 455×410–455×572 (§10).

> **Actualización D‑069 (22‑12‑2026):** el rediseño visual de la ventana principal amplía la geometría a **455×448–455×610** y cambia fondos, tarjetas y tamaños de control. El gesto de la barra, su separación de 4 px, sus esquinas superiores redondeadas y sus 18 px de alto no cambian. Véase [rediseño de la ventana principal](rediseno-ventana-principal.md).

## 1. Petición y alcance

El usuario pidió sustituir los botones `−`/`+` del pie (D‑049) por «una especie de barra o panel horizontal» que se arrastre hacia arriba o hacia abajo para hacer crecer o decrecer la calculadora. Los botones desaparecen por completo: ya no existen sus mensajes, sus funciones ni sus estilos.

Se conserva sin cambios todo lo demás de D‑049:

- de 1 a 10 líneas visibles y 27 px por línea; la ventana pasa de 455×406 a 455×649;
- Intro o pegar texto con más líneas hace crecer la ventana hasta mostrar el contenido;
- reducir el alto no borra ni modifica la expresión ni el resultado;
- mover el cursor o cambiar de calculadora no revierte el alto elegido;
- restaurar una sesión con expresiones multilínea ajusta el alto de arranque;
- la altura visible no se persiste y el ancho sigue fijo;
- al crecer la ventana se extiende hacia abajo conservando el borde superior (D‑052, igual que D‑049); `rhex_platform::position_for_resize` la desplaza dentro de `rcWork` solo si el nuevo tamaño no cabe donde está (hacia arriba o la izquierda lo justo). D‑050 había usado provisionalmente un anclaje inferior.

La disposición, los colores, el asa de tres trazos, los textos y el umbral de media línea son decisiones propias de D‑050; no se observó el original para este control.

## 2. La barra

`editor_resize_bar(app)` en `view.rs` sustituye a `editor_size_bar` en el pie de `base_view`. Ocupa todo el ancho útil del pie (mismo alto de 18 px que la fila anterior, por lo que la geometría total no cambia) y tiene las esquinas inferiores redondeadas.

| Estado | Fondo | Asa |
|---|---|---|
| Reposo | gris azulado `rgb(199, 208, 218)` | `rgb(88, 110, 130)` |
| Puntero encima | azul claro `rgb(190, 213, 229)` | azul oscuro `TEXT_BLUE` |
| Arrastrando | verde azulado `STATUS_TEAL` | amarilla `YELLOW` |

- El asa son tres trazos horizontales de 46×2 px con 2 px de separación, dibujados con contenedores propios (sin glifos de fuente) y **centrados horizontal y verticalmente** en la franja. Es el único contenido visible de la barra.
- Toda la franja es un `mouse_area` con `interaction(mouse::Interaction::ResizingVertically)` (cursor ↕). `on_press` publica `BeginEditorResize`; `on_enter`/`on_exit` publican `EditorBarHover(true/false)`.
- La leyenda vive en el tooltip propio de la barra, sujeto a la casilla «Mostrar pistas al pasar el ratón»: en reposo `Arrastra para cambiar la altura · N línea(s)`; mientras se arrastra, `N líneas · suelta para fijar la altura`.
- No hay botones, ni zonas con `on_press` que cambien el alto por pasos: la única forma de cambiar la altura desde la interfaz es arrastrar esta barra.

Estilos en `theme.rs`: `editor_resize_bar` y `editor_resize_grip`. Se eliminó `editor_step_button` (D‑050) y `editor_resize_text` (D‑051).

## 3. Funcionamiento del arrastre

### 3.1 Estado y mensajes

`App` añade:

- `editor_resize: Option<EditorResizeDrag>` con `EditorResizeDrag { last_y: Option<f32>, residual: f32 }`;
- `editor_bar_hovered: bool`, solo para el estilo de la barra;
- `window_handle: isize`, el HWND que se obtiene una vez tras el primer `WindowReady`.

Mensajes nuevos (sustituyen a `GrowEditor` y `ShrinkEditor`):

| Mensaje | Papel |
|---|---|
| `BeginEditorResize` | Pulsación en la barra: crea el arrastre, marca la barra como activa y toma la primera muestra síncrona del cursor. |
| `EditorResizePointerMoved` | La suscripción avisa de un movimiento durante el arrastre: se lee el cursor y se aplica. |
| `EditorResizeSample(Option<PointerSample>)` | Aplica una muestra del cursor al arrastre activo. La usan las pruebas de estado para simular lecturas del puntero. |
| `EndEditorResize` | Se soltó el botón izquierdo o la ventana perdió el foco: termina el arrastre sin tocar el texto. |
| `EditorBarHover(bool)` | Entrada o salida del puntero en la barra (solo estilo). |
| `WindowHandleReady(u64)` | HWND nativo listo para `pointer_sample`. |

`App::update` mantiene `should_persist` en falso para todos los mensajes de ventana y de arrastre, de modo que mover el puntero, arrastrar o terminar el arrastre no escribe sesión, ajustes, usuarios, teclados ni columna.

### 3.2 Suscripción al puntero

`subscription(app)` añade un `iced::event::listen_with` **solo mientras** `app.is_resizing_editor()` es verdadero:

- `Mouse::CursorMoved { .. }` → `EditorResizePointerMoved`;
- `Mouse::ButtonReleased(Left)` o `Window::Unfocused` → `EndEditorResize`.

`listen_with` recibe todos los eventos del runtime, incluso los que el `mouse_area` marca como capturados; por eso el arrastre sigue funcionando cuando el puntero sale de la barra o de la ventana mientras el botón está pulsado. Al soltar o perder el foco se retira el oyente.

### 3.3 Muestreo nativo en coordenadas de pantalla

`rhex_platform::pointer_sample(hwnd)` devuelve `PointerSample { x, y, primary_pressed }`:

- `GetCursorPos` da la posición física del cursor y `logical_coordinate` la convierte a píxeles lógicos con `GetDpiForWindow` (las mismas unidades que el diseño iced);
- `GetAsyncKeyState(VK_LBUTTON)` indica si el botón principal sigue pulsado.

Se usan coordenadas de **pantalla**, no relativas a la ventana, porque al crecer la ventana puede desplazarse (hacia arriba cuando el nuevo alto no cabe donde está) y las coordenadas locales del cursor no reflejarían el recorrido del arrastre. La lectura es síncrona dentro de `update` (no una tarea diferida): cada movimiento aplica la posición actual del cursor antes de atender el siguiente evento, y el último movimiento antes de soltar no se pierde. El HWND se cachea una sola vez con `window_handle_task` → `WindowHandleReady`; los tests sin ventana dejan `window_handle = 0`, por lo que `pointer_sample` devuelve `None` y no interfiere con los mensajes inyectados.

Una muestra con el botón ya soltado o con `None` termina el arrastre: si se perdiera un `ButtonReleased`, el primer movimiento posterior no podría dejar la barra «pegada». `WindowEvent::Unfocused` también lo cancela.

### 3.4 Regla de pasos

1. La primera muestra fija la referencia (`last_y`).
2. Cada muestra siguiente suma `y − last_y` a `residual` (positivo = hacia abajo) y actualiza `last_y`.
3. Mientras `residual > 13.5` (media línea) se añade una línea visible y se restan 27; mientras `residual < −13.5` se quita una línea y se suman 27. El bucle atiende saltos grandes del puntero.
4. El resultado se limita a 1–10 líneas. En un extremo se descarta el exceso (`residual = 0`): si el usuario sigue tirando más allá del máximo, al invertir la marcha la altura responde tras media línea en lugar de obligarle a deshacer todo el recorrido sobrante.
5. Al soltar (`EndEditorResize`) se olvida el arrastre; `editor_lines` se queda en el último valor alcanzado. El texto y el resultado no se tocan.

El recorrido se mide en el mismo sentido que el crecimiento (el borde inferior sigue al cursor): 14 px hacia abajo añaden la primera línea; a partir de ahí cada 27 px añaden otra (o la quitan hacia arriba). Un recorrido continuo de 81 px en pasos de 1 px produce tres líneas más.

Cada cambio de `editor_lines` sigue devolviendo la tarea `resize_window_task(lines)` ya existente, que recoloca si hace falta y llama a `window::resize` con 455×`(377 + alto del editor)`. La ventana mantiene `resizable: false` y `decorations: false`.

El redimensionado conserva el **borde superior**: `rhex_platform::position_for_resize` usa la función pura `resized_origin` (ancho igual, `y = borde_superior`, acotado al área de trabajo). Al arrastrar hacia abajo se añaden líneas y la ventana crece **hacia abajo**: el borde superior no se mueve y el borde inferior (con la barra) baja, siguiendo al cursor. Al arrastrar hacia arriba se quitan líneas y el borde inferior sube, también con el superior fijo. Solo si el nuevo alto se saldría por el borde inferior del área de trabajo (o el ancho por el derecho), la ventana se desplaza hacia arriba (o la izquierda) lo justo para seguir visible; si el tamaño excede el área, se ancla arriba. El crecimiento automático por Intro/pegado usa la misma tarea y por tanto el mismo anclaje. D‑050 había usado un anclaje inferior (crecer hacia arriba); D‑052 lo revirtió a petición del usuario.

## 4. Archivos

- `crates/rhex-platform/src/lib.rs`: `PointerSample`, `logical_coordinate` y `pointer_sample`; `position_for_resize` vuelve a usar `resized_origin` (borde superior fijo, crece hacia abajo) tras retirar `resized_origin_from_bottom` (D‑052); unitaria nueva del anclaje.
- `crates/rhex-app/src/app.rs`: `EditorResizeDrag`, campos y accesos de solo lectura `is_resizing_editor()` / `editor_bar_hovered()`, `begin_editor_resize`, `apply_editor_resize_sample`, `end_editor_resize`, `window_handle_task`; mensajes nuevos y exclusión de la persistencia.
- `crates/rhex-app/src/lib.rs`: oyente condicional de puntero dentro de `subscription`.
- `crates/rhex-app/src/view.rs`: `editor_resize_bar` en lugar de `editor_size_bar`.
- `crates/rhex-app/src/theme.rs`: estilos de la barra y de su asa; se retira `editor_step_button` y, en D‑051, `editor_resize_text`.
- `crates/rhex-app/tests/titlebar_editor_layout.rs`: pruebas reescritas para el arrastre.

## 5. Verificación

Comandos ejecutados:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
cargo test --workspace --release --offline
cargo build -p rhex-app --offline
```

Resultado: **162 pruebas verdes en debug y release** (40 del núcleo incluyendo 1 doctest, 16 de `rhex-platform` y 106 de `rhex-app`), 657/657 expresiones y 310/310 unidades, Clippy `-D warnings`, formato y builds limpios. Las dos unitarias de geometría de `app.rs` siguen fijando 455×406, +27 px por línea y 455×649.

Pruebas de estado de `tests/titlebar_editor_layout.rs`:

- `arrastrar_la_barra_cambia_el_alto_por_lineas_y_respeta_los_limites`: 10 px hacia abajo no cambian nada y 14 px hacia abajo añaden una línea; un arrastre amplio llega a 10 y a 1; el exceso en los topes se absorbe e invertir la marcha responde; soltar ignora muestras posteriores; un segundo arrastre toma su propia referencia; una muestra con el botón soltado o `None` cancela; 81 px hacia abajo en pasos de 1 px añaden tres líneas.
- `intro_y_pegado_multilinea_hacen_crecer_el_editor_y_mantienen_el_calculo`: el crecimiento automático por Intro y pegado sigue funcionando; arrastrar hasta una línea no modifica `1+2\n*3` ni su resultado (7) y mover el cursor no revierte la reducción.
- `restaurar_una_expresion_multilinea_ajusta_el_alto_y_el_cambio_de_pestana_lo_respeta`: restaurar `6*\n7` arranca con dos líneas; arrastrar a una y cambiar de pestaña no lo revierte; volver a arrastrar a dos sí.
- `acciones_de_ventana_no_escriben_archivos_de_sesion_o_ajustes`: hover, inicio, muestras, fin de arrastre, HWND, arrastre de la ventana, minimizar y cerrar no escriben; `ToggleAlwaysOnTop` sí persiste.

Pruebas nuevas de plataforma: `el_muestreo_del_puntero_convierte_a_pixeles_logicos_segun_el_dpi` (96/144 DPI y DPI cero; sin ventana devuelve `None`) y `crecer_conserva_el_borde_superior_y_crece_hacia_abajo` (crecer o encoger 27 px no mueve el origen, si no cabe abajo se desplaza hacia arriba solo lo necesario, con el alto justo se pega al borde inferior y el borde derecho se mantiene dentro del área).

### Sonda de redimensionado en tiempo de ejecución

Se usó un ejemplo temporal (eliminado después) que, tras el primer evento de ventana, llamaba a `App::update` con muestras simuladas del puntero cada vez más abajo (`500 → 513 → 527 → 554 → 581 → 608 → 635`) y devolvía a iced las tareas reales de redimensionado. La ventana real pasó de `(733, 337) 455×406` a `(733, 337) 455×541` en unos 90 ms: cinco líneas de 27 px más, el origen no cambió y el borde inferior bajó de 743 a 878. Confirma que `iced::window::resize` funciona con `resizable: false`, que el arrastre por etapas redimensiona de verdad la ventana y que el anclaje superior la hace crecer hacia abajo, sin tocar `%APPDATA%`.

### Capturas

Tomadas con Computer Use sobre ejecutables de demostración con estado sembrado y sin rutas de persistencia. Las cuatro se tomaron de nuevo el 22‑12‑2026 tras D‑051, sin leyenda visible y con el asa centrada:

- [Una línea, barra en reposo](../fase2/capturas/ventana-barra-altura-una-linea.png) — 455×406.
- [Barra con el puntero encima](../fase2/capturas/ventana-barra-altura-hover.png) — estado `EditorBarHover(true)`; 455×406.
- [Barra durante el arrastre, con tres líneas visibles](../fase2/capturas/ventana-barra-altura-arrastrando.png) — estado `is_resizing_editor()`: franja verde azulada y asa amarilla centrada, sin texto; 455×460.
- [Seis líneas visibles, barra en reposo](../fase2/capturas/ventana-barra-altura-seis-lineas.png) — tras la sonda de redimensionado; 455×541.

### Lo que no se pudo verificar

El escritorio de la sesión no concede entrada de sistema a Computer Use (`systemInput: false`) y la entrada sintética por mensajes de ventana no llega a winit, como ya ocurría en D‑049. Por eso **no** se ha probado manualmente el gesto completo con un ratón físico: pulsar la barra, arrastrar fuera de ella, soltar en el escritorio y comprobar que el botón, el foco y la captura del puntero se comportan como describe §3. Los estados intermedios se verificaron con pruebas de estado, con muestras simuladas y con capturas sembradas; el redimensionado real de la ventana sí se comprobó con la sonda.

## 6. Límites y pendientes

- Falta la prueba manual real del arrastre y del hover con ratón físico (y de que el cursor ↕ aparece sobre la barra).
- El máximo de diez líneas, el paso de 27 px, el umbral de media línea, los colores y los textos son decisiones propias; el original no se observó para este control. En monitores pequeños no se reduce el máximo automáticamente: `position_for_resize` recoloca la ventana dentro del área de trabajo.
- El anclaje superior (crecer hacia abajo) es el de D‑049; D‑050 lo había cambiado provisionalmente a inferior y D‑052 lo restableció a petición del usuario. Si al crecer no cabe, la ventana se desplaza hacia arriba lo mínimo para no salir del área de trabajo.
- La barra responde solo al botón principal del ratón (y por tanto a la captura de ratón de Windows). No se añadió un sustituto de teclado para cambiar la altura ni se contempla arrastre táctil.
- La altura no se persiste como preferencia; las expresiones multilínea sí se restauran y ajustan el alto de arranque.
- El tiempo de actualización depende de iced: cada movimiento de puntero produce una lectura síncrona del cursor y, si cambia el número de líneas, una petición de redimensionado; no se hizo ninguna medición de fluidez con ratón físico.

## 7. Ajuste D‑051 — sin leyenda visible y asa centrada · 22‑12‑2026

A petición directa del usuario se elimina la leyenda «Arrastra para cambiar la altura…» de la barra y las tres rayas horizontales pasan al centro de la franja. `editor_resize_bar` contiene ahora solo el asa, centrada con `align_x(Alignment::Center)` y `align_y(Alignment::Center)` dentro de los mismos 18 px. El texto que antes se veía en la barra se traslada al tooltip existente (`with_hint`, por tanto sigue la casilla «Mostrar pistas»): «Arrastra para cambiar la altura · N líneas» en reposo y «N líneas · suelta para fijar la altura» durante el arrastre. Se conservan el fondo, el asa, los colores de reposo/hover/arrastre, el cursor ↕, el arrastre, la geometría y la persistencia. Se retira `theme::editor_resize_text`, que ya no se usa.

Validación: sin cambios de lógica ni de pruebas de estado (siguen pasando las **162 pruebas verdes en debug y release**, Clippy `-D warnings`, formato y builds limpios). Las cuatro capturas de la §5 se recapturaron con estados sembrados y muestran la barra sin texto y el asa centrada. La prueba manual con ratón físico —incluido ver el tooltip real al pasar el puntero— sigue pendiente porque Computer Use no concede entrada de sistema en esta sesión.


## 8. Ajuste D‑052 — la ventana crece hacia abajo · 22‑12‑2026

A petición directa del usuario se corrige el sentido del crecimiento: en lugar de crecer hacia arriba, la calculadora crece **hacia abajo**. El cambio es en `rhex_platform::position_for_resize`, que vuelve a llamar a la función pura `resized_origin` (borde superior e izquierdo fijos si el nuevo tamaño cabe). Con este anclaje, añadir líneas baja el borde inferior de la ventana (con la barra) y quitarlas lo sube; el borde superior no se mueve en ninguno de los dos sentidos. D‑053 fija después qué movimiento del puntero añade o quita líneas. Si el nuevo alto se saldría por el borde inferior del área de trabajo, `resized_origin` desplaza la ventana hacia arriba solo lo necesario (y de forma análoga a la izquierda si no cabe en ancho); nunca la mueve si cabe donde está. El crecimiento automático por Intro/pegado usa la misma tarea.

Cambios: se retira `resized_origin_from_bottom` (añadida en D‑050) y su unitaria; `position_for_resize` documenta y aplica de nuevo el anclaje superior; `app.rs::resize_window_task` actualiza su comentario. La unitaria nueva `crecer_conserva_el_borde_superior_y_crece_hacia_abajo` fija que crecer o encoger no mueve el origen si cabe, que con el alto justo se pega al borde inferior y que el borde derecho sigue dentro del área. El arrastre, la barra visual (D‑051), la geometría y la persistencia no cambian.

Validación: **162 pruebas verdes en debug y release** (40 núcleo incluyendo 1 doctest, 16 `rhex-platform`, 106 app), 657/657 expresiones, 310/310 unidades, Clippy `-D warnings`, formato y builds limpios. La sonda temporal de redimensionado (eliminada después) confirmó con la ventana real el paso de `(733, 337) 455×406` a `(733, 337) 455×541`: el borde superior sigue en 337 y el inferior baja de 743 a 878. Las capturas de §5 siguen siendo válidas (son el contenido de la ventana, independiente de su origen en pantalla). Sigue pendiente la prueba manual del arrastre con ratón físico; Computer Use no concede entrada de sistema en esta sesión.


## 9. Ajuste D‑053 — gesto directo: hacia abajo crece, hacia arriba decrece · 22‑12‑2026

A petición directa del usuario se corrige la inversión del gesto. Con el crecimiento ya hacia abajo (D‑052), el arrastre estaba invertido: subir el puntero agrandaba la ventana. Ahora el movimiento es **proporcional al crecimiento**: mover el puntero hacia abajo añade líneas y hace crecer la ventana hacia abajo (el borde inferior, con la barra, sigue al cursor); moverlo hacia arriba quita líneas y encoge la ventana desde el borde inferior, que sube con el cursor. El borde superior sigue fijo salvo que no quepa, como en D‑052.

El cambio es una línea en `App::apply_editor_resize_sample`: el acumulador pasa de `last_y − y` a `y − last_y` antes de aplicar el umbral de media línea y los topes de 1 y 10 (sin cambios). Se actualizan el comentario de la función y el de `view.rs::editor_resize_bar`. Las pruebas de estado se reescribieron con el nuevo sentido: 14 px hacia abajo añaden la primera línea, cada 27 px otra, los topes de 10 y 1 absorben el exceso, 81 px hacia abajo en pasos de 1 px añaden tres líneas; los auxiliares de las pruebas de pegado/restauración ahora encogen hacia arriba (`sample(0)`) y crecen una línea hacia abajo (`600 → 627`). Ningún cambio en la barra visual (D‑051), el anclaje (D‑052), la geometría ni la persistencia.

Validación: **162 pruebas verdes en debug y release** (40 núcleo incluyendo 1 doctest, 16 `rhex-platform`, 106 app), 657/657 expresiones, 310/310 unidades, Clippy `-D warnings`, formato y builds limpios. La sonda temporal, ahora con muestras cada vez más abajo (`500 → 513 → 527 → 554 → 581 → 608 → 635`), confirmó con la ventana real el paso de `(733, 337) 455×406` a `(733, 337) 455×541`: cinco líneas más, el origen no cambia y el borde inferior baja de 743 a 878. Sigue pendiente la prueba manual del arrastre con ratón físico; Computer Use no concede entrada de sistema en esta sesión.

## 10. Ajuste D‑056 — hueco superior y esquinas superiores redondeadas · 22‑12‑2026

A petición directa del usuario, la barra de arrastre se separa **4 px** de los botones que tiene encima y cambia su silueta para lucir redondeada arriba y recta abajo.

- `crates/rhex-app/src/view.rs`: entre `bottom_section(app)` y `editor_resize_bar(app)` se añade un `Space` fijo de 4 px. El hueco queda fuera del `mouse_area` de la barra, por lo que no activa el arrastre ni publica mensajes.
- `crates/rhex-app/src/theme.rs`: `editor_resize_bar` invierte el radio del borde. Las esquinas superiores usan **5 px** y las inferiores **0 px** (base recta). Se conservan el borde de 1 px, los colores de reposo/hover/arrastre, el asa centrada de tres trazos, el cursor ↕, la pista y toda la lógica de D‑050–D‑054.
- `crates/rhex-app/src/app.rs`: el hueco amplía la geometría base en 4 px. `BASE_BODY_HEIGHT` pasa de 376 a 380 px; una fila visible mide **455×410** y siete **455×572**. El editor mantiene su alto de 29 px más 27 px por fila, el ancho fijo de 455 px, los topes de 1–7 filas y el crecimiento hacia abajo; solo cambia el alto base. Se actualizan las dos expectativas de `window_layout_tests` afectadas (410 y 572) y los comentarios de `window_size_for_lines` en `lib.rs`.

Validación: **172 pruebas verdes en debug y release** (40 núcleo incluyendo 1 doctest, 16 `rhex-platform`, 116 `rhex-app`), 657/657 expresiones, 310/310 unidades, Clippy `-D warnings`, formato y build principal limpios. Sin pruebas nuevas: se actualizan las unitarias de geometría existentes y el resto de la suite cubre los mensajes, el arrastre y el doble clic sin cambios.

### Captura real

Se capturó la ventana real con una utilidad temporal y estado sembrado (`1234567+1`) sin rutas de persistencia; la utilidad y sus artefactos se eliminaron y el binario principal se reconstruyó.

- [Ventana con la nueva barra de arrastre](../fase2/capturas/ventana-barra-arrastre-redondeada.png): 455×410 px. La barra de 18 px ocupa todo el ancho útil, aparece separada de los botones de funciones/memoria y muestra las dos esquinas superiores redondeadas con la base recta.
- [Detalle ampliado del pie](../fase2/capturas/detalle-barra-arrastre-redondeada.png): recorte 2× de la zona inferior (la captura original es la anterior).

En la captura se comprobó que las filas de la barra empiezan en y≈392 (4 px más abajo que antes) y que el borde inferior llega recto hasta x=6 y x=448. Sigue pendiente la prueba manual del arrastre con ratón físico, igual que en los apartados anteriores.
