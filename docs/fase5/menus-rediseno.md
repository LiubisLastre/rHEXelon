# Rediseño de los menús · D‑064

**Fecha:** 22‑12‑2026. **Petición:** «Arregla los menús, son horribles y poco cómodos».

> **Ampliación D‑065 (22‑12‑2026):** a continuación el usuario pidió iconos adecuados. Se añaden iconos vectoriales propios a todas las acciones y rótulos de sección, las casillas pasan al extremo derecho de la fila y el glifo `✓` no soportado se sustituye por un check vectorial. La interacción de esta ficha no cambia. Mapa de iconos, capturas y detalle en [iconos de los menús](menus-iconos.md).

> **Actualización D‑069 (22‑12‑2026):** la ventana principal pasa a 455×448–455×610 y las entradas de la barra de menús miden 22 px en una franja de 24 px. Los paneles de 28 px por fila y su interacción no cambian; las medidas de 455×410–455×572 citadas en esta ficha son históricas. Véase [rediseño de la ventana principal](rediseno-ventana-principal.md).

## 1. Qué estaba mal

- Los desplegables eran una pila de botones grises con relieve y borde propio, texto de 10–11 px y filas de 20–22 px. «Cerrar menú» ocupaba una fila más en todos los menús.
- El panel de Edición tenía 18 filas en una sola columna y se salía por abajo con la ventana de una línea. Los botones de base y ángulo no parecían parte de una misma opción.
- El menú abierto se superponía a la barra superior: no se podía pasar de Archivo a Edición con un clic. El anclaje lateral era fijo para el español y quedaba descolocado en inglés.
- El resaltado de teclado era amarillo y el del puntero era otro estado visual; no había correspondencia entre ambos. Alt+letra abría sin seleccionar nada y no existían flechas izquierda/derecha.
- Las pistas flotantes de las filas tapaban las opciones vecinas y las pistas de controles de debajo podían aparecer sobre el menú. El evento inicial `WindowHandleReady` y el aviso `EditorBarHover` de la barra de altura podían cerrar un menú recién abierto.

## 2. Qué se cambió

### Barra superior

- La barra de menús sale de la pila de capas: queda siempre por encima de los desplegables y sigue recibiendo clics mientras hay uno abierto.
- Cinco posiciones de ancho fijo (56, 56, 96, 82 y 62 px) para español e inglés, con relleno y espaciado uniformes. El botón del menú abierto se dibuja como pestaña azul petróleo; al pasar por otro se ilumina.
- Cada entrada tiene pista con su letra de acceso (Alt+F/E/T/O/H). Las pestañas 1–3 de calculadora no cambian.
- `menu_panel_left` ancla el panel bajo su botón si cabe; si no, a su borde derecho y, por último, centrado. `menu_button_left` y las pruebas unitarias fijan la geometría.

### Desplegables

- Tarjeta única de fondo casi blanco, borde de 1 px, radio de 6 px y sombra suave. Ya no hay botones con relieve ni borde por fila.
- Filas de 28 px con texto de 12 px, carril izquierdo de 16 px para marcas, atajo alineado a la derecha, filetes finos entre grupos y rótulos de sección en gris.
- **Edición** se organiza en dos columnas (232 + 172 px, separador central): a la izquierda Deshacer, Rehacer, Prompter, Llevar resultado, Añadir/Tomar del historial, Mejorar y Borrar; a la derecha Funciones/Variables y los selectores segmentados de sistema numérico (`bin oct dec hex`) y medida angular (`deg rad grad`). El activo sigue en amarillo. Todo cabe en 455×410.
- **Herramientas:** Conversor de unidades (F8), Columna de números y Conversor de divisas deshabilitado con la nota «No disponible», sin jerga de alcance.
- **Opciones:** Configuración… y Siempre encima con casilla amarilla cuando está activa y atajo Ctrl+T.
- **Archivo:** solo Salir. **Ayuda:** Índice de atajos (F1) y Acerca de rHEXelon. **Decimales:** Automático y 0–6 como «N decimal(es)», con casilla en la opción activa.
- Desaparece «Cerrar menú» de todos los paneles: se cierra con Escape, pulsando fuera (capa `MenuCancel` que cubre el cuerpo) o pulsando otra entrada de la barra.

### Teclado, puntero y pistas

