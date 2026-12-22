# Fase 5 — atajos documentados, mejora de grafía y prompter con usuarios

> **Nota de estado (21-12-2026):** D‑043 convirtió los atajos en globales de toda la ventana y añadió navegación de menús con Alt+flechas/Enter/Escape. El detalle está en [continuación de los puntos 1 y 2](continuacion-puntos-1-2.md).

> **Nota de estado (21-12-2026):** ficha histórica del tercer incremento. Los atajos posteriores, los menús y la advertencia de que hay capas que bloquean el editor están descritos en [`AGENTS.md`](../../AGENTS.md) y [`docs/pendientes.md`](../pendientes.md).

> **Nota de estado (21-12-2026, D‑047):** el prompter ya no analiza solo el token final: usa el identificador que rodea al cursor real, sustituye ese token, coloca el cursor tras el nombre confirmado y restaura texto y cursor al cancelar. Además admite filtrado por prefijo escribiendo con la lista abierta, Retroceso y estado «Sin coincidencias». Son decisiones propias; pruebas en `crates/rhex-app/tests/prompter.rs`. Detalle en [auditoría §7](../auditoria/estado-y-pendientes-2026-12-21.md).

**Fecha:** 19‑12‑2026. **Estado:** tercer incremento de Fase 5 ejecutado. Se implementaron los atajos documentados de la ayuda inglesa, el botón `abc→Abc` como corrección de grafía de nombres conocidos y la incorporación de funciones/variables de usuario al prompter. La ayuda `.chm` se extrajo temporalmente en `target/` solo para consultarla; los temporales se eliminaron. No se ejecutó el oráculo en este incremento.

## 1. Evidencia consultada

La ayuda inglesa, tema **Shortcuts** (`26.html` de la extracción), documenta en la ventana principal:

- `Ctrl+Q`: numeral system;
- `Ctrl+W`: measure of angle;
- `Shift+Ctrl++`: add result to the calculator memory;
- `Shift+Ctrl+-`: subtract result from the calculator memory;
- `Shift+Ctrl+C`: erase the calculator memory;
- `Shift+Ctrl+R`: insert the calculator memory into math expression;
- `Shift+Ctrl+Tab`: change calculator 1–3 (recorrido inverso al de `Ctrl+Tab`);
- `Ctrl+I`: revise math expression;
- `Ctrl+0`: write `000` to a math expression;
- `Ctrl+Z` undo y `Shift+Ctrl+Z` redo; `Space` open prompter.

El tema 1 describe el botón 19 como «correction of math expression - letter size»; el archivo de idioma inglés le asigna la pista «Improve the math expression» y el menú Edit la acción «Improve the math expression». La etiqueta visible del botón es `abc→Abc`. Se interpreta, de forma coherente con esa etiqueta, como **llevar los nombres reconocidos a su grafía canónica** (no como cambiar el tamaño de fuente). Es una decisión GAP‑P1 pendiente de contraste directo con el original.

No hay evidencia visual del texto exacto que devuelve el original para casos no reconocidos, ni del orden de ciclos de `Ctrl+Q`/`Ctrl+W`, ni de cómo aparecen las entradas de usuario en el prompter. Son huecos que se resuelven con las reglas propias documentadas abajo.

## 2. Corrección de grafía `abc→Abc` / Ctrl+I

Botón `abc→Abc` de la fila de historial y `Ctrl+I` ejecutan `Message::ImproveExpression`:

- Recorre la expresión y toma identificadores ASCII `[A-Za-z_][A-Za-z0-9_]*`.
- Si el identificador coincide sin distinguir mayúsculas con una función o constante integrada, se sustituye por el nombre canónico con su grafía original (`sin`→`Sin`, `pi`→`Pi`, `root`→`Root`).
- Si coincide con una función o variable de usuario, se usa el nombre tal como lo guardó el usuario (`zztest123`→`ZzTest123`, `ZZ_VAR_PRUEBA`→`zz_var_prueba`).
- Los identificadores desconocidos, números, operadores, paréntesis y espacios se conservan exactamente; la comparación de nombres es ASCII sin distinguir mayúsculas.
- Si nada cambia, la operación es una nula. Si cambia, es una única edición sobre la pila de deshacer de la calculadora activa y recalcula el resultado.
- Ejemplo: `2+sin(30)+pi+ZZTEST123(1)+zz_var_prueba` → `2+Sin(30)+Pi+ZzTest123(1)+zz_var_prueba`; `sin(30)+FOO` → `Sin(30)+FOO` (FOO sigue siendo nombre desconocido).

Es la interpretación documentada como propia; el original podría incluir otras normalizaciones (espacios, paréntesis) no verificadas.

## 3. Atajos enlazados

El mapeo se añadió a `editor_key_binding` cuando el editor está enfocado. Las pruebas unitarias del manejador comprueban cada mapeo. Los atajos existentes siguen:

