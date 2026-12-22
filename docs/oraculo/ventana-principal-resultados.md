# Ventana principal y calculadoras — segunda campaña breve

**Fecha:** 18-12-2026. Nueva cuenta aislada recreada con autorización (D-010), misma copia/hash y medidas de red; se limpió de nuevo al terminar.

## Observado

- Las pestañas superiores 1, 2 y 3 cambian de calculadora. La 2 y la 3 empezaron vacías (error «lack of formula»), aun con `1+2` en la 1. Se introdujo `6*7→42` en la 2 y `8+9→17` en la 3. Al volver a la 1 seguía `1+2→3`. Las tres mantienen expresión/resultado independientes en esta prueba; memoria mostrada inicialmente 0.
- `Ctrl+Z` tras introducir `5+5` con entrada sintética dejó la expresión sin resultado visible y `Ctrl+Shift+Z` volvió a mostrar `1+2` (resultado3), no `5+5`. El estado de undo/redo observado con esa secuencia sintética es intermedio y no permite concluir la granularidad por pulsación ni el historial completo. No se declara dominado deshacer/rehacer.
- El prompter no se pudo abrir con Espacio en la campaña anterior; sigue pendiente de otra vía de entrada.
- **Tercera tanda breve (18-12-2026, autorización renovada):** con `5` como resultado, pulsar M+ cambió la memoria visible de `0` a `5`; un segundo M+ la dejó en `10` mientras la expresión/resultado seguían en `5`. Pulsar MR insertó el valor de memoria en la posición del cursor de la expresión existente: el campo pasó de `5` a `510` (concatenación literal, no multiplicación) y se recalculó a `510`. Esto confirma el comportamiento básico de M+ y MR; M-, MC y la persistencia de la memoria con la opción correspondiente no se probaron en esta tanda. Tercer entorno temporal eliminado y verificada su ausencia; hash real intacto.
- **Cuarta tanda breve (18-12-2026, nueva autorización):** `5` + M+ dejó memoria5; se cambió la expresión a `3` y M- dejó memoria2 (resta el resultado actual de la memoria); MC dejó memoria0 sin cambiar expresión/resultado3. Quedan verificados M+, M-, MR y MC en operaciones básicas. Persistencia de memoria entre reinicios con la opción activada y comportamiento ante errores/desbordamiento siguen pendientes. Cuarto entorno temporal eliminado y verificado ausente; hash real intacto.
- **Quinta tanda breve (18-12-2026, nueva autorización):** con la expresión `12+30` y resultado `42`, Ctrl+A seguido de Ctrl+C copió al portapapeles el texto de la expresión (`12+30`), no el resultado. Lectura pasiva posterior con `Get-Clipboard`; el portapapeles se modificó solo con la copia del oráculo. No se probó pegar, copiar solo parte, ni si el resultado se copia con otra selección. Quinto entorno temporal eliminado y verificado ausente; hash real intacto.
- **Sexta tanda breve (18-12-2026, nueva autorización):** se copió la expresión `8+1` con Ctrl+C; tras reemplazar la expresión por `2*` y pulsar Ctrl+V, el editor quedó en `2*8+1` y recalculó `17`. El pegado se inserta en la posición del cursor y se vuelve a evaluar. No se probó pegar texto inválido, multilínea, desde otra aplicación ni con el portapapeles vacío. Sexto entorno temporal eliminado y verificado ausente; hash real intacto.
- **Séptima tanda (18-12-2026, autorización para varias tandas; entorno mantenido activo):** partiendo de `1+2`→3 se añadió `+4` al final y se obtuvo `1+2+4`→7. Un Ctrl+Z dejó la expresión vacía (error «lack of formula»), no `1+2+4` ni `1+2`; Ctrl+Shift+Z mostró después `1+2`→3, no el estado más reciente `1+2+4`. Este resultado con entrada sintética es extraño y debe contrastarse con teclado/edición reales antes de especificar undo/redo; no se declara su semántica.
- También se intentó de nuevo abrir el prompter con la tecla de espacio literal tras enfocar la expresión; no apareció ventana nueva. El intento con Space sintético sigue sin ser concluyente. El entorno de esta tanda se eliminó al terminar y su ausencia se verificó; hash real intacto.

## Undo/Redo vuelto a probar (19-12-2026, ventana original del usuario)

Los intentos anteriores con Ctrl+Z/Ctrl+Shift+Z eran ambiguos por la entrada sintética. Esta vez se localizaron e invocaron los **botones** de la barra (flecha curva izquierda y derecha, a la izquierda de los botones numerados 1–5; coordenadas de la captura de 455×399: [19,176] y [42,176]).

