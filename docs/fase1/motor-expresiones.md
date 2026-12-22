# Fase 1 — motor puro de expresiones

**Fecha:** 19‑12‑2026. **Estado:** implementado y validado contra el banco del oráculo; **UI no iniciada**. G0 fue aprobado por el usuario con el alcance y los huecos residuales de [la entrega de Fase 0](../g0/entrega-fase0.md).

## 1. Entregable

- Workspace Cargo en la raíz, con un único crate de producto: [`rhex-core`](../../crates/rhex-core/Cargo.toml).
- Biblioteca pura, sin dependencias externas, sin binario, sin iced, sin archivos, sin red y sin acceso al entorno. No hay código de interfaz en esta fase.
- Modelo numérico Extended de 80 bits con 64 bits de mantisa (D‑010), no `f64` ni decimal de precisión arbitraria para calcular.
- Léxico, parser, evaluador, las 41 funciones nombradas, las 8 constantes, los operadores/formas del inventario, tres modos angulares, bases de salida, formato automático/fijo, errores tipados y una sesión lógica con variables y funciones de usuario en memoria.
- Regresión automática contra [`docs/oraculo/casos-verificados.tsv`](../oraculo/casos-verificados.tsv), no contra los 147 ejemplos sin contrastar de la ayuda.

No se tocó `Legacy_app/`, no se ejecutó el original y no se añadieron recursos ajenos. El proyecto no incluye archivos de configuración, datos de usuario ni bibliotecas del original.

## 2. Modelo numérico

`Extended` ocupa 80 bits útiles con el diseño x87: 64 bits de significando (bit entero explícito), 15 bits de exponente con sesgo 16383 y un bit de signo. El rango finito va de `2⁻¹⁶³⁸²` normal hasta `(2 − 2⁻⁶³)·2¹⁶³⁸³`.

Decisiones de implementación:

1. **Operaciones con x87 real.** Suma, resta, multiplicación, división, raíz cuadrada, resto, redondeo a entero, series trigonométricas, logaritmos, exponencial y potencias no enteras se apoyan en instrucciones x87 (`FADD`, `FMUL`, `FSQRT`, `FPREM`, `FRNDINT`, `FYL2X`, `F2XM1`, `FSCALE`, `FSIN`, `FCOS`, `FPTAN`, `FPATAN`).
2. **Precisión extendida forzada.** La palabra de control x87 de Windows observada en la máquina de compilación era `0x027F` (precisión doble). Cada operación guarda la palabra actual, fija precisión extendida de 64 bits y redondeo al más cercano par, ejecuta y restaura la palabra original. Sin ese ajuste, `Root(2)^2-2` no daría el residuo de 64 bits observado.
3. **Conversión decimal exacta.** `Extended::from_decimal` y el formateador decimal usan un entero sin signo grande propio (`Big`) para redondear al par directamente entre decimal y binario. No se pasa por `f64`. `to_f64` existe solo como diagnóstico y no se usa en evaluación.
4. **Potencia entera.** Los exponentes enteros se calculan por exponenciación binaria con Extended; los no enteros, y las raíces con índice distinto de 2, usan logaritmo/exponencial x87. `Root(x)` y `Root(x;2)` usan `FSQRT` para conservar el caso `Root(2)^2-2`.
5. **Trigonométricas directas.** `Sin`, `Cos` y `Tan` redondean internamente a 8 decimales, como observó el oráculo. Las inversas y `LinesAngle` no aplican ese redondeo.
6. **Subnormales.** El parser y las operaciones conservan subnormales, pero la presentación automática los muestra como `0`, que es lo observado para `1e-4932` y menores. El comportamiento exacto en operaciones con subnormales queda como GAP‑N1/F1.
7. **Arquitectura.** La implementación usa `core::arch::asm!` y está validada en Windows x86_64. No existe aún respaldo para ARM u otras arquitecturas. Si se necesita portabilidad, habrá que decidir entre una emulación software de 80 bits o una estrategia por plataforma; no se ha fingido que un `f64` sea equivalente.

## 3. Gramática y semántica implementadas

Precedencia, de mayor a menor:

1. primario con signo menos opcional;
2. postfijos `!` y `%` (como máximo uno directo; `(50%)!` sí se admite);
3. `^`, asociativa por la izquierda;
4. `*` y `/`, izquierda a derecha;
5. `+` y `-`, izquierda a derecha;
6. comparaciones `< > == <> <= >=`, al mismo nivel, izquierda a derecha.

