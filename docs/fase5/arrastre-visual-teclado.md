# Arrastre visual en la configuración de teclado — D‑067

**Fecha:** 22‑12‑2026. **Estado:** implementado y validado con la suite, Clippy, formato, builds y capturas reales con estado sembrado. Falta la prueba manual con ratón físico. **Corrección posterior (D‑068):** al pulsar una fila de la lista, la lista ya no pierde su desplazamiento.

## 1. Petición y diagnóstico

El usuario pidió: «En la ventana de configuración de teclado, arregla el arrastre para que muestre un arrastre visual, porque actualmente el usuario no ve un feedback mientras arrastra (se muestra el puntero de ratón normal).»

Antes de este cambio, la pestaña **Teclado** ya distinguía pulsar (`KeyboardDragStart`), soltar sobre una posición (`KeyboardDropSlot`) y cancelar (`KeyboardDragCancel`); mientras había un arrastre activo todas las posiciones de la vista previa se teñían de amarillo pálido y la línea de instrucción cambiaba. Pero nada seguía al puntero: el ratón conservaba la flecha normal y no había ninguna ficha junto al cursor que identificara lo que se estaba arrastrando. Además, el estado de arrastre se limpiaba con cualquier mensaje ajeno y no se escuchaba el movimiento del puntero, así que no existía una posición con la que dibujar un indicador.

Es un cambio de presentación y de respuesta al puntero; no se ejecutó el oráculo y no se añadieron acciones ni recursos ajenos.

## 2. Qué se ve ahora

- **Ficha flotante:** mientras se arrastra un elemento del inventario o una tecla asignada se ve una pequeña ficha oscura (azul petróleo, texto blanco en negrita, borde amarillo y sombra) con la etiqueta de lo arrastrado: `inventory_label()` si viene del inventario y `label()` si se arrastra desde una tecla. Acompaña al puntero con un desplazamiento de +12/+12 px y, cerca de los bordes derecho o inferior del panel, se recoloca hacia dentro para no quedar recortada.
- **Cursor de agarre:** las filas del inventario y las teclas asignadas muestran `mouse::Interaction::Grab` al pasar por encima; durante el arrastre toda la pestaña usa `Interaction::Grabbing` en lugar de la flecha normal. En Windows, winit traduce ambos a `IDC_SIZEALL` (la flecha de movimiento de cuatro puntas).
- **Mismo estado de arrastre:** las posiciones siguen resaltándose en amarillo pálido (`keyboard_slot_tile(_, dragging)`) y la instrucción sigue indicando si se asigna un elemento o se intercambian teclas.
- **Cancelación más robusta:** soltar el botón sobre cualquier punto no interactivo del panel, o salir del panel mientras se mantiene pulsado, emite `KeyboardDragCancel` y apaga la ficha; antes el estado podía quedar colgado hasta el siguiente mensaje. El flujo de soltar sobre una posición (`KeyboardDropSlot`) y sobre una fila del inventario (cancelar) no cambia.

## 3. Cómo funciona

- `Message::KeyboardDragMove(iced::Point)` lleva la posición local del puntero dentro del panel de la pestaña Teclado. `SettingsState.drag_pointer: Option<Point>` guarda esa última posición: se actualiza con cada movimiento, haya o no arrastre, para que la ficha pueda aparecer en el mismo instante de la pulsación.
- El `mouse_area` exterior de `settings_keyboard_panel` (la pestaña completa) publica `on_move(Message::KeyboardDragMove)`, `on_release(Message::KeyboardDragCancel)` y `on_exit(Message::KeyboardDragCancel)`. Los `mouse_area` interiores de inventario y posiciones conservan sus mensajes y siguen recibiendo el clic (la capa exterior solo actúa cuando el contenido no captura el evento).
- `keyboard_drag_ghost(state)` construye la ficha con `theme::keyboard_drag_ghost`; se monta como una segunda capa del mismo `stack` que el panel, con relleno izquierdo/superior igual a la posición local, de modo que las coordenadas de `on_move` y las de la capa coinciden sin conversiones de ventana. Para recolocar la ficha cerca de los bordes se usan el ancho y alto del cuerpo de Configuración (constantes de la ventana y `SECONDARY_BODY_PADDING_X/Y`, que ahora también usa `secondary_window_shell`) y un ancho aproximado proporcional a la longitud de la etiqueta.
- `Message::KeyboardDragMove` está en las exclusiones de `should_persist`: mover el ratón no escribe archivos. También está en la lista de mensajes que no cancelan el arrastre. `KeyboardDragCancel` limpia `drag_pointer`.
- `WindowReady` y `WindowHandleReady(_)` ya no cancelan el arrastre: son avisos de ciclo de vida de la ventana (creada, enfocada, movida…), no acciones del usuario. Antes, un evento de ventana podía apagar la ficha a mitad de arrastre.
- Nuevos accesores públicos de consulta para pruebas: `App::settings_keyboard_dragging()` y `App::settings_keyboard_drag_pointer()`.

Archivos tocados:

