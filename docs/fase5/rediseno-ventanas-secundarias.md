# Rediseño de las ventanas secundarias — D‑066

**Fecha:** 22‑12‑2026. **Estado:** implementado y validado con la suite, Clippy, formato, builds y capturas reales de estados sembrados. Queda pendiente la prueba manual con ratón y teclado físicos.

> **Nota de vigencia (D‑069, 22‑12‑2026):** la ventana principal adopta también esta paleta de tarjetas, controles claros y estados amarillos, con medidas nuevas de 455×448–455×610. Las referencias de esta ficha a la ventana principal anterior (455×410–455×572 y aspecto heredado) son históricas; véase [rediseño de la ventana principal](rediseno-ventana-principal.md).

## 1. Petición y diagnóstico

El usuario pidió arreglar las ventanas secundarias de la calculadora porque resultaban «horribles, incoherentes con el tema de la ventana principal y poco cómodas». Las seis ventanas independientes (Unidades, Columna de números, Configuración, Historial, Funciones y constantes y Variables de usuario) tenían todavía el marco nativo oscuro, fondos blancos de tarjeta, listas con bordes rectos, filas de 16–18 px, texto de 9–11 px, casillas ASCII `[x]`/`[ ]` y botones pequeños de estilo antiguo. La ventana principal, en cambio, ya tenía barra de título propia azul petróleo, marca amarilla `rH`, fondo gris azulado, pantalla azul y estados activos amarillos.

El rediseño no cambia ningún dato, cálculo, atajo ni flujo funcional: es una decisión propia de presentación (D‑066).

## 2. Lenguaje visual común

- **Barra de título propia** en las seis ventanas, con la misma marca `rH`, el mismo azul petróleo, los mismos botones de minimizar y cerrar, zona de arrastre y pistas. Sustituye a la barra nativa (`decorations: false`), de modo que el usuario ve una sola familia visual al cambiar entre la calculadora y sus ventanas.
- **Fondo gris azulado** `#DAE3EA` y tarjetas claras `#F6F9FC` con borde azul grisáceo, esquinas de 6–8 px y sombra muy leve. Los paneles de listas y tablas usan blanco azulado, borde fino y barras de desplazamiento finas y redondeadas.
- **Controles**: botones de 28 px de alto, radio 5 px, cara clara con relieve suave; acción principal azul petróleo con texto blanco; deshabilitados apagados con contraste legible; pestañas y opciones segmentadas con el amarillo de la calculadora para el estado activo.
- **Tipografía y espaciado**: textos de 11,5–12,5 px en lugar de 9–11 px; filas de listas de 24–28 px; separación de 6–12 px entre bloques; títulos de sección en azul de texto de la casa.
- **Casillas reales**: cuadro de 16×16 con marca vectorial (`MenuIcon::Check`), toda la fila clicable y resaltado suave al pasar el puntero. Se retiran las cadenas `[x]` y `[ ]` de la interfaz.
- **Lecturas destacadas**: el resultado del conversor reutiliza el azul de pantalla de la calculadora; el resultado de la columna conserva el amarillo de visor con texto azul oscuro y tamaño de 14 px en negrita.

## 3. Cambios por ventana

| Ventana | Tamaño total nuevo | Cambios principales |
|---|---|---|
| Conversor de unidades | 520×480 (antes 448×358) | Lista de categorías con encabezado, filas de 24 px y selección azul petróleo; campo «Cantidad» alineado a la derecha; panel de resultado azul con dos líneas en negrita; listas «Origen»/«Destino» con selección roja/verde sobria y encabezados; ayuda y cierre en el pie. |
| Columna de números | 430×450 (antes 360×362) | Barra de cinco acciones de 28 px; tabla con encabezados «Expresión» y «Valor», filas de 27 px, selección azul petróleo y edición en línea más alta; panel de opciones en tarjeta con segmentos amarillos; resultado amarillo de 34 px y ayuda en el pie. |
| Historial de expresiones | 390×340 (antes 320×240) | Tarjeta de lista con filas de 52 px; la entrada más reciente se distingue en azul suave y la que espera confirmación en amarillo; texto de resultado en azul; botón de borrar discreto que se vuelve rojo al pasar el puntero; estado vacío centrado con icono; confirmación de recuperación en tarjeta centrada. |
| Configuración | 520×480 (antes 448×360) | Pestañas de 28 px; General con tarjeta de dos columnas para las nueve casillas (sin texto cortado ni filas de una sola línea apretadas) y tarjeta del separador con vista previa azul; Teclado con inventario y vista previa en tarjetas; Idioma con tarjetas grandes de selección; pie con Aceptar como acción principal. |
| Funciones y constantes | 500×480 (antes 448×366) | Filtro y Ayuda en una fila; pestañas Todas/Integradas/Usuario; lista con filas de 27 px y selección azul petróleo; tarjeta de detalles de 64 px; acciones de 28 px con Insertar como principal; casilla real «Limpiar expresión»; formulario de función en tarjeta con campos más altos y botones Guardar/Cancelar alineados a la derecha. |
| Variables de usuario | 500×460 (antes 448×360) | Cabecera con título y Ayuda; lista de filas de 28 px con columnas Nombre/Valor; formulario en tarjeta con etiquetas, campos de 30 px y acciones Guardar/Cancelar; barra inferior de acciones con Insertar como principal. |

