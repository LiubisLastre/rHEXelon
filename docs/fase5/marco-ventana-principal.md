# Marco de la ventana principal — D‑070

**Fecha:** 22‑12‑2026. **Estado:** implementado y validado con la suite, Clippy, formato, builds y capturas de estados sembrados. Queda pendiente la comprobación manual de hover, foco y clic con ratón y teclado físicos.

> **Actualización D‑071 (22‑12‑2026):** se añade una línea divisoria de 1 px entre las dos franjas inferiores para que no parezcan una sola barra. El hueco entre la pantalla azul y la franja de utilidades pasa de 2 a 1 px, y el hueco entre franjas pasa a 1 px + línea de 1 px + 1 px; la altura total del marco y la posición de la botonera no cambian. Véase [separador entre las franjas inferiores](separador-franjas-principal.md).

## 1. Petición y diagnóstico

Después de D‑069 el usuario señaló las dos franjas inferiores de la captura —la de `hist`, `hist +`, `abc→Abc` y los ángulos, y la de deshacer/rehacer con los conjuntos 1–5— y pidió que lucieran como la barra superior de `grp`/`dec` y las bases, «de manera que la pantalla de trabajo azul quede dentro de esa especie de marco».

En D‑069 esas dos franjas seguían siendo tarjetas claras independientes, separadas de la pantalla azul por huecos del fondo. La barra superior ya era azul petróleo con pastillas claras y conmutadores de texto blanco con estado activo amarillo. D‑070 aplica ese mismo lenguaje a las dos franjas inferiores y las integra, junto con la pantalla azul, en un único marco continuo.

Es una decisión propia de presentación. No cambia cálculos, mensajes, atajos, textos, persistencia ni distribución funcional de los controles.

## 2. Cambios visuales

- **Marco único `work_frame`:** un contenedor azul petróleo `#3B657C`, con borde azul oscuro de 1 px, radio 8 px, sombra corta y 1 px de relleno interior. Contiene, de arriba abajo: la barra de `grp`/`dec` y las bases, la pantalla azul de trabajo, 2 px de marco, la franja de utilidades, 2 px más de marco y la franja de conjuntos. La pantalla azul queda así rodeada por el marco oscuro por arriba, abajo y en ambos laterales visibles.
- **Barra superior:** no cambia su contenido. Ahora es el borde superior del marco; `grp`/`dec` y las bases conservan sus pastillas, conmutadores y estados.
- **Franja de utilidades:** `hist`, `hist +` y `abc→Abc` dejan de ser botones de tarjeta clara y usan la misma pastilla clara que `dec`. Los ángulos `deg/rad/grad` usan el mismo conmutador que las bases: texto blanco sin fondo cuando están inactivos, fondo amarillo y texto oscuro cuando están activos, con resalte azul claro al pasar el puntero. La franja ya no pinta tarjeta, borde ni fondo propios: se apoya en el marco.
- **Franja de deshacer/rehacer y conjuntos:** Deshacer y Rehacer usan las mismas pastillas claras que `dec` (incluido su estado deshabilitado sobre fondo oscuro). Los conjuntos 1–5 usan el mismo conmutador que las bases: el activo en amarillo y los demás con texto blanco; 1–5 mantienen sus 70 px de ancho y Deshacer/Rehacer sus 28 px. La franja tampoco pinta fondo ni borde propios.
- **Pantalla azul:** es un panel interior sin borde gris propio ni sombra independiente, con las esquinas inferiores redondeadas (6 px) y las superiores rectas para unirse a la barra del visor. Conserva el azul `#A6D6FF`, la ayuda, el resultado, la fila de error roja, el separador y el editor.
- **Alineación:** las tres filas oscuras comparten un relleno horizontal de 5 px dentro del contenedor de 441 px, de modo que `hist` queda alineado con `grp`, `deg/rad/grad` con las bases y los conjuntos con el mismo margen derecho. La rejilla de teclado y el pie claros no cambian.

## 3. Geometría

La ventana sigue midiendo **455×448** con una fila de editor y **455×610** con siete. `BASE_BODY_HEIGHT` permanece en 418 px y cada fila adicional sigue sumando 27 px. El marco ocupa 188 px con una fila (la misma altura que el bloque anterior de visor y dos franjas):

