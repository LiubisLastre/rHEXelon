# Fase 5 — columna de números

**Fecha:** 19‑12‑2026. **Estado:** segundo incremento de Fase 5 ejecutado. La herramienta local «Column of numbers» está implementada en el núcleo y en la ventana; se abre desde Herramientas. Se capturó con estado sembrado y se corrigió el centrado de los botones de operador/ángulo detectado en la revisión visual. La interacción sintética de CUA sigue sin llegar a iced/winit.

> **Nota de estado (21-12-2026, D‑048):** la columna ya persiste en un archivo propio `%APPDATA%\rhex-app\columna.txt` (`rhex-columna=1`) las filas confirmadas, el operador por omisión y el ángulo, con máximo 10 000 filas. La fila a medio editar y la selección no se guardan. Al abrir la columna se restauran las filas y queda un campo vacío al final para añadir otra. Pruebas en `crates/rhex-app/tests/column_persistence.rs`; formato y momento de guardado son decisión propia porque el `numbers.dat` original no se observó. Ver [auditoría §7](../auditoria/estado-y-pendientes-2026-12-21.md).

> **Nota de estado (22‑12‑2026, D‑060):** la columna dejó de ser una capa de la ventana principal y es una ventana nativa independiente de 360×362 de cliente, con marco del sistema, título localizado e icono propio. Puede convivir con el conversor y con la calculadora principal; su ayuda se muestra dentro de la propia ventana. Detalle en [ventanas de herramientas](ventanas-herramientas.md).

## 1. Evidencia aplicada

Se usó [columna-numeros-resultados.md](../oraculo/columna-numeros-resultados.md), los criterios A6 de [criterios-aceptacion.md](../g0/criterios-aceptacion.md) y las capturas del original `reference/capturas-usuario/columna-01`…`columna-05`.

- Empieza vacía con `Result: 0`; la fila nueva queda activa.
- Una fila sin operador inicial usa el **operador por omisión** (inicialmente `+`) y se normaliza al confirmar: `5` → `+5`, y con multiplicación `5` → `*5`.
- Un operador inicial explícito (`+`, `-`, `*`, `/`) se aplica al acumulador. La columna derecha muestra `=valor` de la expresión de la fila **sin aplicar el operador**.
- Casos obligatorios: `+5`, `/2`, `+sin(45)*100` → derecha `=5`, `=2`, `=70.710678`; resultado `73.210678`. Con `+10`, `*5` (operador por omisión multiplicación en la segunda) → `50`.
- `;` al inicio deshabilita la fila: se muestra en gris, la derecha queda vacía y no altera el acumulador ni el resultado.
- Ángulo de la ventana: Degrees/Radians/Grads. En Radians `+sin(90)` muestra `=0.89399666` y el acumulado `50.89399666`; al volver a Degrees la misma fila pasa a `=1` y el total a `51`.
- F2 edita la fila seleccionada con su texto; confirmar/Enter recalcula en cascada. Insertar añade una fila vacía debajo de la seleccionada; eliminar quita la seleccionada. Clear vacía todo y vuelve a `Result: 0` sin confirmación.
- `+1/0` deja la fila en error (rojo), la derecha vacía y `Result: error`, sin modal.

## 2. Núcleo puro

Nuevo módulo [`column.rs`](../../crates/rhex-core/src/column.rs), exportado desde `rhex-core`:

- `ColumnOperator { Add, Subtract, Multiply, Divide }` con símbolo y aplicación al acumulador.
- `normalize_column_row(text, default_operator)` antepone el operador por omisión cuando no hay operador inicial; respeta filas vacías, `;` y operadores explícitos.
- `compute_column(rows, default_operator, session)` devuelve `ColumnComputation { rows, total, failed }`.
- `ColumnRowKind { Value, Disabled, Empty, Error }`; cada `ColumnRow` lleva el texto normalizado, la clase y `shown` (por ejemplo `=70.710678`).

### Presentación y acumulación

La evidencia muestra que la columna derecha usa **8 cifras significativas**: `70.710678`, `0.89399666`, y también `=1`, `=10`, `=5`. Se añadió `format_significant_plain(value, 8)` al formateador del núcleo reutilizando el redondeo decimal exacto existente.

El resultado inferior coincide con usar como operando el valor redondeado que se muestra en la derecha: `2.5 + 70.710678 = 73.210678`, `50 + 0.89399666 = 50.89399666`. Por tanto, la implementación redondea primero a 8 cifras significativas, representa ese operando en Extended y lo aplica al acumulador; el resultado se presenta con el formato automático decimal usual sin agrupadores. Esto reproduce todos los casos observados. El redondeo interno exacto del binario original queda como **GAP‑K1** no recuperado bit a bit.

- El acumulador parte de `Extended::ZERO`.
- Una fila vacía no muestra nada y no contribuye; una fila `;…` está deshabilitada; un error en cualquier fila deja `failed = true` y `total = "error"`. Las filas posteriores se siguen evaluando para su columna derecha, pero el total permanece `error` (comportamiento no observado para errores intermedios; se documenta como decisión propia).
- La sesión recibe la misma configuración de usuarios/funciones de usuario de la aplicación; la evaluación usa `Session` con el ángulo activo de la columna. No hay matemática en la vista.

