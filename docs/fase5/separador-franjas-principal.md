# Separador entre las franjas inferiores — D‑071

**Fecha:** 22‑12‑2026. **Estado:** implementado y validado con la suite, Clippy, formato, build y captura real. Queda pendiente la comprobación manual con ratón y teclado físicos.

## 1. Petición y cambio

Tras D‑070 el usuario indicó que el resto del marco estaba perfecto, pero que las dos franjas inferiores parecían una sola barra. Pidió una línea separadora entre ellas.

Se añade `theme::frame_separator`: una línea horizontal de **1 px** y ancho completo del interior del marco, de color azul petróleo oscuro `#1D4358`. En `view.rs::work_frame` queda entre `strip_row` y `tab_row`, con 1 px de marco arriba y 1 px abajo para que se lea como una división limpia y no como el borde de uno de los controles.

## 2. Geometría

La franja de utilidades sube 1 px y la línea ocupa el centro de un hueco de 3 px:

- Antes (D‑070): pantalla azul → hueco de 2 px → franja de utilidades → hueco de 2 px → franja de conjuntos.
- Ahora (D‑071): pantalla azul → hueco de 1 px → franja de utilidades → hueco de 1 px → línea de 1 px → hueco de 1 px → franja de conjuntos.

El total no cambia: el marco sigue midiendo **188 px** con una fila (`159 + editor_height`), la pantalla azul `81 + editor_height`, y la ventana **455×448** con una fila y **455×610** con siete. La fila de conjuntos conserva su posición respecto del teclado, al igual que el resto de la botonera y el pie. No cambian `BASE_BODY_HEIGHT`, el editor, los menús, los atajos ni la persistencia.

## 3. Validación

- **234 pruebas verdes** en debug y release (41 núcleo incluyendo 1 doctest, 20 `rhex-platform` y 173 `rhex-app`: 43 unitarias y 130 de integración), 657/657 expresiones, 310/310 unidades, `cargo fmt --all -- --check`, Clippy `-D warnings` y build limpio. Sin pruebas nuevas: cambio de presentación de una línea.
- La aplicación real se abrió con Computer Use y midió **455×448**. En la captura se comprobó una línea de 1 px, de color `(29, 67, 88)`, centrada entre las dos filas y sin recortar ningún botón. La [ampliación 2×](capturas/ventana-principal-separador-detalle.png) muestra la separación.
- Falta la comprobación manual de hover, foco y clic con ratón y teclado físicos.

## 4. Capturas

- [Ventana principal con el separador](capturas/ventana-principal-separador-real.png)
- [Detalle ampliado 2× de las dos franjas](capturas/ventana-principal-separador-detalle.png)
- Estado anterior, sin línea: [D‑070](capturas/ventana-principal-marco.png)

## 5. Límites

Solo cambia la presentación del hueco entre las dos franjas inferiores. Es una decisión propia de acabado; no se ejecutó el oráculo ni se tocaron datos del usuario. El resto del diseño de D‑070 se mantiene.
