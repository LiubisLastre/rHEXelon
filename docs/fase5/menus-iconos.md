# Iconos vectoriales de los menús · D‑065

**Fecha:** 22‑12‑2026. **Petición:** «Pon iconos adecuados en los menús que acabas de arreglar».

## 1. Enfoque

Los iconos son dibujo vectorial propio, no glifos de una fuente de iconos ni recursos del original. Se construyen en una rejilla de 16×16 px con trazo de 1,3–2,0 px, extremos y uniones redondeados, y se pintan con `iced::widget::canvas`. El color cambia con el estado de la fila: azul petróleo en reposo, casi blanco sobre el resaltado azul y gris suave en acciones deshabilitadas.

Para usar `canvas` se activa su característica en `rhex-app` (`iced = { …, features = [..., "canvas"] }`). Es una característica de iced ya presente en la caché local; añade a `Cargo.lock` las dependencias transitivas de geometría (`lyon*` y `float_next_after`), también cacheadas, y compila con `--offline`. No se añaden recursos externos, fuentes ni dependencias directas nuevas.

## 2. Mapa de iconos

| Menú / grupo | Acción o rótulo | Icono propio |
|---|---|---|
| Archivo | Salir | puerta abierta con flecha de salida |
| Edición | Deshacer / Rehacer | flechas curvas simétricas |
| Edición | Prompter | lupa |
| Edición | Llevar resultado | flecha hacia abajo sobre bandeja de expresión |
| Edición | Añadir al historial | reloj con signo más |
| Edición | Tomar del historial | reloj |
| Edición | Mejorar expresión | varita con destellos |
| Edición | Borrar expresión | goma de borrar |
| Edición | Funciones | ejes con curva de función |
| Edición | Variables | etiqueta con orificio |
| Edición | Sistema numérico | almohadilla `#` |
| Edición | Medida angular | dos rayos con arco |
| Herramientas | Conversor de unidades | dos flechas opuestas |
| Herramientas | Columna de números | lista de viñetas y líneas |
| Herramientas | Conversor de divisas (deshabilitado) | moneda tachada |
| Opciones | Configuración… | engranaje |
| Opciones | Siempre encima | chincheta |
| Ayuda | Índice de atajos | teclado |
| Ayuda | Acerca de rHEXelon | información en círculo |
| Decimales / Automático | Automático | destello |
| Decimales / 0–6 | N decimal(es) | `0.0` con punto decimal |

Los rótulos de sección de Edición y Decimales llevan también un icono de 16 px en gris: controles deslizantes para «Edición», función para «Funciones y variables», `#` para «Sistema numérico», ángulo para «Medida angular» y `0.0` para «Decimales». Los botones segmentados de base y ángulo mantienen su texto y su estado amarillo; no se les añade un icono para no reducir su legibilidad en 36–49 px.

Cada icono se dibuja en `crates/rhex-app/src/menu_icon.rs` (`MenuIcon`, `menu_icon`, `MenuIconCanvas`). `view.rs` lo sitúa en el carril izquierdo de `menu_row` y en `menu_caption`; el mismo carril se usaba antes para las casillas. Las casillas de estado pasan al extremo derecho de la fila, después del atajo, para que todas las acciones tengan icono semántico y las opciones activas mantengan su marca.

## 3. Corrección de la marca de verificación

Al ampliar las capturas se comprobó que el carácter `✓` usado desde D‑064 se dibujaba como un glifo no soportado por la fuente. Se sustituye por `MenuIcon::Check`, un trazo vectorial dentro de la casilla amarilla. La casilla conserva su tamaño de 16 px y su borde; solo cambia la marca interior. Afecta a «Siempre encima» y al selector de decimales.

### 3.1 Corrección del tamaño de las casillas

El usuario avisó de que las casillas presentaban tamaños diferentes. La causa era `.center(Length::Fill)` en `menu_checkbox_view`: además de centrar, ese método sustituye el ancho y el alto fijados de 16 px por `Fill`, de modo que la casilla se estiraba según el espacio libre de cada fila. Se cambia por `.align_x(Alignment::Center).align_y(Alignment::Center)`, que centra el check sin tocar las dimensiones. Todas las casillas de Opciones y Decimales miden ahora exactamente 16×16 px.

Regresión: `view::tests::las_casillas_de_menu_miden_siempre_dieciseis_por_dieciseis` comprueba las cuatro combinaciones de marcada/desmarcada y enfocada/no enfocada llamando a `Element::as_widget().size()`. Con el código anterior habría fallado porque el tamaño era `Fill`.

### 3.2 Centrado vertical del texto

El usuario señaló después que el texto de los ítems quedaba pegado al borde superior de la fila de 28 px. La fila interior ya usaba `align_y(Alignment::Center)`, pero el `container` que la envuelve dentro del botón conservaba la alineación vertical por omisión (`Start`), por lo que colocaba toda la fila arriba. Se añade `.align_y(Alignment::Center)` al contenedor de `menu_row` y al de `menu_disabled_row`; así el icono, el texto, el atajo y la casilla comparten el mismo eje vertical en todas las filas. No cambia ningún tamaño ni transición de estado.

## 4. Interacción

No cambia nada de D‑064: mismas áreas de pulsación, mismo resaltado compartido entre puntero y teclado, mismos atajos y mismos cierres. El icono y la casilla van dentro del mismo `button`, por lo que pulsar cualquiera de ellos ejecuta la acción. Se retiran también las pistas flotantes que aún quedaban en los botones segmentados de base y ángulo dentro del desplegable, para que ningún globo tape el panel.

## 5. Capturas reales

Las capturas se obtuvieron en la ventana real de 455×410 con una utilidad temporal ya eliminada y el binario principal reconstruido. Se revisaron al doble de tamaño para validar los trazos.

- [Edición con iconos](../fase2/capturas/ventana-menu-edicion-iconos.png)
- [Herramientas con iconos](../fase2/capturas/ventana-menu-herramientas-iconos.png)
- [Opciones con iconos y check visible](../fase2/capturas/ventana-menu-opciones-iconos.png)
- [Ayuda con iconos](../fase2/capturas/ventana-menu-ayuda-iconos.png)
- [Archivo con icono de salida](../fase2/capturas/ventana-menu-archivo-iconos.png)
- [Decimales con iconos y checks visibles](../fase2/capturas/ventana-menu-decimales-iconos.png)
- [Edición en inglés con iconos](../fase6/capturas/ventana-menu-edicion-iconos-en.png)
- [Herramientas en inglés con iconos](../fase6/capturas/ventana-menu-herramientas-iconos-en.png)

## 6. Validación y límites

- **226 pruebas verdes** en debug y release (41 núcleo incluyendo 1 doctest, 20 plataforma y 165 app: 41 unitarias y 124 de integración), 657/657 expresiones, 310/310 unidades, `cargo fmt --all -- --check`, Clippy `-D warnings` y builds debug/release limpios. Los iconos no modifican transiciones de estado; la nueva unitaria cubre el tamaño fijo de las casillas y las de D‑064 siguen cubriendo apertura, foco, ejecución y cierre.
- Capturas reales en español e inglés; los paneles siguen cabiendo en 455×410.
- Decisión propia de presentación. No se ejecutó el oráculo ni se copiaron iconos, fuentes o imágenes del original.
- La prueba manual con ratón y teclado físicos sigue pendiente: CUA no inyecta clic ni teclado en winit en esta sesión. No se han observado regresiones en los estados ni en las capturas.