El prefijo `+` no existe; la multiplicación implícita no existe. El menos de un exponente se admite (`2^-3`). Los espacios se eliminan, los agrupadores con acento grave se ignoran, la coma decimal se normaliza a punto y los nombres integrados no distinguen mayúsculas. `Bin`, `Oct` y `Hex` reciben un argumento textual crudo, con longitud máxima de 128 caracteres observada; el resto de llamadas reciben expresiones separadas por `;`.

`If`, `And` y `Or` evalúan todos sus argumentos antes de decidir, sin cortocircuito. Los valores lógicos deben ser exactamente 0 o 1. Las operaciones de bits usan enteros con signo de 64 bits; `BitRight` trunca hacia cero (`BitRight(-1;1)=0`), como el original. La combinatoria trunca sus argumentos hacia cero y conserva las rarezas observadas (`CombinationsA(0;0)=0`, `Permutations(0)` inexistente, `VariationsA` admite `k>n`).

Los errores se exponen como `EvalError { kind, presentation, position, detail }`. `ErrorPresentation::Dialog` se reserva, dentro de lo observado, para el desbordamiento de `Exp`; las demás condiciones observadas son errores en línea. Los textos visibles definitivos no viven aquí: serán propios y localizados en una fase posterior.

## 4. Sesión y API

La API pública principal está en [`src/lib.rs`](../../crates/rhex-core/src/lib.rs):

- `evaluate` / `evaluate_text`: evaluación sin símbolos de usuario;
- `Session`: configuración, variables y funciones de usuario en memoria, con `define_variable`, `define_function`, `remove_*`, `evaluate` y `evaluate_text`;
- `format_value` y `Presentation`: presentación decimal/binaria/octal/hexadecimal y cifras automáticas o fijas;
- `builtin_functions`, `builtin_constants` y `builtin_constant_value`: catálogo de 41 funciones con aridad mínima/máxima y 8 constantes;
- `Extended`: valor de 80 bits con `parts`, comparación numérica, aritmética y conversiones exactas a `i64`/`u64` cuando procede.

`Session` no persiste nada: es la lógica pura que las fases posteriores podrán envolver con almacenamiento local. Validar nombres de usuario, colisiones, parámetros duplicados, fórmula inválida y recursión (límite de 64) es una política del motor documentada aquí; los detalles finos de la gestión de usuario siguen siendo GAP‑V1 en la especificación de UI.

## 5. Validación ejecutada

Comandos ejecutados en la raíz del workspace:

```powershell
cargo test --workspace
cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
```

Resultado:

- **657/657 expresiones del banco observado coinciden** en texto o en condición de error. Son 510 valores y 147 errores (146 en línea y 1 modal, `Exp(11357)`). La fila ORC‑0650, que describe la acción «insertar botón Insert», no es una expresión y el test la omite de forma explícita (1 fila omitida).
- **12 pruebas unitarias**, **8 pruebas de API y bordes**, **1 prueba de regresión del oráculo** y **1 doctest**: 22 pruebas, todas verdes.
- La suite completa también pasa en perfil `release`.
- `cargo clippy ... -D warnings` termina limpio.
- La regresión usa las definiciones de usuario observadas (`OracleAddOne(x)=x+1` y `oracle_x=2.5`) configuradas en la sesión de prueba; no lee archivos del original.

La prueba de regresión está en [`tests/oraculo.rs`](../../crates/rhex-core/tests/oraculo.rs); las de contrato y bordes, en [`tests/api.rs`](../../crates/rhex-core/tests/api.rs). El banco TSV se toma de la documentación versionada, que sigue siendo la única fuente de expectativas.

## 6. Cobertura frente a criterios de aceptación

| Criterio | Estado en Fase 1 | Evidencia |
|---|---|---|
| A1.1 Modelo Extended, rango y residuo | Cumplido en los casos observados | `Root(2)^2-2`, `10^4932/4933`, `Exp(11356/11357)`, pruebas de límites exactos |
| A1.2 Léxico | Cumplido en lo observado | Casos ORC de comas, puntos, agrupadores, espacios, nombres y errores léxicos |
| A1.3 Precedencia y asociatividad | Cumplido | Casos ORC‑0004…0098 y unitarias de parser |
| A1.4 Catálogo | Cumplido | 41 funciones, 8 constantes y casos de todas las familias |
| A1.5 Dominios y errores | Cumplido en lo observado | Casos de dominio, factorial, raíces, combinatoria y lógica |
| A1.6 Lógica estricta sin cortocircuito | Cumplido | `If(0;1/0;5)`, `And(0;1/0)`, etc. |
| A1.7 Combinatoria | Cumplido | Fronteras del banco, incluidas rarezas |
| A1.8 Bits | Cumplido en lo observado | Signed 64 bits, truncación de `BitRight`, cotas probadas |
| A1.9 Ángulos y trigonometría | Cumplido en lo observado | Grados/radianes/centesimales, redondeo interno a 8 decimales |
| A2.1 Formato automático y fijo 5/6 | Cumplido en lo observado | Todos los casos de formato/base del banco y unitarias |
| A2.2 Bases de salida | Cumplido en lo observado | Relleno, agrupación, signo, no enteros y límite práctico |
| A2.3 Errores en línea vs. modal | Cumplido para el banco | `ErrorPresentation`, `Exp(11357)` modal, resto en línea |

