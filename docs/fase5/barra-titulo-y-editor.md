# Fase 5 — barra de título propia y editor de altura variable

**Fecha:** 21‑12‑2026. **Estado:** D‑049 implementado. Las pruebas automáticas, el formato, Clippy y las capturas de estados sembrados están verificados; falta la prueba manual con ratón y teclado reales del arrastre, los botones y el cierre.

> **Actualización D‑050 (misma fecha):** los botones `−`/`+` del pie descritos en §1–§3 y §7 se sustituyeron por una barra horizontal de arrastre. La geometría, los límites de 1 a 10 líneas, el crecimiento automático, la restauración y la no persistencia del alto siguen vigentes. D‑050 había cambiado el anclaje del redimensionado a inferior (crecer hacia arriba), pero D‑052 lo restableció al anclaje superior de esta ficha: la ventana crece hacia abajo conservando el borde superior. Véase [barra de altura arrastrable](barra-altura-arrastrable.md) §8.
>
> **Actualización D‑054 (22‑12‑2026):** el máximo de líneas visibles se reduce de 10 a 7; la ventana ajusta su altura automáticamente a las filas visuales del texto mientras se escribe, el doble clic en la barra alterna entre una fila y las necesarias (≤7), y si el texto supera 7 filas aparece una barra de desplazamiento y la alternativa de escalar el texto para que quepa. Las descripciones históricas de esta ficha sobre 1–10 líneas, 455×649 y el crecimiento solo por Intro/pegado quedan superadas por [editor automático](editor-automatico.md).
>
> **Actualización D‑055 (22‑12‑2026):** la cinta de estado ya no muestra la etiqueta `rHEXelon`; `grp` pasa antes que `dec` y ambos quedan al extremo izquierdo, mientras las bases siguen a la derecha. La marca descrita en §2 pertenece solo a la barra de título. El desplegable de decimales se reancla bajo el botón reubicado. Véase [cinta de utilidades](cinta-utilidades.md).
>
> **Actualización D‑056 (22‑12‑2026):** la barra de arrastre inferior queda separada 4 px de los botones superiores y usa esquinas superiores redondeadas de 5 px con base recta; el alto base pasa a 455×410 (455×572 con siete filas). Véase [barra de altura arrastrable](barra-altura-arrastrable.md) §10.
>
> **Actualización D‑069 (22‑12‑2026):** la ventana principal renueva su presentación con tarjetas claras, controles más altos, barra de menús de 24 px y una geometría de **455×448** con una fila y **455×610** con siete. La barra de título propia, el editor automático y el gesto de la barra de altura se conservan. Véase [rediseño de la ventana principal](rediseno-ventana-principal.md).

## 1. Petición y alcance

El usuario pidió cuatro cambios directos sobre la interfaz:

1. quitar la barra de título nativa y dibujar una propia;
2. poner un botón de «Siempre encima» a la derecha de esa barra;
3. permitir que la calculadora crezca o decrezca verticalmente para mostrar más o menos líneas del editor de expresiones, que antes tenía una sola línea fija;
4. trasladar las funciones de agrupación y decimales a la izquierda de la fila donde están `bin`, `oct`, `dec` y `hex`.

No se ejecutó el oráculo ni se añadieron recursos del original. La disposición, los iconos de texto, los colores, los límites y los textos de ayuda son decisiones propias de este incremento (D‑049); no se presentan como comportamiento observado de HEXelon MAX.

## 2. Barra de título personalizada