## 3. Interfaz

- **Apertura:** **Herramientas → Columna de números**. Cierra otras capas abiertas y no modifica la calculadora principal.
- Capa centrada de 360 px de ancho; altura 306 px con las opciones cerradas y 362 px con ellas abiertas, dentro de la ventana principal de 457×399. El original medía 236×388; se adapta el contenido propio al tamaño fijo disponible.
- Barra: **+ Fila**, **- Fila**, **Editar**, **Limpiar**, **Opciones** y cierre ×.
- Tabla de dos columnas (expresión y valor `=…`): filas confirmadas seleccionables; la fila seleccionada se resalta en azul; la fila en edición muestra un campo de texto propio; al confirmar con Enter se normaliza y aparece la siguiente fila vacía activa. El botón **Editar** y **F2** inician la edición de la fila seleccionada. `F2` se atiende mediante `iced::keyboard::on_key_press` cuando la columna está abierta; el campo de edición usa `on_submit`.
- **Opciones** despliega dos filas de botones:
  - Operador por omisión `+ - * /`, activo en amarillo; cambiarlo recalcula las filas existentes con su propio operador guardado.
  - `Angle :` con `Deg`, `Rad`, `Grad`; cambiarlo reevalúa de inmediato.
- **Result :** campo amarillo alineado a la derecha; `error` en rojo cuando falla alguna fila. Barra inferior con `Angle : Degrees/Radians/Grads` y el operador por omisión activo.
- **Estado y persistencia (D‑048):** las filas confirmadas, el operador por omisión y el ángulo se guardan en `columna.txt` al cambiar y al cerrar; se restauran al volver a abrir la columna. La fila a medio editar y la selección no se persisten. El formato exacto y el momento de guardado del `numbers.dat` original no se observaron: es una decisión propia documentada y el contraste sigue abierto (GAP‑K1 residual).
- Reglas para casos no observados: si no hay selección, `+ Fila` añade al final; eliminar con selección borra esa fila y deja el resultado recalculado; las filas vacías se conservan como huecos sin efecto. Quedan documentadas como decisiones propias dentro de GAP‑K1.

### Capturas propias

- [Caso obligatorio: +5, /2, +sin(45)*100 → Result 73.210678](../fase2/capturas/ventana-columna-numeros.png)
- [Opciones abiertas: operador, Radians, fila ;+100 deshabilitada y error de ángulo reevaluado](../fase2/capturas/ventana-columna-opciones.png)

Las capturas se obtuvieron con el binario real y una utilidad temporal que sembraba los mensajes; la utilidad se eliminó y el binario principal se reconstruyó. En la primera captura con opciones se vio que `-`, `*` y `/` quedaban cortados por alineación a la izquierda; se centraron los botones y se recapturó.

## 4. Pruebas y validación

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
cargo test --workspace --release --offline
cargo build -p rhex-app --offline
```

- **76 pruebas verdes** en debug y release: 32 del núcleo y 44 de la aplicación.
- Núcleo: 4 pruebas nuevas en `column.rs`:
  - caso obligatorio `+5 /2 +sin(45)*100` → `73.210678` y `=5`, `=2`, `=70.710678`;
  - normalización con operador por omisión y `+10`, `*5` → `50`;
  - `;+100` deshabilitada, Radians `=0.89399666` y acumulado `50.89399666`, vuelta a Degrees `=1` y `51`;
  - error `+1/0`, filas vacías y total `error`.
- Aplicación: 4 pruebas en [`tests/column.rs`](../../crates/rhex-app/tests/column.rs):
  - apertura, estado inicial `0`, filas y caso obligatorio, cierre sin cambiar la calculadora;
  - edición de fila intermedia `/2`→`*3`, inserción debajo, eliminación y Clear;
  - operador por omisión, fila deshabilitada y cambio de ángulo en vivo;
  - apertura desde Herramientas, error sin modal y opciones.
- La regresión de expresiones sigue en **657/657** y la de unidades en **310/310 cadenas**.

### Límites GAP‑K1

Tras D‑048, la persistencia propia está implementada y probada (incluido el rechazo de archivos inválidos y el máximo de 10 000 filas), pero no se verificó que el contenido guardado coincida con el `numbers.dat` original. Siguen pendientes de contraste: otros errores de sintaxis/función/variables, filas vacías intercaladas, borrar primera/última fila, portapapeles, ayuda contextual y recuperación exacta del factor de redondeo interno; varias de ellas ya tienen pruebas locales de estado. La tecla F2 se conecta globalmente cuando la columna está abierta; su prueba manual real y la del nuevo guardado quedan pendientes por la limitación conocida de entrada sintética de CUA. Los botones visibles Editar/Insertar/Eliminar/Clear y el campo de edición ofrecen el mismo flujo sin depender de atajos.
