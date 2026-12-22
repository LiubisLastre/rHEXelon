# Fase 5 — cinta de estado: sin marca y utilidades al extremo izquierdo

**Fecha:** 22‑12‑2026. **Estado:** D‑055 implementado. Es un cambio de composición de la vista, validado con la suite completa, Clippy, formato y capturas reales de estados sembrados. No cambia ningún mensaje, cálculo ni persistencia.

## 1. Petición y resultado

A petición directa del usuario, en la cinta donde conviven las utilidades de formato y las bases de salida:

1. se elimina la etiqueta visible `rHEXelon`;
2. se intercambian las posiciones de `dec` y `grp`;
3. ambos botones pasan al extremo izquierdo de la cinta.

La disposición resultante, de izquierda a derecha, es:

```text
[grp on/off] [dec auto|0…6]        …espacio flexible…        [bin][oct][dec][hex]
```

Las cuatro bases conservan su orden y siguen ancladas al extremo derecho. La barra de título propia de D‑049 no se toca: sigue mostrando la insignia `rH` y el nombre `rHEXelon` a la izquierda, porque la petición se refiere solo a la cinta de botones.

## 2. Cambios de código

- `crates/rhex-app/src/view.rs` → `display_section`: `status_row` empieza por `grouping_button(app)` y después `digits_button(app)`, separados por 3 px; tras ellos hay un `horizontal_space()` y la fila `bin/oct/dec/hex`. Se retiró el contenedor de la marca que ocupaba el extremo izquierdo y el `horizontal_space()` que empujaba las utilidades a la derecha.
- `crates/rhex-app/src/view.rs` → `digits_menu_overlay`: el desplegable de decimales se ancla ahora con relleno izquierdo de **46 px** (antes 166 px), de modo que abre bajo el botón `dec` reubicado; el relleno superior de 44 px no cambia.
- `crates/rhex-app/src/theme.rs`: se retira `brand_badge`, que queda sin uso. La marca de la barra de título conserva sus estilos propios (`title_brand`, `title_bar`, etc.).
- No se modifican etiquetas (`grp on/off`, `dec auto`/`0`…`6`, `bin`, `oct`, `dec`, `hex`), mensajes, estilos de los botones, pistas ni estado por calculadora. El anclaje del menú de decimales sigue siendo una colocación propia de ancho fijo: si `grp off` ensancha unos píxeles el botón del agrupador, `dec` se desplaza con él y el menú conserva su referencia izquierda.

## 3. Validación

Comandos ejecutados sobre el árbol final:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
cargo test --workspace --release --offline
cargo build -p rhex-app --offline
```

Resultado: **172 pruebas verdes en debug y release** (40 del núcleo incluyendo 1 doctest, 16 de `rhex-platform` y 116 de `rhex-app`), 657/657 expresiones y 310/310 unidades, Clippy `-D warnings`, formato limpio y build principal correcta. No se añadieron pruebas unitarias: es un cambio exclusivamente de composición visual y las pruebas existentes de mensajes/estado siguen cubriendo los botones.

### Capturas reales

Se usó una utilidad temporal con `run_with_app` y estado sembrado (`1234567+1`), sin rutas de persistencia, de modo que no se leyó ni modificó `%APPDATA%\rhex-app`. La utilidad se eliminó y el binario principal se reconstruyó.

- [Cinta con las utilidades al extremo izquierdo y sin la marca](../fase2/capturas/ventana-cinta-utilidades-izquierda.png): ventana real de 455×406. Se ve `grp on` en el extremo izquierdo, `dec auto` a su derecha y `bin/oct/dec/hex` a la derecha; la etiqueta `rHEXelon` desapareció de la cinta, pero sigue en la barra de título.
- [Desplegable de decimales bajo el botón reubicado](../fase2/capturas/ventana-cinta-menu-decimales.png): el panel abre en x≈46 px, alineado con el borde izquierdo de `dec auto` (x≈53 px), y muestra Automático/0–6.

## 4. Límites

- La composición exacta es una decisión propia D‑055 basada en la petición del usuario y en la captura aportada; no se ejecutó el oráculo.
- La captura verifica el dibujo real de la ventana. La pulsación con ratón físico de los botones no cambió en esta tarea (sus mensajes y manejadores son los mismos que ya existían); la entrada sintética de CUA no llega a winit.
- El desplegable mantiene su anclaje fijo; no se añadió medición dinámica de la posición del botón.
