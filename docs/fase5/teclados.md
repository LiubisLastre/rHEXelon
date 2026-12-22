# Fase 5 — configuración de teclados

> **Nota de estado (21-12-2026):** D‑042 añadió el formato v2 con conjunto activo persistido y arrastre literal del inventario a una posición. **El usuario confirmó manualmente el arrastre y la persistencia el 21-12-2026.** El estado vigente está en [continuación de los puntos 1 y 2](continuacion-puntos-1-2.md).

> **Nota de estado (21-12-2026, D‑047):** la vista previa admite arrastrar una tecla asignada a otra posición: las intercambia (o la mueve si el destino está vacío). Se conserva elegir elemento → pulsar y el flujo del inventario. Tiene prueba de estado; falta prueba manual real. Detalle en [auditoría §7](../auditoria/estado-y-pendientes-2026-12-21.md).

> **Nota de estado (22-12-2026, D‑067):** el arrastre de la pestaña Teclado muestra ya una ficha flotante que sigue al puntero y cambia el cursor a agarre durante el gesto; el resto de flujos no cambia. **D‑068:** pulsar una fila del inventario conserva el desplazamiento de la lista (la pila de capas se monta siempre). Detalle en [arrastre visual en la configuración de teclado](arrastre-visual-teclado.md).

**Fecha:** 19‑12‑2026. **Estado:** sexto incremento de Fase 5 ejecutado. La pestaña **Teclado** de Program settings permite personalizar los cinco conjuntos, vaciar posiciones, restablecer los valores por omisión y persistir en un archivo propio. La interacción original de este incremento era seleccionar elemento + pulsar posición; después D‑042/D‑047 añadieron el arrastre y D‑067 su feedback visual. No se ejecutó el oráculo en este incremento.

## 1. Evidencia aplicada

- [ajustes-resultados.md](../oraculo/ajustes-resultados.md): el original muestra cinco conjuntos numerados, un inventario de operadores/funciones y el botón **Default settings of all sets**. El usuario verificó manualmente que arrastrar un elemento a un botón y pulsar Save cambia la etiqueta y la tecla funciona con la acción nueva. La correspondencia de los conjuntos 1–3 y los huecos 4–5 ya se había medido en [ventana-principal.md](../fase2/ventana-principal.md).
- El `keyboard.ini` real actual conserva la personalización manual del usuario; este incremento **no lo lee, no lo modifica y no lo usa como formato**. Nuestro formato propio vive en `%APPDATA%\rhex-app\teclados.txt`.
- Evidencia no cerrada: arrastre literal, arrastrar entre botones, códigos internos originales, máximo de filas/elementos variables de usuario en el inventario. Se documentan como GAP‑S4.

## 2. Modelo y persistencia

- `keyboard::KeySlot` contiene las 56 acciones asignables observadas (operadores, funciones y constantes del catálogo de teclas): `ALL_KEY_SLOTS`, `inventory_label()` con nombres completos para el inventario (p. ej. `Combinations`/`CombinationsA`) y `code()` estable propio (`Add`, `Abs`, …), con `key_slot_from_code`.
- `App.keyboards: [KeyboardSet; 5]` sustituye a los conjuntos estáticos para la botonera. `KeypadSlot` y la vista usan el conjunto activo de `App.keyboards`; la tecla C sigue fija fuera de las 24 posiciones. Los conjuntos 4 y 5 se pueden rellenar desde la interfaz; las posiciones vacías no insertan nada.
- **Archivo propio `rhex-teclados=1` en `%APPDATA%\rhex-app\teclados.txt`**:
  - 120 líneas `set.N.slot.M=Código` (N 1–5, M 0–23) o `-` para hueco vacío;
  - lectura estricta: cabecera, todas las posiciones presentes, sin duplicados, conjunto/posición en rango y códigos conocidos; cualquier fallo rechaza el archivo;
  - escritura mediante `.tmp` y reemplazo; archivo ausente = conjuntos observados por omisión;
  - `run` carga el archivo antes de restaurar la sesión; tras cada interacción se guarda si hay ruta propia configurada.
