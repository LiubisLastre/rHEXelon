# Fase 5 — «Mostrar pistas» con tooltips propios

> **Nota de estado (21-12-2026):** D‑044 amplió la cobertura a todos los elementos de menú y a controles secundarios de ajustes, unidades y columna; D‑046 la extendió a gestores, historial, modales, ayuda y Acerca de. **El usuario confirmó manualmente el hover real el 21-12-2026.** El detalle está en [continuación de los puntos 1 y 2](continuacion-puntos-1-2.md).

> **Actualización D‑064 (22-12-2026):** las filas de los menús desplegables ya no muestran globo de ayuda (tapaba las acciones vecinas): la etiqueta, el atajo y el grupo bastan. Mientras hay un menú abierto también se ocultan las pistas de los controles de debajo; la barra superior conserva las suyas. La preferencia y el resto de coberturas no cambian. Detalle en [rediseño de los menús](menus-rediseno.md).

> **Nota de estado (21-12-2026):** ficha histórica del decimoquinto incremento y su ampliación. Bordes, bandeja e inicio con Windows se implementaron después; el estado vigente y la cobertura realmente pendiente están en [`AGENTS.md`](../../AGENTS.md) y [`docs/pendientes.md`](../pendientes.md).

**Fecha:** 19‑12‑2026. **Estado:** decimoquinto incremento de Fase 5. Se implementan pistas propias al pasar el ratón en controles principales, con casilla en Program settings → General, borrador y persistencia `show_hints`. La cobertura es parcial y el hover real con CUA no puede verificarse por la limitación conocida de entrada sintética.

## 1. Evidencia aplicada

- DFM de `TFrmSetup`: `TCheckBox CheckBoxShowHints` en General. La ayuda inglesa describe «show hints — shows with info about program parts»; las 20 pistas de botón del `.lng` confirman que el original usaba globos/tooltips (p. ej. «Add result to the memory», «Minimize», «Window on top»).
- En la configuración real observada `ShowHints=1`; tras desmarcarla y Save se escribió `ShowHints=0`, pero las líneas informativas de la calculadora siguieron visibles. Por tanto **no** se usa esta casilla para ocultar esas líneas.
- Se rastreó el campo `CheckBoxShowHints` (`+0x3e4`) en el código desensamblado: se carga/guarda su estado y participa en rutinas de pistas internas, sin una correspondencia simple que permita reconstruir todos los tooltips originales. Las pistas nuevas son propias y parciales; los textos concretos del original no se copian.

## 2. Implementación

- `LocalSettings.show_hints: bool`:
  - por omisión **true**, como la configuración real observada; un archivo anterior sin la clave también queda en true;
  - se escribe `show_hints=0/1` en `rhex-ajustes=1`; clave repetida o bit inválido se rechaza.
- `App.show_hints` sigue la preferencia; `run` la restaura. `SettingsState.show_hints` es borrador:
  - casilla **«Mostrar pistas al pasar el ratón»** en General;
  - **Cancelar** no cambia el estado activo; **Guardar/Aceptar** lo aplica y persiste.
- `App::set_show_hints` permite restaurar la preferencia. No hay nueva dependencia: se usa `iced::widget::tooltip`.
- Con las pistas activas se envuelven en un tooltip azul oscuro propio los controles principales:
  - `hist` → «Abrir el historial de cálculos»;
  - `hist+` → «Añadir el resultado actual al historial»;
  - `abc→Abc` → «Mejorar la grafía de funciones y constantes (Ctrl+I)»;
  - `dec` → «Elegir los decimales del resultado (F9 los recorre)»;
  - `grp` → «Activar o desactivar el agrupador de miles (Ctrl+~)»;
  - **Funciones** y **Variables** → abrir sus gestores;
  - **M+**, **M-**, **MR**, **MC** → su acción de memoria;
  - cada posición configurable asignada de la botonera → «Tecla configurable: <acción>».
- Con `show_hints=false` esos controles se devuelven sin envoltorio; el resto de la interfaz no cambia. La primera versión no cubría ángulos, bases, dígitos/C, operadores fijos ni botones de capas; la ampliación posterior se detalla abajo.

Captura actualizada: [Program settings → General con la casilla de pistas](../fase2/capturas/ventana-ajustes-general.png). El panel 448×360 sigue cabiendo con recordar, inicio con Windows, pistas, separador y ejemplo.

## 3. Pruebas y validación

- **103 pruebas verdes**: 34 del núcleo y 69 de la aplicación.
- Nueva integración en [`tests/settings.rs`](../../crates/rhex-app/tests/settings.rs): `pistas_borrador_y_persistencia`:
  - por omisión activadas; alternar en el borrador no cambia `App.show_hints`;
  - Cancelar conserva activadas;
  - Guardar desactiva, persiste y recarga `show_hints=false`;
  - `set_show_hints(false/true)` restaura la preferencia.
- Unitaria de `LocalSettings` ampliada: `show_hints=0` ida y vuelta, ausencia de la clave = true.
- Regresiones intactas: 657/657 expresiones, 310/310 cadenas de unidades, columna, teclados, decimales, separador, inicio con Windows y menús.
- `cargo fmt --all -- --check`, Clippy `-D warnings`, pruebas debug/release y `cargo build -p rhex-app --offline` pasan.

## 4. Límites

- **La aparición del tooltip al pasar el ratón no se verificó visualmente.** Se intentó `mouseMove` de CUA sobre `hist`; se despachó como `window-message`, pero `systemPointerMoved=false` y la captura no mostró cambio. La captura fallida se eliminó. El widget `tooltip` compila y la casilla/persistencia están probadas; falta prueba manual real con ratón.
- Cobertura parcial de controles (lista arriba); no todos los botones tienen pista y los textos son propios en español.
- El original usaba su propio sistema de pistas; no se replican sus globos, tiempos, posición ni textos exactos (GAP‑S5).
- Siguen pendientes ajuste a bordes, icono/minimizado a bandeja y prueba manual general.

### Ampliación: cobertura de pistas en toda la botonera fija

- Se añadieron pistas a los botones fijos de teclado: **C** («Borrar la expresión y el resultado»), dígitos **0–9** («Insertar una cifra»), **.** (separador decimal), **;** (separador de argumentos), **000** y **Llevar res.**.
- También se añadieron pistas a **deg/rad/grad** (modo angular), **bin/oct/dec/hex** (base del resultado), **deshacer/rehacer**, los botones **1–5** de conjunto de teclado y las pestañas **1/2/3** de calculadora.
- Para no duplicar llamadas en la botonera, `keypad_section` usa una closure local que delega en `key_button_with_hint`; `key_hint` centraliza los textos de esas teclas. Siguen cubiertas las teclas configurables, memoria, hist, hist+, abc→Abc, dec, grp, Funciones y Variables.
- Es un cambio solo de `view.rs`; no hay lógica nueva ni cambios de persistencia. Se mantienen **103 pruebas verdes** (34 núcleo, 69 app) y las regresiones. La captura de General no cambia por esta ampliación.
- **Límites:** siguen sin tooltip los menús/desplegables, capas modales y algunos controles secundarios. En ese momento el hover real no se pudo verificar con CUA (`window-message`, sin mover el puntero del sistema); después el usuario confirmó manualmente el hover real el 21-12-2026 (ver nota de estado).