## 4. Ayudas y superposiciones

La ayuda contextual de las ventanas secundarias se ha rehecho con el mismo lenguaje visual: cabecera azul, texto de 11,5 px, ancho adaptado al ancho disponible, barra de desplazamiento propia y botón de cierre de 28 px. Los paneles miden 380 px en Columna, 428 px en Atajos (única que vive en la principal) y 464 px en el resto. La confirmación del historial usa ahora una tarjeta centrada compacta con botones Cancelar/Aceptar; antes el espaciador flexible de la fila de botones estiraba la tarjeta y separaba el texto de los botones.

## 5. Arquitectura e implementación

- `crates/rhex-app/src/theme.rs`: nuevas constantes de paleta secundaria y estilos propios (`secondary_window_background`, `secondary_card`, `secondary_panel`, `secondary_button`, `secondary_primary_button`, `secondary_tab`, `secondary_row`, `unit_choice_row`, `secondary_checkbox`, `secondary_check_row`, `secondary_danger_button`, `secondary_display`, `column_result_display`, `secondary_choice_card`, `secondary_separator`, `secondary_scrollable`). Se actualiza `history_row`, `form_input`, `modal_card`, `keyboard_inventory_row` y `keyboard_slot_tile`. La ventana principal conserva sus estilos y distribución.
- `crates/rhex-app/src/app.rs`: nuevos mensajes `BeginSecondaryWindowDrag(window::Id)` y `MinimizeSecondaryWindow(window::Id)`; los tamaños de las seis ventanas pasan a los valores de la tabla; `fixed_secondary_window_settings` usa `decorations: false`; las nuevas acciones no persisten datos.
- `crates/rhex-app/src/view.rs`: `secondary_window_shell` y `secondary_title_bar` montan la barra propia y el fondo común; las seis vistas se reescriben con los componentes nuevos. El botón de cerrar de cada barra reutiliza la limpieza ya existente de su ventana (`UnitsClose`, `ColumnClose`, `CloseHistory`, `SettingsCancel`, `ManagerClose`). Se conservan todas las pistas y acciones.
- `crates/rhex-app/src/i18n.rs`: nuevas claves propias con traducción inglesa: «Categoría», «Cantidad», «Origen», «Destino», «Expresión», «Limpiar expresión», «Minimizar esta ventana» y «Cerrar esta ventana».
- `crates/rhex-app/src/lib.rs`: `run_with_app_and_messages` (auxiliar de verificación visual, oculto en la documentación pública) permite arrancar con mensajes sembrados; el uso normal sigue pasando por `run_with_app`. La utilidad temporal `examples/demo_secundarias.rs` se eliminó al terminar.

Los tamaños son ahora el total de la ventana sin decoración nativa, incluida la barra propia de 30 px. Las ventanas siguen siendo fijas (no redimensionables) y se abren centradas.

## 6. Validación

