# Fase 5 — dígitos fijos, agrupador, siempre encima, minimizar y ayuda

> **Nota de estado (21-12-2026):** ficha histórica del cuarto incremento. La persistencia de «Siempre encima» se añadió después (D‑023), el rango de decimales llegó a 0–6 y el selector de separador se completó (D‑028). El estado vigente está en [`AGENTS.md`](../../AGENTS.md) y [`docs/pendientes.md`](../pendientes.md).

**Fecha:** 19‑12‑2026. **Estado:** cuarto incremento de Fase 5 ejecutado. Se implementaron F9 (decimales fijos), Ctrl+~ (agrupador), Ctrl+T (siempre encima), Esc (minimizar) y F1/Ayuda (ventana propia de atajos). Sin ejecución del oráculo; los comportamientos no medidos directa o completamente se documentan abajo.

## 1. Evidencia aplicada

- [resultados.md](../oraculo/resultados.md) §3: `DigitCount=-1` es automático; con `5` y `6` se aceptan decimales fijos y se rellenan ceros (`1/3→0.33333`/`0.333333`, `Pi→3.14159`/`3.141593`, `1/1000000→1.000000E-6`, `123456789→123`456`789.000000`). Los candidatos `7`, `8`, `10`, `14`, `15`, `18`, `20` se descartaron al arrancar; **0–4 no se probaron**. El efecto de `DigitCount` en bin/oct/hex no se midió.
- Agrupador decimal por omisión con backtick: `123`456`789`; el signo queda fuera del grupo. `DigitGroup1=1` es el valor de configuración observado.
- Ayuda inglesa, tema Shortcuts: `F9` = cantidad de cifras decimales del resultado; `Ctrl+~` = agrupar dígitos del resultado; `Ctrl+T` = ventana siempre encima; `Esc` = minimizar la aplicación; `F1` = abrir la ventana de ayuda.

La ayuda extraída para consultar estos atajos ya no existe en `target/`; no se guardó como recurso del producto.

## 2. Formato fijo y agrupación

- Nuevo `rhex_core::format_number(value, presentation, group_digits)`; `format_value` delega en él con agrupador activo. `format_number` solo aplica el cambio de agrupador a la salida decimal; bin/oct/hex conservan sus reglas.
- Cada calculadora guarda ahora `digits: DigitFormat` y `group_digits: bool`:
  - Por omisión: `DigitFormat::Auto` y agrupador `true`.
  - **F9** (`Message::CycleDigitFormat`) cicla **Automático → Fixed(0) → … → Fixed(6) → Automático**. El rango 0–6 se añadió tras confirmar estáticamente el menú real de decimales (ver ampliación al final).
  - **Ctrl+~** (`Message::ToggleDigitGrouping`) alterna el agrupador de la calculadora activa. Acepta `~` o `` ` `` con Ctrl.
  - Cambiar cualquiera recalcula solo la calculadora activa; son independientes. Se conservan al guardar/restaurar la sesión.
- El formato fijo produce `Pi`→`3.141593` con 6, `1.000000E-6` para millonésima; con agrupador desactivado `123456789+1/3`→`123456789.333333` con 6 decimales. Captura: [resultado fijo sin agrupador](../fase2/capturas/ventana-formato-fijo.png).
- **Sesión:** `PersistedCalculator` incorpora `digits` y `group_digits`. El formato `rhex-sesion=1` los escribe como `calc.N.digits` (`-1` auto; 0–6 fijo) y `calc.N.group` (`0`/`1`). Al leer sesiones anteriores sin esas claves se usan Auto y agrupador activo; valores de dígitos fuera de -1/0–6 son error.
- La memoria visible conserva su presentación decimal automática agrupada; el efecto de `Ctrl+~` sobre el campo de memoria no se midió y no se cambió.

## 3. Ventana, minimizar, siempre encima y ayuda

- **Ctrl+T** (`Message::ToggleAlwaysOnTop`): alterna `App.always_on_top` y ejecuta `iced::window::change_level` con `Level::AlwaysOnTop` o `Level::Normal` sobre la ventana más reciente. El estado se mantiene en la sesión de ejecución; **no se persiste** entre reinicios (el original guardaba `AlwaysOnTop=0` por omisión, pero su persistencia funcional no se probó; GAP‑S2).
- **Esc** (`Message::MinimizeWindow`): ejecuta `iced::window::minimize(id, true)`. Con el prompter abierto, Esc sigue cancelando/restaurando el prompter; solo en el editor sin prompter minimiza.
- **F1** (`Message::ToggleHelp`) y botón **Ayuda** de la barra superior: abren o cierran una capa de ayuda propia, centrada de 428×324, con lista desplazable de 21 atajos activos. Abrirla cierra otras capas y otra pulsación de F1, × o el botón la cierran. Los textos son propios y en español; no se copian párrafos ni recursos de la ayuda original.
- Los atajos nuevos F1/F9/Esc/Ctrl+T/Ctrl+~ se atienden en `editor_key_binding` cuando el editor está enfocado, igual que los enlazados anteriormente. No se convierten en atajos globales de cualquier foco (límite conocido, pendiente de prueba manual real).

Captura: [ayuda propia de atajos](../fase2/capturas/ventana-ayuda-atajos.png).

## 4. Pruebas y validación

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
cargo test --workspace --release --offline
cargo build -p rhex-app --offline
```