No se ha implementado ni probado nada de las fases de UI (ventana, memoria, historial, prompter, portapapeles, undo/redo, herramientas, ajustes). Los criterios A3–A8 quedan para sus fases; este documento no los declara cumplidos.

## 7. Huecos y decisiones de implementación sin contraste fino

Los huecos declarados en G0 siguen siendo huecos. No se han convertido en verdades por pasar los casos del banco. Las decisiones tomadas para poder cerrar el motor son:

- **Redondeo decimal y empates:** el formateador usa empate al par; el oráculo no midió empates decimales de forma exhaustiva (GAP‑F1). El rango 0–4 de `DigitCount` no está contrastado; la API admite cualquier `u8` fijo, pero solo 5 y 6 están validados.
- **Bases:** la regla implementada para binario/octal/hexadecimal es «entero exacto con magnitud menor que 10¹⁵», inferida de `999999999999999` frente a `1E15` y de `2^48` frente a `2^50`. La frontera exacta de octal y la longitud máxima de `Oct` no se barrieron (GAP‑F2); se aplica el máximo de 128 caracteres documentado en los textos de error.
- **Tangente:** se considera singular si el coseno cuantizado a 8 decimales es cero. Cubre 90°, 270° y sus equivalentes en otros modos, pero el umbral exacto del original no se ha barrido (GAP‑T1).
- **Trigonometría inversa e hiperbólicas:** se usan las instrucciones x87 y Extended; no hay barrido de precisión compuesta ni de límites de `SinH`/`CosH`/`TanH`. `TanH` devuelve ±1 para |x|>20 como salvaguarda numérica no contrastada.
- **Desbordamiento:** solo `Exp` produce el modal observado. Otros desbordamientos aritméticos y de funciones devuelven error en línea; no se ha medido si el original abre modal en todos ellos.
- **Subnormales:** se conservan al parsear y se muestran como 0 en automático, según los casos observados. No se ha validado la aritmética subnormal ni la pérdida gradual (GAP‑N1).
- **Bits:** se aceptan desplazamientos `BitLeft` 0…62 y `BitRight` 0…63; las cotas no observadas y los operandos extremos quedan como GAP‑B1. Los resultados que no caben en `i64` son error.
- **Nombres de usuario:** se exige empezar por letra ASCII, hasta 32 caracteres alfanuméricos o `_`, sin colisión con integrados y con parámetros únicos. Son reglas propias documentadas; validaciones finas del original (duplicados, colisiones entre variable y función, parámetros no usados) quedan como GAP‑V1.
- **Funciones de usuario:** se evalúan los argumentos antes de entrar en el cuerpo; los parámetros sombrean variables globales y el cuerpo puede leer variables globales. Es una semántica razonable de sesión, no una observación exhaustiva del original. No hay persistencia `.fun`/`.var` ni edición de autor/descripción: eso pertenece a la capa de gestión de Fase 3.
- **Evaluación de operandos:** se evalúan izquierda a derecha y todos los argumentos. En el banco solo se comprueba que hay error cuando una rama no elegida falla; no se observó el orden exacto de propagación entre varios errores.
- **Formato base en negativos:** se conserva el signo fuera del relleno (`-01`, `-0001`), como en los casos observados.
- **Marca y licencia:** siguen pendientes (P‑001/P‑002); este crate no elige ninguna.

## 8. Cómo probar y qué sigue

```powershell
cargo test --workspace
cargo test -p rhex-core --test oraculo -- --nocapture
cargo clippy --workspace --all-targets -- -D warnings
```

Para una prueba manual mínima sin interfaz, puede usarse un test o un ejemplo propio llamando a `evaluate_text`; no se ha añadido binario/CLI para no ampliar el alcance. El siguiente paso lógico, tras revisar este cierre, es la Fase 2 (UI iced) sobre `rhex-core`; **no se ha iniciado**.