- `run_with_app` configura la ventana con `decorations: false` y `resizable: false`. Ya no hay barra de título, botones ni marco de Windows alrededor del contenido.
- `view()` dibuja ahora `title_bar(app)` fuera de la pila de capas. Así la barra propia sigue disponible aunque haya abiertos el prompter, un menú, un gestor, los ajustes o una ayuda.
- La barra mide 30 px. Contiene una insignia propia `rH` amarilla, el nombre `rHEXelon`, una zona libre que inicia el arrastre y los botones de la derecha.
- **Arrastre:** la zona libre es un `mouse_area` que publica `Message::BeginWindowDrag`; `window_drag_task` llama a `iced::window::drag`. Winit inicia el mismo bucle nativo de movimiento no cliente que antes usaba la barra del sistema, por lo que la subclase de ajuste a bordes D‑040 sigue siendo la que decide si la ventana se pega al soltar.
- **Siempre encima:** el botón «Siempre encima» está a la derecha de la barra, antes de minimizar y cerrar. Envía el mismo `Message::ToggleAlwaysOnTop` que Ctrl+T y Opciones; se pone amarillo cuando está activo, llama a `window::change_level` y conserva la persistencia `always_on_top` existente.
- **Minimizar:** reutiliza `Message::MinimizeWindow` y `window::minimize(id, true)`, con la misma semántica de bandeja que Esc.
- **Cerrar:** publica `Message::CloseWindow`; `close_window_task` obtiene el HWND y llama a `rhex_platform::request_window_close`, que publica `WM_CLOSE` con `PostMessageW`. Así se conserva la semántica nativa: la subclase de bandeja puede ocultar la ventana si el icono está registrado; si no, el mensaje llega a iced y cierra. «Archivo → Salir» y el Salir de la bandeja no cambian. Solo si no se puede publicar `WM_CLOSE` se usa `iced::window::close` como respaldo.
- No se añade maximizar. La versión anterior tampoco era redimensionable y el ancho sigue fijo en 455 px; el alto se gestiona con el control de líneas descrito abajo.
- Los mensajes puramente de ventana (`BeginWindowDrag`, `CloseWindow`, `GrowEditor`, `ShrinkEditor`, `MinimizeWindow`, `WindowReady` y teclas globales) no escriben sesión, ajustes, usuarios, teclados ni columna. Las acciones que sí cambian estado persistible siguen guardando como antes.

## 3. Editor vertical: de una a diez líneas

El estado `App.editor_lines` empieza en una línea visible y se limita a **1–10**. La geometría se centraliza en `app.rs`:

| Elemento | Medida |
|---|---:|
| Ancho lógico | 455 px |
| Barra de título propia | 30 px |
| Cuerpo con una línea | 376 px |
| Editor con una línea | 29 px |
| Cada línea adicional del editor | 27 px |
| Ventana con una línea | 455 × 406 px |
| Ventana con diez líneas | 455 × 649 px |

Cada línea adicional aumenta exactamente 27 px el editor, el panel de visualización y la ventana; la botonera, el pie y la barra de título no cambian de tamaño. `display_section` usa `editor_height_for_lines()` y `run_with_app` usa `window_size_for_lines()` para el tamaño inicial.

El pie sustituye el antiguo marcador `▼` por un control real: `Editor  −  N líneas  +`. El botón `−` reduce una línea visible y encoge la ventana; `+` añade una y la hace crecer. En los extremos el botón correspondiente queda deshabilitado, con estilo gris claro y pista propia. Los botones usan `Message::ShrinkEditor` y `Message::GrowEditor`, y ambos tienen pista cuando las pistas están activas.

Reglas de crecimiento y reducción:

- Pulsar `+` o `−` cambia solo la cantidad de líneas visibles. `−` no borra ni modifica la expresión; si el texto ocupa más líneas de las visibles, el editor conserva el contenido y puede desplazarse internamente.
- Introducir un salto de línea o pegar texto con más líneas hace crecer la ventana automáticamente hasta mostrar el contenido, con el límite de diez. La comprobación compara el número de líneas del editor antes y después de la edición.
- Mover el cursor, cambiar de calculadora o redibujar no deshace una reducción manual. La ventana solo crece automáticamente cuando una edición añade líneas por encima de las que ya había.
- Restaurar una sesión con expresiones multilínea ajusta el alto de arranque a la expresión restaurada más larga, hasta diez líneas. La cantidad de líneas visibles no se guarda como preferencia: sin expresiones multilínea se arranca de nuevo con una línea.
- `resize_window_task` usa `rhex_platform::position_for_resize` antes de redimensionar. La función pura `resized_origin` conserva el origen si el nuevo alto cabe; si al crecer se saldría del área de trabajo (`rcWork`), mueve la ventana solo lo necesario hacia arriba. Una ventana ya fuera del área se recoloca dentro de ella. En la práctica, el nuevo alto se aplica con `window::resize` en el mismo lote de tareas que la recolocación.