- `crates/rhex-app/src/app.rs`: variante `KeyboardDragMove`, campo `drag_pointer`, transiciones, accesores, exclusiones de persistencia y de cancelación.
- `crates/rhex-app/src/view.rs`: `settings_keyboard_panel` (mouse_area exterior, cursores, capa flotante), `keyboard_drag_ghost`, constantes de márgenes del cuerpo secundario.
- `crates/rhex-app/src/theme.rs`: estilo `keyboard_drag_ghost`.
- `crates/rhex-app/tests/keyboards.rs`: cinco pruebas nuevas.

## 4. Validación

- **233 pruebas verdes** en debug y release (41 núcleo incluyendo 1 doctest, 20 `rhex-platform` y 172 app), 657/657 expresiones y 310/310 unidades; `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --offline -- -D warnings` y builds debug/release limpios. Tras la corrección de §6 la cifra es **234** (173 app).
- Nuevas en `crates/rhex-app/tests/keyboards.rs`:
  - `el_arrastre_sigue_al_puntero_y_se_limpia_al_cancelar`: el movimiento durante el arrastre no lo cancela, actualiza la posición y `KeyboardDragCancel` la limpia; soltar sobre una posición tras varios movimientos sigue asignando.
  - `arrastrar_una_tecla_asignada_conserva_el_indicador_hasta_soltar`: arrastrar desde una tecla asignada mantiene el indicador y el destino intercambia como antes.
  - `los_avisos_de_ciclo_de_vida_de_la_ventana_no_cancelan_el_arrastre`: `WindowReady`/`WindowHandleReady` no apagan el arrastre.
  - `mover_el_puntero_durante_el_arrastre_no_escribe_archivos`: los movimientos del arrastre no crean ni reescriben el archivo de teclados; soltar sí persiste.
  - `la_vista_del_arrastre_se_construye_incluso_en_los_bordes`: la vista con la ficha activa se construye con el puntero en el centro y en la esquina inferior derecha.
- Capturas reales de estados sembrados con `run_with_app_and_messages` y `PrintWindow` (el harness temporal `examples/demo_arrastre.rs` se eliminó y el binario principal se reconstruyó):
  - [Ficha «Abs» siguiendo al puntero](../fase5/capturas/ventana-teclado-arrastre.png).
  - [Ficha recolocada cerca del borde inferior derecho](../fase5/capturas/ventana-teclado-arrastre-borde.png).
  - [Arrastre de una tecla asignada para intercambiarla](../fase5/capturas/ventana-teclado-arrastre-intercambio.png).
- Límite de la verificación: en este entorno `SetCursorPos` devuelve acceso denegado y los `WM_MOUSE*` publicados no llegan a winit, así que el arrastre físico con ratón no se pudo ejecutar aquí (CUA tampoco inyecta entrada real). Las pruebas de estado cubren la secuencia de mensajes y las capturas, el dibujo de la ficha; el gesto físico queda pendiente de prueba manual.

## 5. Decisiones propias y límites

- La ficha flotante y el cambio de cursor son una decisión propia de presentación; no se observó el feedback de arrastre del original VCL.
- No se resalta de forma especial la posición destino bajo el puntero: todas las posiciones siguen en amarillo pálido mientras dura el arrastre, como antes.
- La ficha usa la etiqueta ya visible en el origen (inventario o tecla); si la etiqueta de la tecla incluye `(`, la ficha también.
- Si el puntero sale del panel de la pestaña (por ejemplo hacia la barra de título) el arrastre se cancela.

## 6. Corrección posterior (D‑068): el clic conserva el desplazamiento de la lista

El usuario avisó de que, al pulsar un elemento del inventario, la lista saltaba al principio y se perdía de vista la fila seleccionada. La causa era la capa flotante condicional de D‑067: la vista devolvía `mouse_area(stack([panel, ghost]))` solo mientras había arrastre y `mouse_area(panel)` el resto del tiempo. Al cambiar el tipo del contenido exterior justo en la pulsación, la reconciliación de árboles de iced (`Tree::diff`) recreaba todo el subárbol y con él el estado interno del `scrollable` del inventario, que volvía a desplazamiento 0.

Ahora `settings_keyboard_panel` monta **siempre** `stack(layers)` con el panel como primera capa y añade la ficha como segunda capa solo si está activa. La forma del árbol por el camino de la lista es la misma antes, durante y después del arrastre; los estados (incluido el desplazamiento) se conservan. El resto de la vista no cambia: la captura de la pestaña sin arrastre coincide píxel a píxel con la de D‑066.

Prueba de regresión unitaria en `view.rs` (`view::tests::empezar_el_arrastre_no_recrea_el_estado_del_inventario`): construye el árbol de la vista sin arrastre, lo reconcilia con la vista durante el arrastre y comprueba que siguen vivos todos los nodos con estado que existían antes (incluido el del `scrollable`). Fallaba antes de la corrección y pasa después.

Validación tras la corrección: **234 pruebas verdes** en debug y release (41 núcleo, 20 `rhex-platform`, 173 app), 657/657 expresiones, 310/310 unidades, `cargo fmt --all -- --check`, Clippy `-D warnings` y builds limpios. Se recapturaron las tres capturas de la ficha con el binario corregido.