- **86 pruebas verdes**: 32 del núcleo y 54 de la aplicación.
- Nuevas pruebas de integración en [`tests/formatting_shortcuts.rs`](../../crates/rhex-app/tests/formatting_shortcuts.rs):
  - F9: `Pi` Auto→`3.14159265358979`, Fixed(5)→`3.14159`, Fixed(6)→`3.141593`, vuelta a Auto; independencia entre calculadoras; `1/1000000` en Fixed(6)→`1.000000E-6`.
  - Ctrl+~: `123456789+1/3` agrupado→`123`456`789.333333` y sin agrupador→`123456789.333333`, también independiente por calculadora.
  - Persistencia: `calc.0.digits=6` y `group=0` se guardan y restauran con la expresión `Pi` formateada como `3.141593`.
  - Ventana: alternar `always_on_top`, tarea de minimizar sin pánico, abrir/cerrar ayuda y que abrir ayuda cierre el conversor de unidades.
- Se ampliaron las pruebas unitarias de `editor_key_binding` con F1, F9, Esc, Ctrl+T y Ctrl+~.
- Se conservan las regresiones: 657/657 expresiones, 310/310 cadenas de unidades y casos de columna.

## 5. Límites y pendientes

- F9: el rango Auto→0→…→6 está respaldado por el menú real, pero el orden exacto del ciclo y el redondeo de 0–4 frente al original no se ejecutaron; el ciclo es decisión propia. El efecto de fijo en bin/oct/hex no se probó (el formateador ignora `digits` en esas bases, como antes).
- Ctrl+~: su efecto en el campo de memoria y en bases no decimales no se midió; solo se aplica al resultado decimal.
- Ctrl+T: no se verificó el comportamiento real de la ventana siempre encima con interacción manual; la tarea se envía a iced. La persistencia se añadió en `docs/fase5/acerca-y-persistencia.md`.
- F1/Esc: la ayuda es propia y no es el archivo CHM original; Esc minimiza solo con el editor enfocado y sin prompter abierto. La prueba manual real de teclas sigue pendiente por la limitación de entrada sintética de CUA.
- Los menús Archivo y Edición se implementaron después en `docs/fase5/menus.md`; siguen pendientes otras opciones de sistema no verificadas, pestañas de idioma/teclado y la prueba manual general.

## 6. Ampliación 19‑12‑2026: decimales 0–6 desde evidencia estática

- Se inspeccionó el recurso DFM del ejecutable original: `TPopupMenu PopupMenuDigit` contiene `ItemDigitAuto` (`auto`), `ItemDigitSeparator` (separador), y `ItemDigit0`…`ItemDigit6` con textos `0 - #`, `1 - #,#`, …, `6 - #,######`. No hay 7 u otros valores en el menú. Esto resuelve la duda de rango sin ejecutar el oráculo.
- El mismo DFM conserva `TComboBox ComboSeparator`, `Style=csDropDownList` y `ComboSeparatorChange`, dentro del grupo del separador de miles. La ayuda inglesa (tema de Program settings) dice que el separador puede cambiarse y que se ve un ejemplo en azul, pero no enumera opciones. El combo no serializa sus items en el DFM (se cargan en tiempo de ejecución), así que sus valores concretos siguen sin conocerse.
- **Cambio:** `CycleDigitFormat` recorre ahora `Auto → Fixed(0) → Fixed(1) → … → Fixed(6) → Auto` por calculadora. La persistencia ya admitía `-1` y `0–6`; no cambia el formato del archivo. La ayuda propia de atajos muestra «Decimales: automático → 0 → … → 6» y se recapturó.
- **Pruebas nuevas/ajustadas:** `format::tests::fixed_zero_to_six` comprueba `Pi` con 0–6 (`3`, `3.1`, `3.14`, `3.142`, `3.1416`, `3.14159`, `3.141593`); `f9_cicla_automatico_0_a_6...` recorre todo el ciclo, independencia y persistencia. Total: **97 pruebas verdes** (33 núcleo, 64 app).
- **Límites:** en este paso no se añadió un desplegable de decimales; se usa F9 como antes. El orden de recorrido y el redondeo de 0–4 no se contrastaron ejecutando el original. Las opciones del combo de separador siguen pendientes; el agrupador propio usa backtick y Ctrl+~. La ayuda se recapturó en [ventana-ayuda-atajos.png](../fase2/capturas/ventana-ayuda-atajos.png).