- **Borrador:** abrir Program settings copia los teclados activos. Cambiar conjunto, asignar, vaciar o restablecer modifica solo el borrador hasta pulsar **Guardar** o **Aceptar**. **Cancelar** descarta los cambios no guardados (incluidos los de teclado). Guardar aplica y persiste sin cerrar; Aceptar aplica y cierra. La casilla y el teclado comparten el estado «Cambios guardados.».

## 3. Interfaz

- **Program settings → pestaña Teclado** activa; General y Teclado son pestañas pulsables, mientras Idioma/Publicación/Conexión siguen deshabilitadas. La pestaña ocupa una capa de 448×360.
- **Inventario izquierdo:** lista desplazable de las 56 acciones con sus nombres completos; la seleccionada se resalta en azul.
- **Derecha:** selector de conjunto `1 2 3 4 5` (amarillo el activo); vista previa con C fija y las 24 posiciones en la misma disposición que la botonera principal. La posición seleccionada se resalta en amarillo y cada tecla muestra el texto que mostrará la botonera; las posiciones vacías se ven vacías.
- **Flujo de asignación:** pulsa un elemento del inventario y después una posición de la vista previa. El elemento pasa a esa posición, se limpia la selección del inventario y se muestra la instrucción con el elemento elegido. Si se pulsa una posición sin elemento seleccionado, solo se selecciona; **Vaciar posición** borra la posición seleccionada. **Restablecer todos** devuelve los cinco conjuntos a los observados y vuelve al conjunto 1.
- **C negra fija** no es asignable; las posiciones vacías aparecen sin texto y no ejecutan acción. Los textos visibles son propios en español; los nombres de acciones son los del catálogo de teclas.

Captura propia: [pestaña Teclado con Abs asignada a Exp y Euler seleccionada en el inventario](../fase2/capturas/ventana-ajustes-teclados.png).

La primera captura mostró la instrucción «Pulsa una posición para asignar …» recortada; se acortó el texto y se recapturó. La utilidad temporal se eliminó y el binario principal se reconstruyó.

## 4. Pruebas y validación

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
cargo test --workspace --release --offline
cargo build -p rhex-app --offline
```

- **93 pruebas verdes**: 32 del núcleo y 61 de la aplicación.
- Nueva unitaria en `keyboard.rs`: inventario de 56 acciones, códigos reversibles, ida y vuelta de los cinco conjuntos con posiciones personalizadas, archivos recortados/desconocidos inválidos.
- Nuevas en [`tests/keyboards.rs`](../../crates/rhex-app/tests/keyboards.rs):
  - borrador no aplicado hasta Guardar, Cancelar descarta, Guardar aplica y persiste sin cerrar; tecla modificada Abs en la posición de Exp inserta `Abs(`; LogN intacto;
  - cambiar al conjunto 4, asignar Euler, Aceptar, seleccionar conjunto 4 e insertar `Euler`; vaciar posición; Restablecer todos devuelve los conjuntos por omisión;
  - persistencia temporal, carga, restauración, uso de la tecla personalizada y expresión `Abs(2)+Exp(0)` = 3.
- Regresiones intactas: 657/657 expresiones, 310/310 cadenas de unidades, columna, ajustes, atajos y menús.

## 5. Límites y pendientes

- **Sin arrastre literal:** la interacción es seleccionar-elemento/pulsar-posición. El arrastre VCL real del usuario y arrastrar entre botones no se reproducen ni se simulan; GAP‑S4.
- No hay reordenación directa por arrastre, copiar entre conjuntos, atajos de teclado para la pantalla de configuración ni descripción/ayuda de cada acción en el inventario.
- El inventario contiene las 56 acciones integradas de teclas; no se observó si el original permite asignar funciones/variables de usuario o elementos adicionales. No se añaden.
- Los códigos `aNN` del `keyboard.ini` original no se descifran ni se usan; el archivo propio es independiente. La configuración real del usuario no se tocó.
- El estado del conjunto activo (`keyboard_set`) sigue sin persistirse; solo los conjuntos personalizados se guardan. La prueba manual real del clic y la pestaña sigue pendiente por la limitación de entrada sintética de CUA.