| Elemento dentro del marco | Alto |
|---|---:|
| Barra superior `grp`/`dec`/bases | 24 px |
| Pantalla azul con una fila (81 + 29) | 110 px |
| Hueco | 2 px |
| Franja de utilidades | 24 px |
| Hueco | 2 px |
| Franja de conjuntos | 24 px |
| Relleno interior superior e inferior | 2 px |
| **Total del marco con una fila** | **188 px** |

La pantalla azul mide `81 + editor_height` px y el marco `159 + editor_height` px. El editor mantiene su ancho de 438 px, su ancho útil de texto de 418 px, la altura de línea de 27 px y los topes de 1–7 filas. La fila de teclado comienza 3 px más abajo que el marco, igual que antes.

El desplegable de decimales se reancla al nuevo borde de la pastilla `dec`: `DIGITS_MENU_LEFT = 61` y `DIGITS_MENU_TOP = 24` dentro de la pila de la ventana principal. Así nace bajo el botón y ya no invade la pastilla.

## 4. Arquitectura e implementación

- `crates/rhex-app/src/theme.rs`: nuevo estilo `work_frame`; `display_panel` pasa a ser un panel interior azul sin borde gris y con esquinas inferiores redondeadas; se retiran `strip`, `tab_bar`, `utility_button` y `angle_button`, ya sin uso. `display_toolbar`, `display_chip` y `status_toggle` se reutilizan para las tres franjas.
- `crates/rhex-app/src/view.rs`: nuevo `work_frame(app)` y separación de `display_toolbar_row(app)` y `display_section(app)`; `base_view` monta el marco en lugar de las tres piezas separadas; `strip_row` y `tab_row` usan pastillas/conmutadores oscuros y dejan de llevar estilo de tarjeta; `DIGITS_MENU_LEFT` y `DIGITS_MENU_TOP` actualizan el anclaje del menú de decimales. `WORK_FRAME_BASE_HEIGHT = 159`.
- No se añadieron recursos, dependencias, textos ni mensajes. Las ventanas secundarias no se modifican.

## 5. Validación

- **234 pruebas verdes** en debug y release (41 núcleo incluyendo 1 doctest, 20 `rhex-platform` y 173 `rhex-app`: 43 unitarias y 130 de integración); 657/657 expresiones, 310/310 unidades, `cargo fmt --all -- --check`, Clippy `-D warnings` y builds debug/release limpios. Sin pruebas nuevas: el cambio es de composición visual y la geometría total no varía.
- La aplicación real se abrió con Computer Use a **455×448** y mostró el marco nuevo con HUD, pantalla azul, franjas oscuras, botonera y pie completos.
- Capturas reales con estado sembrado mediante harness temporal ya eliminado: español, inglés, menú Herramientas, desplegable de decimales, error y expresión de dos filas (455×475). Se comprobó visualmente que los botones oscuros y claros quedan alineados, que las tres franjas comparten el mismo azul petróleo y que el desplegable de decimales nace pegado a `dec`.
- Falta la comprobación manual de hover, foco y clic con ratón y teclado físicos. Computer Use agotó la aprobación del ejecutable temporal; la app real sí se abrió por Computer Use y se cerró sin cambios de datos.

## 6. Capturas

- [Ventana principal con marco, español](capturas/ventana-principal-marco.png)
- [Ventana principal con marco, inglés](capturas/ventana-principal-marco-ingles.png)
- [Menú Herramientas abierto](capturas/ventana-principal-marco-menu.png)
- [Desplegable de decimales reanclado](capturas/ventana-principal-marco-decimales.png)
- [Error en rojo dentro del marco](capturas/ventana-principal-marco-error.png)
- [Expresión de dos filas; ventana 455×475](capturas/ventana-principal-marco-multilinea.png)
- Estado anterior a este ajuste: [D‑069](capturas/ventana-principal-rediseno.png)

## 7. Límites y vigencia

- El marco pertenece a la ventana principal; las ventanas secundarias siguen siendo tarjetas claras con su barra de título propia.
- D‑070 sustituye únicamente la presentación de las dos franjas inferiores descrita en D‑069 y el reparto interno de la pantalla azul. La geometría exterior 455×448–455×610, el ancho de 455 px, el gesto de la barra de altura, los menús, los atajos y la persistencia no cambian.
- Decisión propia de presentación; no se ejecutó el oráculo ni se tocaron datos del usuario.
