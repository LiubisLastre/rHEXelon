# Fase 5 — separador de miles configurable (catálogo original recuperado)

**Fecha:** 19‑12‑2026. **Estado:** duodécimo incremento de Fase 5. El catálogo exacto de separadores del original se recuperó mediante análisis estático del ejecutable; ya está implementado en Program settings → General, se aplica al formatear resultados y se persiste en `rhex-ajustes=1`. No se ejecutó el oráculo ni se tocó la configuración real del usuario.

## 1. Cómo se obtuvo el catálogo

El DFM del formulario `TFrmSetup` declara `TComboBox ComboSeparator`, de solo lectura (`csDropDownList`), dentro del grupo «separador de miles en la calculadora» y con `OnChange=ComboSeparatorChange`, pero no serializa sus elementos. La ayuda inglesa solo dice que el separador se puede cambiar y que hay un ejemplo visible, y no enumera opciones.

Para no inventarlas:

1. Se instaló Capstone y pefile **solo en `target/tools/`** (extracción directa de wheels de PyPI al workspace), sin añadir dependencias al proyecto ni al Cargo.
2. Se usó el DFM y la tabla de métodos publicados de `TFrmSetup` como punto de partida para orientar el código desensamblado, y se rastrearon las referencias al campo `ComboSeparator` y a su `TStrings` (`[combo+0x1ec]`).
3. La rutina localizada recorre **10 bytes** desde el puntero global `0x537c9c`, que apunta a `0x5370b4`, y los añade a `ComboSeparator.Items`. El campo del combo en el formulario es `[formulario+0x34c]`.
4. Los diez bytes, en orden, son:

   | Byte (CP1250/ANSI) | Carácter Unicode propio | Presentación en la UI |
   |---|---|---|
   | `0x60` | `` ` `` | `` ` `` |
   | `0x20` | espacio | `esp` |
   | `0x27` | apóstrofe | `'` |
   | `0x2c` | coma | `,` |
   | `0x2e` | punto | `.` |
   | `0x91` | `‘` (comilla simple tipográfica izquierda) | `‘` |
   | `0x92` | `’` (comilla simple tipográfica derecha) | `’` |
   | `0xb0` | `°` (grado) | `°` |
   | `0xb4` | `´` (acento agudo) | `´` |
   | `0xb7` | `·` (punto medio) | `·` |

Esto coincide con `ThousandSeparator=96` (backtick) observado en la configuración real. La ayuda inglesa de la versión 6.05 anota además que el separador de grupos de Bin/Oct/Hex es el mismo que el de decimales.

Las herramientas temporales de análisis (`target/tools/`, wheels descargados) no son dependencias ni recursos del producto y se eliminan al terminar.

## 2. Núcleo

- Nuevo `rhex_core::format_number_with_separator(value, presentation, group_digits, separator: char)`. Usa el separador elegido en el resultado decimal agrupado y en los grupos de binario, octal y hexadecimal.
- `format_number` conserva su firma y delega en el nuevo con backtick, para API y pruebas existentes. El punto decimal de la fracción sigue siendo `.` y no lo cambia este ajuste.
- Si el agrupador de una calculadora está desactivado (`grp off`), el separador no se inserta en decimal; bin/oct/hex siguen agrupando como antes, con el separador elegido.
- Prueba nueva: `1·234·567.891` con `·`; `hex: 01 23 45` con espacio y agrupador decimal apagado; `1234567` sin grupos no contiene separador.

## 3. Ajustes y persistencia

- `LocalSettings` incorpora `group_separator: char`; `rhex-ajustes=1` escribe `group_separator=<código Unicode decimal>` (por ejemplo 96 para backtick, 183 para `·`).
- Lectura compatible: un archivo anterior sin la clave usa backtick; se rechazan códigos inválidos, repetidos o fuera de los diez observados.
- `App.group_separator` es global; las tres calculadoras lo usan al recalcular sus resultados. Los grupos activados/desactivados (`group_digits`) siguen siendo por calculadora.
- `run` carga el separador de los ajustes antes de construir la ventana. `App::set_group_separator` solo acepta el catálogo observado.
- **Borrador:** abrir Program settings copia el separador activo. Elegir otro actualiza el borrador y la etiqueta «actual»; **Guardar/Aceptar** lo aplica y recalcula las tres calculadoras; **Cancelar** lo descarta.
- `SettingsSelectGroupSeparator(char)` ignora caracteres fuera del catálogo sin alterar el borrador.

