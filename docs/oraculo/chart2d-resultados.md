# Chart 2D — comprobación de disponibilidad real

**Fecha:** 18-12-2026. **Resultado:** en la copia aislada de HEXelon MAX 6.07 no se encontró ninguna orden accesible para Chart 2D. No se pudo abrir la herramienta ni observar su comportamiento o formato `.ch2`.

## Evidencia

- Se abrió el menú **Tools** de la ventana principal real. La captura de su ventana emergente está en `capturas/menu-herramientas-real.png`. El menú contiene exactamente tres órdenes visibles:
  1. `Units converter...` — atajo visible F8 (verificado: abre el conversor).
  2. `Currency converter...` — atajo visible F7 (no se abrió; está fuera del alcance inicial).
  3. `Column of numbers...` — sin atajo visible en esa captura.
- **No existe el ítem Chart 2D en ese menú.** La barra superior era la de la ventana inglesa 6.07, con la misma copia cuyo SHA-256 coincide con el original.
- El archivo de idioma `english.lng` contiene el texto `[FrmMain] 28="Chart 2D"` y el ejecutable contiene los recursos `TFrmRCDATA TFRMCHART2D` y `TFRMCHART2DSERIA`. También creó el directorio vacío `user\chart\en`. Esas presencias estáticas no se traducen en una orden utilizable en la interfaz real observada.
- No hay botón visible de gráficas en la ventana principal. No se probaron atajos ocultos ni comandos no documentados; no corresponde inventar uno.

## Interpretación y alcance

La evidencia es consistente con código/formularios **vestigiales o deshabilitados** en la build distribuida 6.07. No demuestra que la funcionalidad exista en otra versión, que se pueda invocar por una vía secreta ni que el formato `.ch2` siga operativo. La documentación pública que hablaba de gráficas no se sostiene como funcionalidad accesible de esta instalación de referencia.

Por tanto:

- No se puede levantar el dosier de comportamiento solicitado en el plan original: no hay entrada observada.
- El carácter de Chart 2D en el producto es una **decisión de alcance pendiente del usuario**. La recomendación de la investigación es **no incluir Chart 2D en el primer release ni prometerlo como función del clon**, salvo que el usuario aporte una versión donde exista o decida explícitamente construir una funcionalidad nueva no verificable contra este original.
- El inventario estático de posibles formularios y propiedades permanece en `../especificacion/chart2d.md` solo como análisis de recursos; no es una especificación de comportamiento.
- No se ha escrito ni guardado ningún `.ch2`; no se ha creado código de gráficas.

La cuenta, la copia y la regla temporales ya fueron eliminadas y su ausencia verificada. No hay más pruebas posibles de Chart 2D en esta interfaz.
