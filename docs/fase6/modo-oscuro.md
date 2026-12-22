# Modo oscuro (D‑072)

**Fecha:** 22‑12‑2026. **Estado:** implementado y verificado con pruebas automáticas, compilación y capturas reales. La apariencia clara anterior sigue siendo la predeterminada.

## 1. Uso

El modo oscuro se activa en **Configuración → General → Usar modo oscuro**. La casilla forma parte del borrador de configuración, igual que el resto de opciones generales:

- **Guardar** aplica la apariencia a todas las ventanas, la guarda y mantiene abierta la configuración;
- **Aceptar** la aplica, la guarda y cierra la configuración;
- **Cancelar** descarta el borrador y conserva la apariencia anterior.

La elección se persiste en el archivo propio de ajustes como `appearance=light` o `appearance=dark`. Los archivos anteriores sin esa clave conservan la apariencia clara. No se lee ni se modifica ningún ajuste de `%APPDATA%\HEXelon`.

La misma apariencia se aplica a la ventana principal, Configuración, Unidades, Columna de números, Historial, Funciones y constantes, Variables de usuario, menús desplegables, prompter, avisos modales, ayuda y Acerca de. El cambio afecta a todas las ventanas abiertas a la vez; no hay apariencias por ventana ni seguimiento automático del tema de Windows.

## 2. Paleta y contraste

La apariencia clara conserva los colores históricos. La oscura mantiene la identidad azul petróleo y amarilla, con superficies profundas en lugar de tarjetas claras y texto claro donde antes era oscuro. El acento amarillo se conserva para estados activos, con texto oscuro encima.

| Uso | Primer plano | Fondo | Contraste |
|---|---|---|---:|
| Texto principal sobre tarjeta | `#E6EFF6` | `#1A2530` | 13,35:1 |
| Texto secundario sobre tarjeta | `#A9BDCE` | `#1A2530` | 8,04:1 |
| Títulos y acentos sobre tarjeta | `#9BD7FF` | `#1A2530` | 10,03:1 |
| Resultado de la calculadora | `#E8F4FD` | `#0F3047` | 12,25:1 |
| Texto blanco sobre barra de título | `#FFFFFF` | `#173749` | 12,51:1 |
| Texto blanco sobre marco de trabajo | `#FFFFFF` | `#254D64` | 9,04:1 |
| Texto blanco sobre fila seleccionada | `#FFFFFF` | `#28536C` | 8,25:1 |
| Texto blanco sobre acción principal | `#FFFFFF` | `#2B6788` | 6,18:1 |
| Texto blanco sobre opción de menú resaltada | `#FFFFFF` | `#2A698F` | 5,97:1 |
| Texto sobre botón o conmutador activo | `#131A20` | `#FFD84D` | 12,69:1 |
| Texto de entrada o pista de formulario | `#8499AB` | `#111C26` | 5,85:1 |
| Texto deshabilitado sobre botón deshabilitado | `#879DAE` | `#1A252F` | 5,53:1 |
| Resultado de la columna | `#FFE491` | `#3B3317` | 10,02:1 |
| Texto blanco sobre unidad de origen seleccionada | `#FFFFFF` | `#863D39` | 7,66:1 |
| Texto blanco sobre unidad de destino seleccionada | `#FFFFFF` | `#1F6555` | 6,88:1 |

Las combinaciones concretas se comprueban en la unitaria `theme::tests::la_paleta_oscura_mantiene_contrastes_legibles`; la mayoría supera 7:1 y todas las de texto normal comprobadas superan 4,5:1. Los estados deshabilitados mantienen el matiz apagado sin bajar de ese umbral sobre las superficies donde se usan.

## 3. Arquitectura

- `src/theme.rs`: define `Appearance { Light, Dark }`, los códigos estables `light`/`dark`, la selección de estilo según el `Theme` de iced y los accesos de color que consultan la apariencia activa del hilo de dibujo. Conserva además los estilos compartidos de filetes, cabecera del prompter, globos de ayuda y velos modales.
- `src/light_theme.rs`: paleta y estilos claros que ya existían, trasladados sin cambios de aspecto.
- `src/dark_theme.rs`: paleta oscura completa: superficies, textos, bordes, foco, estados activo/hover/pulsado/deshabilitado, teclas, visores, listas, formularios, barras de desplazamiento, casillas y fichas de arrastre.
- `src/lib.rs`: el `daemon` devuelve `iced::Theme::Light` o `iced::Theme::Dark` según `App::is_dark_mode`; al arrancar se aplica la apariencia leída de los ajustes.
- `src/view.rs`: fija la apariencia del hilo al comenzar `view` y usa los accesos de color para texto e iconos. La casilla «Usar modo oscuro» vive en General.
- `src/app.rs` y `src/storage.rs`: `App::appearance`, `SettingsState.appearance`, `Message::SettingsToggleDarkMode`, `set_appearance`, `settings_appearance_draft` y `LocalSettings.appearance`.
- `src/i18n.rs`: textos nuevos en español e inglés, incluida la ayuda de Configuración y el error de apariencia guardada inválida.