- `Ctrl+Q`: cicla el sistema numérico de salida de la calculadora activa: `dec → hex → bin → oct → dec`. **Orden elegido propio** (GAP): el original no lo midió; se usó el orden visual de las pastillas `bin`, `oct`, `dec`, `hex`.
- `Ctrl+W`: cicla `deg → rad → grad → deg`; reevalúa la expresión. Orden natural de las pastillas visibles.
- `Shift+Ctrl++`: M+ (suma el resultado actual a memoria; modificadores Ctrl y Shift; se acepta `+` o `=` con Shift para teclados donde Ctrl+Shift+= produce `+`).
- `Shift+Ctrl+-`: M− (se acepta `-` o `_` con Shift).
- `Shift+Ctrl+C`: MC, pone memoria a cero.
- `Shift+Ctrl+R`: MR, inserta el literal de memoria en el cursor.
- `Shift+Ctrl+Tab`: calculadora anterior; `Ctrl+Tab` siguiente.
- `Ctrl+0`: inserta `000` en el cursor.
- `Ctrl+I`: ejecuta la mejora de grafía descrita arriba.
- Se conservan `Ctrl+Z`, `Ctrl+Y`, `Ctrl+Shift+Z`, `Ctrl+H`, `Ctrl+Insert`, `Ctrl+Del`, `Ctrl+Enter`, `Ctrl+1…5`, `Ctrl+Tab` y `F2`/`F3`/`F8` en el editor.

**Límite:** los atajos se atienden cuando el editor tiene foco, igual que los que ya existían; el original los describe para la ventana principal completa. Hacerlos globales a cualquier foco queda pendiente junto con la prueba manual real, porque la entrada sintética de CUA no llega a winit. F2 de la columna de números sí es global mientras esa columna está abierta (ya implementado).

## 4. Prompter con funciones y variables de usuario

`catalog::prompter_entries(&UserData)` parte de las 49 entradas integradas y añade:

- cada función de usuario, tipo `UserFunction`, etiqueta «función», texto negro, nombre canónico y ayuda `Nombre(param; param…)` (p. ej. `ZzTest123(x)`); no añade paréntesis al insertar;
- cada variable de usuario, tipo `UserVariable`, etiqueta «variable», texto verde, `Nombre = valor` (p. ej. `zz_var_prueba = 2.5`); al insertar escribe el nombre.

La lista completa se ordena alfabéticamente entre integradas y de usuario, sin distinguir mayúsculas. El flujo existente se reutiliza para todos los tipos: el token final alfanumérico se autocompleta con la primera coincidencia, las flechas mueven la selección, Enter o doble clic insertan reemplazando el token, Escape restaura lo tecleado y un clic solo selecciona. Si una función de usuario coincide por prefijo con una entrada integrada, decide el orden alfabético de la lista, igual que con las integradas.

Captura propia: [prompter con `2+zztest` autocompletando `ZzTest123`, variable de usuario en verde y ayuda `ZzTest123(x)`](../fase2/capturas/ventana-prompter-usuarios.png).

**GAP‑P1:** no se observó en el original el aspecto, etiqueta, color, filtrado ni inserción de variables/funciones de usuario en el prompter. Esta ampliación aplica los flujos verificados de funciones/constantes integradas y queda documentada como decisión propia.

## 5. Pruebas y validación

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
cargo test --workspace --release --offline
cargo build -p rhex-app --offline
```

- **82 pruebas verdes**: 32 del núcleo y 50 de la aplicación.
- Nuevas:
  - 2 unitarias en `app.rs` para el mapeo de teclas (`Ctrl+Q/W/I/0`, `Ctrl+Shift++/-/C/R/Z/Tab`, `Ctrl+Z/Tab`);
  - 3 de integración en [`tests/shortcuts_prompter.rs`](../../crates/rhex-app/tests/shortcuts_prompter.rs): corrección de grafía con función/variable de usuario y deshacer, ciclos de base/ángulo/calculadora, prompter con función y variable de usuario, autocompletado, confirmación y cancelación;
  - 1 unitaria en `catalog.rs`: 51 entradas con dos definiciones de usuario, orden alfabético, tipos y textos.
- La regresión de expresiones sigue **657/657**, unidades **310/310 cadenas** y columna con sus casos obligatorios.
- La utilidad temporal de captura se eliminó, el binario principal se reconstruyó y la extracción de la ayuda se retiró de `target/`.

## 6. Pendientes

- Prueba manual real de atajos y escritura; la entrada sintética CUA sigue sin llegar a iced/winit.
- Confirmar contra el original la transformación exacta de `abc→Abc`, el orden de ciclos de Ctrl+Q/W y el aspecto del prompter con usuarios.
- F1, Ctrl+~, F9, Ctrl+T y Esc se enlazaron en el cuarto incremento de Fase 5 (`docs/fase5/formato-y-ventana.md`); `F7` divisas queda fuera de alcance.
- Menús restantes (Archivo, Edición, Ayuda), pestañas de idioma/teclado y opciones de sistema no verificadas.
