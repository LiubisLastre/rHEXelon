# rhex-core

Biblioteca pura del motor de expresiones de rHEXelon. No depende de `iced`, no abre ventanas, no lee archivos y no usa la red. No tiene dependencias de ejecución: el único código de producto es Rust propio. `serde_json` se usa solo como dependencia de pruebas para leer los JSON de evidencia del oráculo.

## Uso mínimo

```rust
use rhex_core::{evaluate_text, EvalSettings};

let salida = evaluate_text("Root(2)^2-2", &EvalSettings::default()).unwrap();
assert_eq!(salida, "-1.0842021724855E-19");
```

Para funciones y variables de usuario se usa `Session`:

```rust
use rhex_core::{Extended, Session};

let mut sesion = Session::new();
sesion.define_variable("x", Extended::from_decimal("2.5").unwrap()).unwrap();
sesion.define_function("doble", &["a"], "a*2").unwrap();
assert_eq!(sesion.evaluate_text("doble(x)").unwrap(), "5");
```

La API pública expone además `Extended`, `AngleUnit`, `OutputBase`, `DigitFormat`, `Presentation`, el catálogo de 41 funciones y 8 constantes (`builtin_functions`, `builtin_constants`), y errores tipados que distinguen presentación en línea y modal.

El conversor de unidades se usa así:

```rust
use rhex_core::{categories, format_conversion_lines};

assert_eq!(categories().len(), 14);
let lineas = format_conversion_lines(4, 0, 0, "1");
assert!(lineas.top.contains("parsec"));
```

`categories()` devuelve las 14 categorías en orden y sus 169 unidades; `convert` aplica factores afines propios y `format_plain_decimal` presenta sin agrupador de miles, como el conversor observado.

La columna de números se calcula con `compute_column` y `ColumnOperator`; `format_significant_plain(valor, 8)` reproduce la presentación de la columna derecha y `normalize_column_row` aplica el operador por omisión. Las filas con `;` quedan deshabilitadas y un error deja el resultado en `error` sin modal.

## Pruebas

```powershell
cargo test -p rhex-core --test oraculo -- --nocapture
cargo test -p rhex-core --test units
cargo test --workspace
```

La primera ejecuta las 657 expresiones de [casos-verificados.tsv](../../docs/oraculo/casos-verificados.tsv) (la fila ORC‑0650 es una acción de botón y se omite de forma explícita). La segunda comprueba las 310 cadenas de las mediciones de unidades, el catálogo y la interacción. La tercera incluye además pruebas unitarias, de API, de bordes y de documentación.

## Requisito de arquitectura

La evaluación usa la pila x87 mediante `core::arch::asm!` para reproducir Extended de 80 bits con 64 bits de mantisa, fijando precisión extendida y redondeo al par durante cada operación. Esta implementación está validada en Windows x86_64; no hay todavía una alternativa portable para otras arquitecturas. Los detalles y huecos sin contraste están en [la ficha de Fase 1](../../docs/fase1/motor-expresiones.md).