### Ampliación: menú directo de decimales (décimo incremento)

- La barra de utilidades añade un botón **`dec auto` / `dec 0`…`dec 6`** que abre un menú desplegable propio con **Automático** y las siete opciones fijas confirmadas por el DFM. El formato activo aparece marcado con un punto y en amarillo.
- Al elegir una opción se aplica a la calculadora activa, se recalcula su resultado y se cierra el menú. Cualquier otra acción distinta de abrir/cerrar este menú también lo cierra; abrir otro menú lo cierra. F9 sigue recorriendo todo el ciclo. El formato y el agrupador continúan persistiendo en la sesión.
- La posición del desplegable es propia (anclado bajo el botón, sobre la botonera); no se observó la colocación exacta del `But_digit` original, cuyo nombre solo aparece en la sección de código.
- Nueva prueba de integración en `tests/formatting_shortcuts.rs`: abrir el menú, elegir Fixed(4) → `Pi` da `3.1416`, el menú se cierra; ToggleAlwaysOnTop también lo cierra y activa siempre encima; volver a Automático restaura `3.14159265358979`.
- **Total actualizado: 98 pruebas verdes** (33 núcleo, 65 app). Captura: [menú de decimales con Fixed(4)](../fase2/capturas/ventana-menu-decimales.png).
- **Límites:** no incluye las opciones del combo de separador de miles; la etiqueta usa punto decimal (`#.####`) aunque el DFM original muestre comas como patrón de ejemplo. No se ejecutó el oráculo; la selección directa no se probó con ratón real.

### Ampliación: botón visible del agrupador (undécimo incremento)

- El DFM del formulario principal contiene `But_separator`, junto a los controles de resultado; la ayuda identifica el agrupador de dígitos del resultado. Se añade un botón visible **`grp on` / `grp off`** junto a `dec` en la barra de utilidades. Cuando está activo se muestra en amarillo; al pulsarlo envía el mismo `Message::ToggleDigitGrouping` que Ctrl+~.
- El botón refleja y modifica el agrupador de la calculadora activa; el estado se sigue persistiendo en la sesión. No cambia el carácter de agrupación (backtick) ni se añade el combo de separador.
- Pruebas existentes de Ctrl+~ y persistencia cubren el mensaje y el estado; no se añadió una prueba nueva de la etiqueta visual. Total: **98 pruebas verdes** (33 núcleo, 65 app). Se recapturó `ventana-menu-decimales.png`, que ahora muestra `dec 4` y `grp on` junto al menú abierto.
- **Límite:** la etiqueta `grp on/off` y su estilo son propios, no se copió un icono original; la posición de `But_separator` en el original no se reconstruyó desde el DFM. La selección con ratón sigue pendiente de prueba manual.

### Ampliación: catálogo del separador recuperado (duodécimo incremento)

El análisis estático del código original localizó la rutina que añade **10 bytes** a `ComboSeparator.Items`: `` ` ``, espacio, `'`, `,`, `.`, `‘`, `’`, `°`, `´`, `·`. Ya no queda pendiente el catálogo: Program settings → General permite elegir entre esas diez opciones; el borrador respeta Cancelar/Guardar/Aceptar, se persiste como `group_separator=<código Unicode>` en `rhex-ajustes=1`, y `format_number_with_separator` aplica el carácter al resultado decimal agrupado y también a bin/oct/hex. Las anotaciones anteriores de «separador pendiente» describen el estado histórico. Detalle, bytes, pruebas y capturas en [separador de miles](separador-miles.md).
