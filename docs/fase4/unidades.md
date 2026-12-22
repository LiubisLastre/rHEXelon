# Fase 4 — conversor de unidades

**Fecha:** 19‑12‑2026. **Estado:** primer incremento de Fase 4 ejecutado: catálogo y conversión en `rhex-core`, ventana del conversor en `rhex-app`, apertura por F8 y por el menú Herramientas. La ventana se capturó con estado sembrado y se corrigió el layout revisado. La interacción sintética de CUA sigue sin llegar a iced/winit; la prueba manual con ratón/teclado queda pendiente.

> **Nota de estado (22‑12‑2026, D‑060):** el conversor dejó de ser una capa de la ventana principal y es una ventana nativa independiente de 448×358 de cliente, con marco del sistema, título localizado e icono propio. Se abre por F8 o Herramientas, no bloquea la calculadora, se puede tener junto a la columna y su ayuda contextual se muestra dentro de ella. Detalle en [ventanas de herramientas](../fase5/ventanas-herramientas.md).

## 1. Evidencia utilizada

Se implementó a partir de [unidades-resultados.md](../oraculo/unidades-resultados.md), `unidades-categorias.json`, `unidades-mediciones-1.json`, `unidades-interaccion.json` y los criterios A5 de [criterios-aceptacion.md](../g0/criterios-aceptacion.md). No se ejecutó el oráculo en este incremento ni se modificó configuración real alguna.

Hechos aplicados:

- 14 categorías en el orden alfabético real y **169 unidades** visibles; se excluye `dyne per centimetre^2`, que existe en el `.lng` pero no en la interfaz.
- 155 mediciones con dos igualdades cada una: **310 cadenas** de referencia. `results[0]` es derecha→izquierda (línea inferior); `results[1]` es izquierda→derecha (línea superior).
- La presentación usa el formato automático decimal de hasta 15 cifras significativas, sin agrupador de miles y con `E` mayúscula. Se añadió `rhex_core::format_plain_decimal` reutilizando el formateador existente con agrupador desactivado; el formato normal de la calculadora no cambia.
- La temperatura es afín. El resto de categorías usa factores relativos a la unidad de referencia de su categoría.
- Magnitudes válidas: signo negativo, decimal con punto y notación científica. `1,5`, `abc` y vacío muestran `...` en ambas líneas sin modal.

## 2. Núcleo puro

Nuevo módulo [`units.rs`](../../crates/rhex-core/src/units.rs) y tablas propias [`units_data.rs`](../../crates/rhex-core/src/units_data.rs).

- `categories()` devuelve las 14 categorías y sus unidades.
- `convert(category, from, to, amount)` aplica el modelo afín `base = amount·factor + offset` y `resultado = (base_destino − offset_destino) / factor_destino`.
- `parse_amount(text)` valida la entrada; `format_conversion_lines(...)` devuelve `ConversionLines { top, bottom }` con las dos igualdades visibles.

### Factores propios

Los factores no se sustituyeron por definiciones modernas. Para cada unidad no térmica se calcularon, con la evidencia JSON, los intervalos decimales que producen la cadena redondeada de ida y la de vuelta; se escogió un valor interior y se redondeó a 24 cifras significativas. El resultado está dentro de Extended de 64 bits de mantisa y reproduce ambos sentidos impresos. La tabla de referencia del propio catálogo usa factor 1.

Para temperatura se usan las relaciones afines observadas:

| Unidad | Factor a Kelvin | Offset a Kelvin |
|---|---:|---:|
| Kelvin [K] | 1 | 0 |
| Celsjusz [C] | 1 | 273.15 |
| Fahrenheit [F] | 5/9 | 459.67·5/9 |
| Rankin [Rank] | 5/9 | 0 |
| Reaumur [R] | 1.25 | 273.15 |