Para que Enter y el pegado multilínea funcionen como una edición normal, el editor ya admitía `Edit::Enter`; el problema era que la fila oculta no se veía con el alto fijo anterior. El léxico del núcleo ignora el espacio en blanco, incluidos los saltos de línea, por lo que una expresión como `1+2\n*3` sigue evaluándose (7) sin lógica matemática nueva en la interfaz.

## 4. Decimales y agrupación en la fila de bases

> **Disposición vigente desde D‑055:** `[grp on/off] [dec auto|0…6] … [bin][oct][dec][hex]`, sin la marca `rHEXelon` en la cinta. Lo que sigue describe el cambio de D‑049, superado en el orden y la marca por [cinta de utilidades](cinta-utilidades.md).

- `digits_button(app)` (`dec auto` o `dec 0`…`dec 6`) y `grouping_button(app)` (`grp on/off`) se trasladaron de `strip_row` a `display_section`, en la misma fila que `rHEXelon`, `bin`, `oct`, `dec` y `hex`.
- Quedan **a la izquierda** de las cuatro bases: `rHEXelon … [dec auto] [grp on] [bin][oct][dec][hex]`.
- Conservan sus mensajes, estilos, pistas y estados por calculadora. `grp on` sigue en amarillo; la base activa también. El formato decimal conserva su etiqueta y su menú desplegable.
- `strip_row` queda con `hist`, `hist +`, `abc→Abc` y `deg/rad/grad`.
- El desplegable de decimales se ancla ahora bajo el nuevo botón (`padding` superior 44 y lateral 166 en el cuerpo), en lugar de la posición que tenía cuando el botón estaba en la tira inferior. La colocación es propia y se comprobó en la captura del menú abierto.

## 5. Plataforma y archivos

- `crates/rhex-platform/src/lib.rs`: `resized_origin`, `position_for_resize` y `request_window_close`.
- `crates/rhex-platform/tests/window_close_native.rs`: crea una ventana oculta propia con un `WndProc` de prueba, publica `WM_CLOSE` y comprueba que llega a su cola; no usa ventanas ni datos de la aplicación.
- `crates/rhex-app/src/app.rs`: constantes de geometría, `editor_lines`, `GrowEditor`, `ShrinkEditor`, `BeginWindowDrag`, `CloseWindow`, tareas de arrastre/cierre/redimensionado y ajuste del alto al editar o restaurar.
- `crates/rhex-app/src/view.rs`: `title_bar`, `editor_size_bar`, botones auxiliares de decimales/agrupación, editor de alto variable y nueva posición del menú decimal.
- `crates/rhex-app/src/theme.rs`: estilos de barra de título, marca, botones de título, cierre y pasos del editor.
- `crates/rhex-app/src/lib.rs`: `decorations: false` y tamaño inicial calculado con las líneas visibles.
- `crates/rhex-app/tests/titlebar_editor_layout.rs`: pruebas de estado del nuevo comportamiento.

## 6. Validación