- **228 pruebas verdes** en debug (41 `rhex-core` incluyendo 1 doctest, 20 `rhex-platform` y 167 `rhex-app`: 42 unitarias y 125 de integración), 657/657 expresiones y 310/310 unidades.
- Nuevas pruebas: `app::window_layout_tests::las_ventanas_secundarias_usan_barra_propia_y_tamano_comodo_fijo` (comprueba `decorations: false`, tamaño fijo y dimensiones) y `tests/secondary_windows.rs::arrastrar_o_minimizar_la_barra_propia_no_cierra_ni_reinicia_la_ventana`.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --offline -- -D warnings`, `cargo test --workspace --offline`, `cargo test --workspace --release --offline` y `cargo build -p rhex-app --offline` limpios.
- Capturas reales de ventanas con estado sembrado, sin rutas de persistencia y con el harness temporal ya eliminado. La captura se tomó de la ventana propia con `PrintWindow` desde un proceso auxiliar, sin interactuar con el escritorio del usuario. CUA agotó el tiempo de aprobación para el ejecutable de demostración, de modo que la comprobación de arrastre/clic físico con ratón y teclado queda pendiente de prueba manual; las rutas de estado de los nuevos mensajes están cubiertas por la suite.
- Se revisaron estados en español e inglés: Configuración General/Teclado/Idioma, Unidades (ángulo y temperatura), Columna normal y opciones, Historial con entradas/vacío/confirmación, Funciones con selección/usuario/formulario/sin resultados/ayuda, Variables normal/formulario y las ayudas superpuestas.

Capturas principales:

- [Configuración General](../fase5/capturas/ventana-independiente-configuracion.png)
- [Configuración · Teclado](../fase5/capturas/ventana-independiente-configuracion-teclado.png)
- [Configuración · Idioma](../fase5/capturas/ventana-independiente-configuracion-idioma.png)
- [Configuración en inglés](../fase5/capturas/ventana-independiente-configuracion-en.png)
- [Conversor de unidades](../fase5/capturas/ventana-independiente-unidades.png)
- [Conversor · temperatura](../fase5/capturas/ventana-independiente-unidades-temperatura.png)
- [Conversor en inglés](../fase5/capturas/ventana-independiente-unidades-en.png)
- [Columna de números](../fase5/capturas/ventana-independiente-columna.png)
- [Columna · opciones](../fase5/capturas/ventana-independiente-columna-opciones.png)
- [Historial de expresiones](../fase5/capturas/ventana-independiente-historial.png)
- [Historial vacío](../fase5/capturas/ventana-independiente-historial-vacio.png)
- [Historial · confirmación](../fase5/capturas/ventana-independiente-historial-confirmar.png)
- [Funciones y constantes](../fase5/capturas/ventana-independiente-funciones.png)
- [Funciones de usuario](../fase5/capturas/ventana-independiente-funciones-usuario.png)
- [Formulario de función](../fase5/capturas/ventana-independiente-funcion-formulario.png)
- [Variables de usuario](../fase5/capturas/ventana-independiente-variables.png)
- [Formulario de variable](../fase5/capturas/ventana-independiente-variable-formulario.png)
- [Ayuda de Unidades](../fase5/capturas/ventana-independiente-ayuda-unidades.png)
- [Ayuda de Configuración](../fase5/capturas/ventana-independiente-ayuda-configuracion.png)
- [Ayuda de Funciones](../fase5/capturas/ventana-independiente-ayuda-funciones.png)
- [Ayuda de Funciones en inglés](../fase5/capturas/ventana-independiente-ayuda-funciones-en.png)
- [Ayuda de Columna](../fase5/capturas/ventana-independiente-ayuda-columna.png)

## 7. Límites y pendientes

- Las seis ventanas siguen siendo de tamaño fijo; el rediseño no añade redimensionado libre ni persistencia de posición/tamaño.
- La prueba manual con ratón y teclado físicos queda pendiente: arrastrar la barra propia, minimizar desde ella, cerrar con su botón, hover real de botones/listas/casillas y desplazamiento de las listas. CUA no pudo iniciar el harness de demostración (tiempo de aprobación agotado) y la entrada sintética de ventana ya no llegaba a winit en pruebas anteriores.
- No se contrastó con el original: es una decisión de presentación propia que respeta la paleta y los códigos visuales de la ventana principal; no se copiaron recursos ni se ejecutó el oráculo.
- La ayuda de Atajos, Acerca de y los avisos de la ventana principal comparten `modal_card` y los estilos de botón actualizados, por lo que también mejoran ligeramente; su estructura y contenido no cambian.