## 4. Interfaz

Program settings → General (capa 448×360) añade, bajo las casillas de recordar:

- título «Separador de miles en el resultado — actual: …»;
- fila de diez botones en el orden observado: `` ` ``, `esp`, `'`, `,`, `.`, `‘`, `’`, `°`, `´`, `·`;
- el botón del separador del borrador se muestra amarillo.

El ajuste es global. El agrupador por calculadora (`grp on/off`, Ctrl+~) sigue independiente. La nota de opciones no disponibles ya no menciona el separador; solo ajuste a bordes, inicio con Windows, pistas y bandeja.

Capturas propias:

- [General con las diez opciones y punto medio seleccionado en el borrador](../fase2/capturas/ventana-ajustes-general.png)
- [Resultado decimal `123·456·789.333333` tras Guardar](../fase2/capturas/ventana-separador-punto-medio.png)

La primera captura se revisó con `·` seleccionado y «actual: «·»» visible; la segunda aplica el ajuste y muestra `123456789+1/3` con el punto medio.

## 5. Pruebas y validación

- **100 pruebas verdes**: 34 del núcleo y 66 de la aplicación.
- Núcleo: `format::tests::custom_group_separator_decimal_and_radix`.
- Integración en [`tests/settings.rs`](../../crates/rhex-app/tests/settings.rs): `separador_de_agrupacion_borrador_persistencia_y_bases`:
  - valor por omisión backtick (`123`456`789.333333`);
  - elegir `·` no cambia el resultado hasta Guardar; Cancelar descarta;
  - carácter no observado `@` se ignora;
  - Guardar aplica `123·456·789.333333`, carga `group_separator=183` y recalcula;
  - con la misma elección, `74565` en hexadecimal da `hex: 01·23·45`;
  - un `App` nuevo con `set_group_separator('·')` da `1·234·567`.
- Unitaria de ajustes ampliada: `group_separator=183` ida y vuelta, ausencia de la clave = backtick y valor no observado rechazado.
- Regresiones intactas: 657/657 expresiones, 310/310 cadenas de unidades, columna, teclados, decimales F9/menú, ayuda y menús.
- `cargo fmt --all -- --check`, Clippy `-D warnings`, pruebas debug/release y `cargo build -p rhex-app --offline` pasan.

## 6. Límites

- La UI usa una fila de botones, no un `TComboBox` desplegable; la disposición exacta del formulario original no se reconstruyó.
- No se probó manualmente el clic real sobre los botones ni el efecto sobre la memoria o las líneas del conversor; la evidencia de la ayuda y del código es estática. El valor de memoria conserva su presentación automática con backtick y no se modificó.
- El orden de los diez elementos es el de la tabla de bytes original. El texto `esp` y los botones son propios; no se copia ningún recurso gráfico.
- No se abrió el aislamiento temporal del oráculo ni se modificó `hexelon.ini` / `keyboard.ini`; el análisis fue estático y las herramientas temporales se eliminaron.
- Siguen pendientes las demás opciones de sistema no verificadas y la prueba manual general de interacción.

### Ampliación: ejemplo azul en vivo (decimocuarto incremento)

- El DFM original incluye `LabelSeparator` / `LabelPrzyklad` con un ejemplo en un campo azul. Se añadió en Program settings → General una línea **«Ejemplo:»** con un recuadro azul claro a la derecha que muestra `1<separador>234<separador>567` usando el separador del **borrador**. Al pulsar otro de los diez botones cambia inmediatamente, antes de Guardar; Cancelar restaura el aspecto anterior y no persiste.
- La captura actualizada [ventana-ajustes-general.png](../fase2/capturas/ventana-ajustes-general.png) muestra `1·234·567` con `·` seleccionado, además de «Iniciar con Windows». El panel de 448×360 sigue cabiendo en la ventana.
- Es un cambio solo de `view.rs`; no cambia el núcleo, la persistencia ni las pruebas. Se mantienen **102 pruebas verdes** (34 núcleo, 68 app).
- **Límite:** el texto del ejemplo y su estilo son propios; no se reconstruyó el tamaño ni la fuente exacta del label original. La prueba es visual con estado sembrado; el clic real con ratón sigue pendiente por CUA.