La implementación usa `+273.15` para Celsius/Reaumur y los equivalentes decimales de 5/9 y 459.67·5/9 para Fahrenheit/Rankin. Esto reproduce los casos observados `100C=212F`, `0C=32F`, `-40C=-40F`, `37C=98.6F`, `1C=33.8F` y las conversiones inversas.

## 3. Interfaz

- **Apertura:** F8 en el editor y Herramientas → Conversor de unidades. El menú Herramientas muestra además Divisas como fuera de alcance y Columna de números como próxima fase; no cambia el estado de la calculadora.
- **Ventana:** capa centrada de 448×358 dentro de la ventana principal de 457×399, con título «Units converter» y cierre por × o Cerrar. Es una adaptación del original de 488×394 al tamaño fijo de nuestra ventana principal.
- **Contenido:** lista izquierda de 14 categorías (orden real); campo de magnitud inicialmente `1`; panel con las dos igualdades; lista roja de la unidad izquierda y lista verde de la derecha, ambas con la primera unidad preseleccionada; ruedas de desplazamiento. Cambiar de categoría vuelve a la primera unidad en ambos lados y conserva la magnitud escrita.
- La selección de una unidad recalcula de inmediato las dos líneas. El campo conserva el texto tecleado; las líneas usan la magnitud normalizada por el formato automático (`1e3` se muestra como `1000`), como en la evidencia.
- Los nombres visibles del catálogo y las categorías son los observados en inglés; el resto de textos propios permanece en español provisional (P‑002).

Capturas propias:

- [Conversor inicial: angle, 1 radián](../fase2/capturas/ventana-unidades-inicial.png)
- [Conversión de longitud: 2 inch [in.] ↔ metre [m]](../fase2/capturas/ventana-unidades-conversion.png)
- [Menú Herramientas desplegado](../fase2/capturas/ventana-menu-herramientas.png)

Las capturas se hicieron con el binario real y una utilidad temporal que sembraba el estado mediante `Message`, sin escribir en `%APPDATA%`. La utilidad se eliminó.

## 4. Pruebas y validación

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
cargo test --workspace --release --offline
cargo build -p rhex-app --offline
```

- **64 pruebas verdes** en debug y release: 28 del núcleo y 36 de la aplicación.
- Núcleo: las 3 pruebas unitarias de `units.rs`, más [`tests/units.rs`](../../crates/rhex-core/tests/units.rs) que lee los JSON de `docs/oraculo/` y comprueba:
  - las 14 categorías, sus nombres y el orden de las 169 unidades;
  - **las 310 cadenas** de las 155 mediciones, con el orden visual correcto;
  - los 8 casos de magnitud (`0`, `-1`, `0.5`, `1,5`, `1e3`, `0.3333333333333333`, `1000000000000000`, `abc`) y los 5 de temperatura;
  - que `dyne per centimetre^2` no está en el catálogo.
- Aplicación: 3 pruebas nuevas en [`tests/units_converter.rs`](../../crates/rhex-app/tests/units_converter.rs) cubren apertura, categoría y selección de unidades, magnitudes inválidas, conservación de la calculadora, temperatura y menú Herramientas.
- La regresión de expresiones sigue en **657/657**.
- Se revisó visualmente la ventana real en estado inicial, en una conversión de longitud y con el menú Herramientas.

### Límites y huecos

- La entrada sintética de CUA sigue sin llegar a iced/winit; F8, la escritura en el campo y los clics de listas se validan por estado y con capturas sembradas, no con interacción manual real.
- **GAP‑U2:** no se exploraron límites máximos de magnitud, pegado ni redondeo fino de cada factor interno más allá de la coincidencia de las 310 cadenas y los casos interactivos. Los factores son representaciones propias compatibles con lo observado, no una recuperación de los bits originales.
- La ventana no tiene botón Help ni ventana nativa independiente; el original medía 488×394. La adaptación conserva contenido y flujo.
- Divisas, publicación/descarga y Chart 2D siguen fuera de alcance. Columna de números y el resto de ajustes quedan para las siguientes fases.