- Con la expresión `1+2`→3 insertada en bloque por `typeText`, la flecha izquierda **Undo** dejó la expresión vacía y el aviso «lack of formula (info: 1)». La flecha derecha **Redo** restauró `1+2`→3. Por tanto los botones existen, están activos y revierten/rehacen al menos una edición de texto completa.
- En otra prueba se añadió `+4` con `typeText` tras `1+2+4`→7. Undo volvió a vaciar toda la expresión; Redo devolvió `1+2`→3, no el último `1+2+4`→7. Un segundo Redo no cambió el estado. Con escritura en bloque (un solo evento de entrada) el historial observado no era una pila lineal de todos los estados esperados; el límite/orden de la pila de redo queda pendiente.
- Escribiendo **tecla a tecla** (`pressKey('1')`, `'+'`, `'2'`) se obtuvo `1+2`→3. Después del Undo la expresión quedó en `1+` con error de expresión incompleta (info 28), y el Redo la devolvió a `1+2`→3. Es decir, para caracteres individuales Undo/Redo actúa **carácter a carácter**, no solo sobre la expresión completa.
- En esta tanda `pressKey('z',['ctrl'])` sobre la ventana no produjo un cambio observable en dos intentos; no se concluye que el atajo Ctrl+Z no exista: pudo depender del foco (memoria/resultado). Los botones de la barra sí se verificaron. La escritura sintética en bloque se comporta como una única inserción a efectos de Undo, por lo que la granularidad exacta con teclado humano, selección reemplazada, pegar y portapapeles sigue pendiente.
- Se vació la expresión al acabar. No se cambió configuración ni archivos de usuario en esta prueba.

### Seguimiento 19-12-2026: pila lineal verificada con teclado realista

La anomalía de la inserción en bloque se aisló: `typeText('1+2')` es una única inserción sintética. Repitiendo con `pressKey` individual y **volviendo a enfocar la expresión antes de la segunda ráfaga**, se introdujo `1+2` (resultado3) y después `+4` al final (resultado7). A continuación:

- Undo #1: `1+2+` (error de expresión incompleta info28).
- Undo #2: `1+2`→3.
- Undo #3: `1+` (incompleta).
- Redo #1: `1+2`→3.
- Redo #2: `1+2+` (incompleta).
- Redo #3: `1+2+4`→7.
- Redo #4 y #5: permanece `1+2+4`→7 (no hay más pila que rehacer).

Por tanto, con pulsaciones individuales el historial es una **pila lineal coherente**: deshace carácter a carácter las ediciones de teclado y rehace en orden inverso hasta el último estado, sin perder `+4`. Los botones Undo/Redo de la barra son los controles usados y están habilitados en los estados válidos/inválidos según corresponda; su funcionamiento queda confirmado. Quedan como límites: cómo agrupa una cadena insertada en bloque/pegada, selección reemplazada, y el atajo de teclado Ctrl+Z (no reproducible con la entrada sintética de esta sesión). La expresión se vació después.

### Memoria con decimales y ante error (19-12-2026)

Sobre la instancia original abierta por el usuario: MC dejó memoria0. Con expresión `2.5`, M+ mostró memoria `2.5`. Al cambiar la expresión a `1.25`, un nuevo M+ dejó memoria `3.75` (suma el resultado actual); M− volvió a `2.5`. Con la expresión en error `1/0` (mensaje inline `division by zero (info: 46)`), pulsar M+ no cambió la memoria, que siguió en `2.5`, y no apareció modal. A continuación, con el cursor al final de `1/0`, MR insertó el literal `2.5` y la expresión devino `1/02.5`, resultado `0.4`: MR no está bloqueado por un error de evaluación y pega el texto de memoria sin insertar operador. Se limpiaron expresión y memoria (memoria0, expresión vacía). Queda pendiente el desbordamiento de memoria y M− durante error, además de otras combinaciones no ensayadas.

**Ampliación 19-12-2026:** con memoria `2.5` y expresión `1/0`, tampoco M− alteró la memoria ni abrió modal (siguió2.5). Tras MC, se introdujo el máximo finito `1.1897314953572317e4932`: resultado mostrado `1.18973149535723E4932`; M+ guardó ese valor en memoria. Un segundo M+ con el mismo resultado abrió el modal **«Floating point overflow.»** (título HEXelon MAX 6.07, botón Aceptar). Al aceptar, expresión, resultado y memoria conservaron el máximo finito anterior; no hubo corrupción ni cero espurio. Captura propia: `reference/capturas-usuario/memoria-overflow-modal.png`. Después MC dejó memoria0 y se vació la expresión. Con esto quedan cerrados M± ante error y el desbordamiento de memoria en este caso; otras combinaciones como restar en el extremo negativo o errores modales previos no se probaron.

## Pendiente antes de G0

La mayor parte de las pantallas locales ya está caracterizada en las fichas de este directorio. Siguen pendientes de validación: la semántica fina de Undo/Redo con escritura humana y su pila; prompter con variables/funciones de usuario y errores de filtro; validaciones de nombres duplicados/inválidos y errores al guardar fórmulas o variables; límites/otros atajos y cotas finas de redondeo (empates, subnormales, fronteras exactas de DigitCount y bases). No se escribió código de producto.

## Limpieza

Tras cerrar normalmente el original se eliminaron y verificaron ausentes la segunda cuenta `rhex_oracle`, su perfil/copia, la regla de firewall `rHEXelon-oracle-block-fcfcfb5eef` y la credencial temporal. No queda proceso; el archivo real conserva 648 bytes y SHA-256 `8852360F2C66E9874850B98DEADE0ECE8CBD905DACA8A6DCC383D644E2FEF7AD`. Para más pruebas habría que volver a preparar aislamiento con autorización.