- El mismo `menu_keyboard_item` pinta el resaltado azul petróleo con texto blanco para flechas y para `mouse_area::on_enter` (`MenuHover`). Ratón y teclado señalan siempre la misma acción.
- Alt+letra abre el menú y resalta la primera acción; repetir la misma letra lo cierra. Si ya había otro abierto, cambia a él sin ejecutar nada.
- Flechas arriba/abajo recorren solo acciones disponibles; el conversor de divisas deshabilitado no es una parada. Izquierda/derecha cambian de menú superior con vuelta circular. Intro ejecuta, Escape cierra.
- Las filas de un menú ya no muestran globo flotante (la etiqueta, el atajo y el grupo bastan). Mientras hay un menú abierto se ocultan las pistas de todos los controles de debajo (`App::show_hints_in_widgets`), de modo que ningún globo ajeno tapa el panel. La preferencia «Mostrar pistas» no cambia y la barra superior conserva las suyas.
- `WindowHandleReady` se trata como evento de sistema y `EditorBarHover` como mensaje que no cierra menús. Así el arranque y el movimiento del puntero por la barra inferior no cierran un desplegable.

## 3. Código y pruebas

- Nuevo `crates/rhex-app/src/menu.rs`: `MenuKind`, `MenuAction`, listas de acciones por menú y recorrido horizontal. La vista y la confirmación con Intro comparten la misma lista, por lo que el índice resaltado no puede ejecutar otra acción.
- `App`: `MenuHover`, `MenuSwitch` y `MenuShortcut`; helpers `set_open_menu`, `toggle_top_menu`, `toggle_digits_menu`; `menu_is_open` para la pestaña activa; `show_hints_in_widgets`.
- `view.rs`: barra superior fuera de la pila, helpers `menu_row`, `menu_caption`, `menu_separator_view`, `menu_checkbox_view`, `menu_disabled_row` y `menu_overlay`; los seis paneles se recompusieron sobre ellos. El selector de decimales reancla su panel bajo `dec`.
- `theme.rs`: `menu_panel`, `menu_bar_button`, `menu_item_button`, `menu_choice_button`, `menu_checkbox` y `menu_separator`. Se retira el antiguo estilo de botón de menú sin estado.
- `i18n.rs`: nuevas claves propias en español e inglés para etiquetas, atajos separados, «No disponible», decimales y pistas de la barra.

Validación: **225 pruebas verdes** (41 de núcleo incluyendo 1 doctest, 20 de plataforma y 164 de aplicación: 40 unitarias y 124 de integración), 657/657 expresiones, 310/310 unidades, `cargo fmt --all -- --check`, Clippy `-D warnings` y builds debug/release limpios.

Nuevas:

- `menu::tests::las_acciones_de_edicion_siguen_el_orden_visual` y `el_recorrido_horizontal_de_menus_da_la_vuelta`.
- `view::tests::la_barra_superior_ocupa_exactamente_el_ancho_util` y `cada_desplegable_cabe_y_solapa_su_boton`.
- `tests/menus.rs`: `el_menu_superior_se_cambia_con_las_flechas_horizontales`, `el_puntero_y_el_teclado_comparten_la_accion_resaltada`, `alt_repite_el_mismo_menu_para_cerrarlo_y_el_cambio_de_menu_no_ejecuta` y `menu_cancel_cierra_tambien_el_selector_de_decimales`.
- Se amplían las pruebas existentes: `WindowHandleReady` y `EditorBarHover` ya no cierran menús; la prueba de Alt se ajusta a la nueva selección inicial y al orden visual de Edición.

## 4. Capturas revisadas

Las capturas son de la ventana real de 455×410, con el estado sembrado mediante una utilidad temporal ya eliminada y el binario principal reconstruido. La entrada sintética de CUA no llega a winit, por lo que los clics con ratón físico no se pudieron probar aquí; los estados de apertura, cambio, cierre y ejecución están cubiertos por pruebas de estado.

- [Archivo](../fase2/capturas/ventana-menu-archivo-rediseno.png)
- [Edición](../fase2/capturas/ventana-menu-edicion-rediseno.png)
- [Herramientas](../fase2/capturas/ventana-menu-herramientas-rediseno.png)
- [Opciones](../fase2/capturas/ventana-menu-opciones-rediseno.png)
- [Ayuda](../fase2/capturas/ventana-menu-ayuda-rediseno.png)
- [Selector de decimales](../fase2/capturas/ventana-menu-decimales-rediseno.png)
- [Edición en inglés](../fase6/capturas/ventana-menu-edicion-en.png)
- [Herramientas en inglés](../fase6/capturas/ventana-menu-herramientas-en.png)

## 5. Límites

- Es una decisión propia de presentación e interacción, no una observación del original. No se ejecutó el oráculo ni se añadieron acciones, textos de ayuda ni recursos ajenos.
- No cambian la lógica matemática, los atajos directos fuera de los menús ni la persistencia.
- El diseño de dos columnas de Edición es específico de la ventana de 455 px; si en el futuro cambia el ancho o se añaden más acciones habrá que revisar `MENU_PANEL_WIDTHS` y las pruebas de geometría.
- La prueba manual con ratón y teclado físicos queda pendiente. La captura sí confirma el dibujo real, el anclaje en ambos idiomas y que el panel de Edición cabe con una línea de editor.