La apariencia es un ajuste global de la aplicación. Las funciones de estilo reciben el tema que entrega iced y eligen la rama clara u oscura; los colores que la vista aplica directamente a textos e iconos consultan la apariencia fijada para esa llamada a `view`. De este modo no se duplica la lógica de interfaz ni se altera el núcleo matemático.

## 4. Pruebas y comprobaciones

- **Suite completa:** 239 pruebas verdes en debug y release (41 núcleo incluyendo 1 doctest, 20 plataforma, 178 aplicación: 45 unitarias y 133 de integración).
- **Nuevas pruebas:** `theme::tests::la_apariencia_tiene_codigos_estables`, `theme::tests::la_paleta_oscura_mantiene_contrastes_legibles` y las tres integraciones de `tests/appearance.rs` (compatibilidad del formato anterior, ciclo borrador/Guardar/Aceptar/Cancelar, persistencia y conservación de expresión y resultado).
- **Calidad:** `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --offline -- -D warnings`, `cargo test --workspace --offline` y `cargo test --workspace --release --offline` limpios; binario principal reconstruido con `cargo build -p rhex-app --offline`.
- **App real con CUA:** se abrió Configuración en apariencia clara, se pulsó la casilla «Usar modo oscuro» (el borrador quedó marcado sin cambiar aún el resto de la interfaz) y después **Guardar**: la ventana cambió en vivo a oscuro y mostró «Cambios guardados.». También se revisaron con estado sembrado la ventana principal, Configuración (General, Teclado e Idioma), Unidades y su ayuda, Columna y sus Opciones, Historial, Funciones y su formulario, Variables, el menú Herramientas, el menú Edición, el prompter, la ayuda de atajos y Acerca de.
- **Límite:** la captura y la interacción se hicieron con la automatización de escritorio; no se hizo una segunda revisión manual con ratón y teclado físicos. La preferencia es manual: no sigue automáticamente el modo claro/oscuro de Windows.

## 5. Capturas

![Ventana principal en modo oscuro](capturas/principal-oscuro.png)

![Configuración general con «Usar modo oscuro»](capturas/ajustes-general-oscuro.png)

![Configuración de teclado en modo oscuro](capturas/ajustes-teclado-oscuro.png)

![Conversor de unidades en modo oscuro](capturas/unidades-oscuro.png)

![Columna de números con sus opciones en modo oscuro](capturas/columna-opciones-oscuro.png)

![Historial de expresiones en modo oscuro](capturas/historial-oscuro.png)

![Formulario de función en modo oscuro](capturas/funciones-formulario-oscuro.png)

![Prompter en modo oscuro](capturas/prompter-oscuro.png)

![Ayuda de atajos en modo oscuro](capturas/ayuda-atajos-oscuro.png)

La carpeta [capturas](capturas/) reúne además las vistas de Idioma, Variables, el menú Edición, el menú Herramientas, la lista de Funciones, la ayuda de Unidades y Acerca de. Las imágenes se obtuvieron de la ventana real de iced con un ejecutable temporal de estado sembrado, ya eliminado; no se tocaron los datos de `%APPDATA%`.

## 6. Corrección D‑075 — texto legible en los menús oscuros

**Fecha:** 22‑12‑2026, tarde. A petición del usuario se corrigió el color de las etiquetas de los menús desplegables en modo oscuro. Las acciones sin resaltar («Deshacer», «Rehacer», «Prompter», «Llevar resultado», etc.) usaban `theme::on_yellow()` —un tono pensado para texto sobre fondo amarillo— también sobre el panel oscuro. Su contraste era **1,16:1** sobre `MENU_BG` y las etiquetas quedaban casi negras sobre azul oscuro.

- Nuevo `theme::menu_text()`: en claro conserva el tono histórico `rgb(20, 30, 40)`; en oscuro usa `SECONDARY_TEXT` (`#E6EFF6`), el mismo texto principal que el resto de controles. Contraste sobre `MENU_BG`: **13,05:1**.
- `view::menu_row` aplica `theme::menu_text()` a las etiquetas no resaltadas. Las resaltadas mantienen blanco sobre `MENU_FOCUS` (**5,97:1**), y las deshabilitadas conservan su tono apagado.
- Los atajos no resaltados pasan de `MUTED_GRAY` a `theme::secondary_muted()` (`#A9BDCE` en oscuro): **7,85:1** sobre `MENU_BG` y **5,91:1** sobre `MENU_HOVER`. Los rótulos de sección siguen en `MUTED_GRAY` (**6,24:1**) y comparten color con su icono.
- Pruebas de contraste nuevas en `theme::tests::la_paleta_oscura_mantiene_contrastes_legibles` para el texto de acción, el atajo y el rótulo de sección sobre el panel oscuro.
- Validación: **244 pruebas verdes** en debug y release, 657/657 expresiones, 310/310 unidades, `cargo fmt`, Clippy `-D warnings` y builds debug/release limpios. Captura real de la ventana abierta con el menú Edición en oscuro: `capturas/menu-edicion-oscuro-texto-claro.png` (el harness temporal de estado sembrado se eliminó). No se tocaron datos de `%APPDATA%`.