Comandos ejecutados:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
cargo test --workspace --release --offline
cargo build -p rhex-app --offline
```

Resultado: **160 pruebas verdes en debug y release** (40 del núcleo incluyendo 1 doctest, 14 de `rhex-platform` y 106 de `rhex-app`), Clippy sin avisos, formato limpio y builds debug/release correctas. Se conservan las regresiones de 657/657 expresiones y 310/310 unidades.

Pruebas nuevas de la aplicación:

- `los_controles_de_lineas_crecen_decrecen_y_respetan_los_limites`: recorre 1→10→1, comprueba banderas de habilitado y que los extremos no se superan.
- `intro_y_pegado_multilinea_hacen_crecer_el_editor_y_mantienen_el_calculo`: Enter al final abre la segunda línea; escribir en ella evalúa `1+2\n*3` como 7; reducir no modifica texto ni resultado; mover el cursor no revierte el alto manual; pegar dos líneas vuelve a crecer; los saltos vacíos se limitan a diez filas.
- `restaurar_una_expresion_multilinea_ajusta_el_alto_y_el_cambio_de_pestana_lo_respeta`: una sesión con `6*\n7` (42) se restaura con dos líneas; reducir a una se mantiene al cambiar de calculadora; crecer a dos se conserva al cambiar.
- `acciones_de_ventana_no_escriben_archivos_de_sesion_o_ajustes`: crecer, decrecer, arrastrar, minimizar y cerrar no escriben archivos; ToggleAlwaysOnTop sí persiste sesión y ajuste.

Pruebas nuevas de plataforma:

- `al_crecer_junto_al_borde_inferior_conserva_la_parte_visible` y `redimensionar_no_desplaza_si_cabe_y_corrige_origenes_fuera_del_area`: cubren crecimiento, reducción, origen dentro del área, origen negativo y tamaño mayor que el área de trabajo.
- `el_boton_propio_publica_wm_close_sin_forzar_la_salida`: comprueba el envío nativo de `WM_CLOSE` a una ventana de prueba.

Dos unitarias internas de `app.rs` fijan la geometría: una línea son 455×406, cada línea suma 27 px, diez líneas son 455×649 y los valores fuera de rango se recortan a 1–10.

### Capturas de la aplicación real

Se usó `run_with_app` con estados sembrados y sin rutas de persistencia, de modo que no se leyó ni modificó `%APPDATA%\rhex-app`:

- [Ventana con una línea, barra propia y botones reubicados](../fase2/capturas/ventana-barra-titulo-editor-una-linea.png). Medida observada de la ventana real: 455×406. `−` está deshabilitado; `+` está habilitado.
- [Ventana con siete líneas visibles, «Siempre encima» activo en amarillo y expresión sembrada de cuatro líneas](../fase2/capturas/ventana-barra-titulo-editor-siete-lineas.png). Medida observada: 455×568; la fórmula de geometría da 406 + 6×27 = 568.
- [Menú de decimales abierto bajo el botón reubicado](../fase2/capturas/ventana-barra-titulo-menu-decimales.png). Se ve el desplegable Automático/0–6 anclado a la izquierda de las bases.

La sesión de escritorio se bloqueó durante el primer intento y el usuario la desbloqueó para completar las capturas. Computer Use pudo abrir las ventanas y tomarlas, pero su clic sintético es `window-message` y no llega a winit: un intento de pulsar `+` no cambió la ventana. Por tanto, las capturas verifican el dibujo y las medidas reales, y las pruebas de estado verifican las transiciones; **no** sustituyen una prueba manual del clic en `+`/`−`, «Siempre encima», los controles de la barra ni el arrastre nativo de la ventana.

## 7. Límites y pendientes

- Verificar manualmente en escritorio real: arrastrar por la zona libre (y su ajuste a bordes), pulsar `+` y `−` hasta los extremos, activar y desactivar «Siempre encima», minimizar y cerrar con el icono de bandeja activo y sin él.
- El máximo de diez líneas, el paso de 27 px y la composición visual son decisiones propias; el original no se observó para este incremento. En monitores pequeños o con DPI alto, diez líneas pueden no caber: el origen se recoloca dentro del área de trabajo, pero no se reduce automáticamente el máximo.
- La altura no se persiste como preferencia. Las expresiones multilínea sí se restauran y, al hacerlo, ajustan el alto de arranque.
- D‑050 sustituye los botones `+` y `−`: el alto se cambia arrastrando la barra horizontal del pie hacia arriba o hacia abajo, en pasos de una línea de 27 px, con el puntero capturado aunque salga de la barra. Véase [barra de altura arrastrable](barra-altura-arrastrable.md).
- Los tooltips de la barra se colocan debajo de sus botones y los del pie encima, con ajuste al viewport; el aspecto de los nuevos estilos propios está pendiente de confirmación estética del usuario.
