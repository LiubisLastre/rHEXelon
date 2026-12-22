# Borde exterior fino de las ventanas (D‑073)

**Fecha:** 22‑12‑2026. **Estado:** implementado y verificado en claro y oscuro.

## 1. Cambio

A petición directa del usuario («Ponle un fino borde a las ventanas, similar al borde de los menús») se añade un contorno exterior de **1 px** a la ventana principal y a las seis ventanas secundarias: Unidades, Columna de números, Historial, Configuración, Funciones y constantes y Variables de usuario.

El borde usa el mismo tono que el panel de los menús desplegables:

- apariencia clara: `#677786` (`rgb(103, 119, 134)`);
- apariencia oscura: `#496276` (`rgb(73, 98, 118)`).

El contorno es recto (radio 0) y no añade relleno: solo pinta el perímetro exterior del cliente de la ventana. A diferencia del panel de un menú, que redondea sus esquinas 6 px, la ventana mantiene la forma rectangular actual de su marco propio. No se cambia el marco nativo, el área de arrastre, la sombra ni el tamaño.

## 2. Implementación

- `theme::window_border`: estilo de contenedor con `background: None`, borde de 1 px y radio 0; en `light_theme.rs` y `dark_theme.rs` usa el mismo color que `menu_panel`.
- `view::with_window_border`: envuelve el contenido de la ventana en un `stack` cuya última capa es un contenedor transparente con ese borde. Se aplica en `main_view` y en `secondary_window_shell`, por lo que todas las ventanas del `daemon` quedan cubiertas por el mismo camino.
- La capa no es opaca (`opaque`) y no captura pulsaciones: los eventos siguen llegando a los controles de debajo. Al ser una capa superpuesta sin relleno, el layout y la geometría interior no cambian.

No hay cambios en el motor, los textos, la persistencia ni la lógica de ventanas. El contorno se actualiza automáticamente al cambiar entre modo claro y oscuro.

## 3. Validación

- Nueva unitaria `theme::tests::el_borde_exterior_es_fino_y_comparte_el_tono_de_los_menus`: comprueba en ambas paletas que el ancho es 1 px, que el color coincide con el borde de `menu_panel`, que el radio es 0 y que no hay fondo.
- **240 pruebas verdes** en debug y release (41 núcleo incluyendo 1 doctest, 20 `rhex-platform` y 179 aplicación: 46 unitarias y 133 de integración), 657/657 expresiones, 310/310 unidades, `cargo fmt`, Clippy `-D warnings` y builds limpios.
- Inspección de píxeles en capturas reales de 455×448 y 520×480: el perímetro completo mide exactamente 1 px y usa `(103, 119, 134)` en claro o `(73, 98, 118)` en oscuro; el píxel interior inmediato conserva el fondo original.
- App real con CUA: con el borde ya activo se cambió de pestaña, se marcó/desmarcó «Usar modo oscuro», se pulsó Guardar y el tema y el borde se actualizaron en vivo. La interacción no queda bloqueada por la capa de contorno.
- Capturas revisadas: principal y Configuración en ambos temas, más un detalle ampliado 6× de la esquina superior izquierda oscura.

## 4. Capturas

![Ventana principal clara con borde fino](capturas/ventana-borde-principal-claro.png)

![Ventana principal oscura con borde fino](capturas/ventana-borde-principal-oscuro.png)

![Configuración clara con borde fino](capturas/ventana-borde-configuracion-claro.png)

![Configuración oscura con borde fino](capturas/ventana-borde-configuracion-oscuro.png)

![Detalle 6× de la esquina superior izquierda en modo oscuro](capturas/ventana-borde-detalle-oscuro.png)
