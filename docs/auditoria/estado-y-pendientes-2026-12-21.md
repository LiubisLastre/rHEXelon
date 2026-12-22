# Auditoría de estado y pendientes — 21‑12‑2026

Revisión solicitada: analizar el proyecto, comprobar que lo implementado pasa las pruebas y es correcto, y elaborar la lista de lo que falta por implementar.

**Método.** Lectura del traspaso (`docs/pendientes.md`), el plan, las decisiones, los criterios G0 y las fichas de Fase 5; inspección del código de `rhex-core`, `rhex-app` y `rhex-platform`; ejecución de la batería automática en debug y release; y dos sondas temporales para contrastar casos no cubiertos (se retiraron al terminar, sin dejar código ni binarios de sonda). No se ejecutó el oráculo ni se repitieron las pruebas manuales del usuario: esas actas se toman como evidencia declarada. No se modificó código de producto.

## 1. Verificación ejecutada

| Comprobación | Resultado |
|---|---|
| `cargo fmt --all -- --check` | Limpio |
| `cargo clippy --workspace --all-targets --offline -- -D warnings` | Limpio |
| `cargo test --workspace --offline` | **138 superadas, 0 fallidas, 0 ignoradas** |
| `cargo test --workspace --release --offline` | **138 superadas, 0 fallidas, 0 ignoradas** |
| `cargo build -p rhex-app --offline` y `--release` | Correctos |
| Regresiones del núcleo | 657/657 expresiones y 310/310 cadenas de unidades |

Desglose real de las 138: **90 app**, **11 plataforma**, **37 núcleo** (36 pruebas unitarias/de integración + 1 doctest). Varias fichas y `AGENTS.md` dicen «38 núcleo»; la suma correcta es 37 y el total coincide. Conviene corregir el desglose documental.

**Límite de la evidencia.** Las pruebas de app son de estado: llaman a `App::update` y comprueban el resultado, pero no arrancan el bucle gráfico ni simulan clics/teclado reales. La interacción con ratón, teclado, bandeja, bordes, instancia única y pistas se apoya en las confirmaciones manuales del usuario del 21‑12‑2026 registradas en `docs/fase5/continuacion-puntos-1-2.md`. Las pruebas Win32 de plataforma se ejecutaron en este entorno; otros DPI, monitores múltiples y el reinicio de Explorer no están cubiertos automáticamente.

## 2. Defectos reales detectados fuera de la suite

### D‑A1 (alta) · Desbordamiento de pila con expresiones anidadas o largas

El analizador es un descendente recursivo y el evaluador también recorre el árbol recursivamente. La prueba de robustez existente (`crates/rhex-core/tests/robustness.rs`) solo genera entradas aleatorias de hasta 32 caracteres, así que no cubre este caso.

Evidencia con una sonda temporal sobre `rhex_core::evaluate_text` (Windows x64, proceso hijo):

| Entrada | Debug | Release |
|---|---|---|
| `(` repetido 1000 veces + `1` + `)` 1000 veces | caída de pila (0xC00000FD) | caída de pila |
| `1+1+…+1` con 5000 sumandos | caída de pila | caída de pila |
| `Abs(Abs(…1…))` anidado 1000 veces | caída de pila | caída de pila |

Un `panic` no se puede capturar: es un aborto del proceso. En la app, pegar una expresión así en el editor o en una fila de la columna termina la aplicación completa. **Debe corregirse antes de release**: límite de profundidad de anidamiento/ancho de expresión en el parser (o evaluación iterativa), error en línea controlado, y pruebas de regresión con entradas profundas y cadenas largas. No basta con ampliar la prueba aleatoria actual.

### D‑A2 (media) · El prompter ignora la posición del cursor dentro de la expresión

`App::open_prompter` busca el token parcial únicamente al final de la cadena (`token_end = original.len()`), y `replace_expression`/`set_content` reconstruyen el editor moviendo el cursor a `Motion::DocumentEnd`. La evidencia del oráculo solo observó el cursor al final (A3.7 dice «Insertar respeta el cursor y conserva prefijo»).

Sonda de estado (retirada): parte de `2+Si+3`, mueve el cursor dos posiciones a la izquierda (queda tras `Si`), abre el prompter y confirma la primera fila. Resultado actual: **`2+Si+Abs`** —sustituye el `3` final— en lugar de insertar en el cursor (`2+Si+Abs+3`) o de usar el token `Si`. Además, cancelar el prompter, deshacer/rehacer y llevar resultado recolocan el cursor al final, no donde estaba. Hay que corregir la tokenización y la restauración del cursor, o acotar expresamente la aceptación al cursor al final; contrastar con el original el comportamiento con cursor intermedio.

### D‑A3 (baja) · Botón «Ayuda» ausente en los gestores de usuario

La evidencia del original (`docs/oraculo/gestion-usuario-resultados.md`) muestra botón **Help** en *Functions and constants* y en *Variables of user*. En `view.rs` los botones Ayuda existen en Unidades, Columna y Program settings, pero no en los dos gestores de usuario. Si se mantiene la fidelidad de flujos, faltan esos dos botones y sus temas de ayuda propios (no copiar los textos originales).

### D‑A4 (documental) · Desglose de pruebas y matriz G0 desactualizados

- Donde dice «38 núcleo, 11 plataforma, 90 app» debe decir **37 núcleo** (36 + 1 doctest), 11 y 90; el total de 138 es correcto.
- `docs/g0/criterios-aceptacion.md` todavía afirma que A3–A8 están pendientes de sus fases; es una foto de G0, pero puede confundir como estado actual. Lo mismo ocurre con encabezados históricos de `AGENTS.md`; la parte final sí recoge el estado vigente.

## 3. Lo que falta por implementar (en alcance)

Ordenado por prioridad práctica. Los códigos GAP son los de `docs/g0/criterios-aceptacion.md`.

### Prioridad 1 — cerrar lo que impide considerar correcta la base actual

1. **Protección frente a expresiones patológicas (D‑A1).** Límite/iteración en parser y evaluador, error controlado, pruebas de anidamiento y cadenas largas (núcleo y fila de columna).
2. **Prompter consciente del cursor (D‑A2).** Token en la posición del cursor, sustitución solo de ese token, restauración de texto y cursor al cancelar; pruebas de estado con cursor intermedio.
3. **Decidir y ejecutar P‑002 (idiomas del primer release).** Hoy la pestaña Idioma es solo informativa y toda la interfaz está en español. Si se aprueba más de un idioma: catálogo propio de textos, selector, persistencia y reinicio o cambio en caliente; sin copiar `.lng` del original.
4. **Completar la ayuda propia de los gestores de usuario (D‑A3)** y valorar una ayuda local de producto más amplia: hoy solo hay cuatro temas contextuales (atajos, unidades, columna, ajustes), no el índice completo de la ayuda original (D‑002 impide copiarla; habría que redactarla propia).

### Prioridad 2 — fidelidad funcional pendiente de implementar

5. **Teclado: arrastrar una tecla asignada entre dos posiciones.** Implementado inventario→tecla, elegir→pulsar y seleccionar→pulsar; no existe arrastre desde la vista previa a otro botón, aunque la ayuda original habla de arrastrar «entre dos botones» (GAP‑S4). Falta decidir si el inventario debe incluir funciones/variables de usuario (no observado).
6. **Prompter: filtrar al teclear y comportamiento sin coincidencias.** La lista no admite escritura para filtrar; las entradas de usuario y sus etiquetas son decisión propia (GAP‑P1). Falta contraste con el original y, si procede, implementación.
7. **Columna de números: persistencia y casos límite (GAP‑K1).** Filas, operador por omisión y ángulo no se guardan al cerrar/reiniciar; el original tiene indicios de `numbers.dat`. Faltan además contraste de máximo de filas, otros errores y filas vacías intercaladas. No inventar persistencia hasta observar el original.
8. **Guardado de configuración: momento exacto de «recordar fórmula» (GAP‑S1).** La app guarda la sesión al cambiar el texto; el original solo se vio persistir tras Enter en una prueba. Contrastar si el momento y el alcance (tres calculadoras) son equivalentes.
9. **Validaciones de funciones/variables de usuario (GAP‑V1).** Reglas propias ya implementadas y probadas (nombre, parámetros, colisiones, descripción ≤255, límite de 1000); falta contrastar con el original y decidir dependencias al borrar/renombrar. Import/Export local no existe en el original observado: no implementarlo salvo nueva decisión (GAP‑V2).

### Prioridad 3 — arquitectura y producto

10. **Decidir si Unidades, Columna, Ajustes, Historial, etc. deben ser ventanas nativas independientes** en vez de capas dentro de la ventana principal (hoy son capas iced). Es una decisión de arquitectura/fidelidad pendiente.
11. **Marca y distribución (P‑001):** nombre definitivo, licencia propia (el manifiesto usa `LicenseRef-Proprietary` y no hay archivo `LICENSE`), icono de aplicación y de bandeja propio (hoy `IDI_APPLICATION`), instalador o portable, versión y avisos.
12. **Acabado:** accesibilidad, rendimiento (cada edición reconstruye la sesión —compilando todas las funciones de usuario— para recalcular la calculadora activa y persiste los cuatro archivos; con 1000 funciones puede notarse), CI (no hay `.github/workflows`), pruebas de UI/regresión visual y verificación en DPI distintos de 96 % y con varios monitores.
13. **Valorar un icono de bandeja ante reinicio de Explorer** (re-registro de `TaskbarCreated`) y el doble clic frente al clic simple; hoy no hay constancia de que el original difiera.

## 4. Cola de contraste con el original (no implementar a ciegas)

Estos huecos no son necesariamente código que falte, pero sí afirmaciones de fidelidad sin cerrar:

- **Núcleo y formato:** GAP‑N1 (redondeo fino, empates, subnormales, mínimos/máximos exactos), GAP‑L1 (caracteres no ASCII), GAP‑B1 (cotas de todas las operaciones de bits), GAP‑T1 (inversas y composiciones trigonométricas), GAP‑F1 (decimales fijos 0–4 y empates), GAP‑F2 (fronteras de bin/oct/hex).
- **Edición:** GAP‑C1 (selección parcial, pegar multilínea/vacío/desde otra app), GAP‑U1 (agrupación de undo con pegado/selección y Ctrl+Z real), GAP‑H1 (límites del historial y borrado), GAP‑M1 (resta en extremo negativo, overflow previo de expresión).
- **Ajustes y sistema:** GAP‑S2/S4/S5 (efectos de casillas, reinicio de conjuntos y arrastre entre botones, pistas propias frente al mecanismo original), «Mostrar pistas» del original no estaba determinado (se sustituyó por tooltips propios), comportamiento en checo.
- **Unidades y columna:** GAP‑U2 (entradas vacías/no numéricas, redondeo fino de factores), GAP‑K1 (persistencia y límites de la columna).
- **Textos y aspecto:** los textos de interfaz, tooltips, About y ayuda son propios; no hubo comparación píxel a píxel con las capturas originales ni pruebas de hover/arrastre reales dentro de esta auditoría (las actas manuales del usuario sí las cubren para D‑040 a D‑046).

## 5. Fuera de alcance (no contar como pendiente)

- **Chart 2D** (D‑008): no accesible en el menú real 6.07; excluido.
- **Conversor de divisas, publicar/descargar funciones, comprobación de versión, correo de errores, páginas del autor, proxy/red y publicidad** (D‑004): offline primero; no implementar sin decisión nueva.
- **Biblioteca de fórmulas matemáticas/físicas** (D‑005): no confirmada como módulo independiente.

## 6. Recomendación de orden

1. Corregir D‑A1 (caída por anidamiento) y D‑A2 (cursor del prompter) y añadir sus pruebas; repetir la batería.
2. Tomar las decisiones de producto que bloquean el release: P‑002 (idiomas), P‑001 (marca/licencia/icono) y ventanas nativas independientes.
3. Cerrar la cola de contraste de mayor impacto (guardado de fórmula, prompter, columna, validaciones de usuario, redondeo fino) antes de prometer fidelidad exacta.
4. Completar acabado: ayuda propia, instalador/portable, CI, accesibilidad y rendimiento.

**Conclusión:** la implementación local existente está en verde en toda la suite automática (138/138 en debug y release) y las regresiones contra el oráculo pasan. No obstante, **no puede afirmarse que «todo lo implementado es correcto»**: hay al menos un defecto de robustez que aborta el proceso y una limitación funcional del prompter fuera de la suite. Corregidos ambos y cerradas las decisiones de producto, la lista anterior marca el camino restante.

## 7. Correcciones aplicadas tras la auditoría · 21‑12‑2026

Estado vigente después de estas correcciones y de D‑048: **151 pruebas verdes en debug y release** (40 núcleo incluyendo 1 doctest, 11 plataforma y 100 app), Clippy `-D warnings` limpio y formato limpio. Las regresiones del oráculo siguen en 657/657 expresiones y 310/310 cadenas de unidades.

- **D‑A1 resuelto — límites de complejidad.** `parser.rs` cuenta nodos del árbol (máximo 512) y anidamiento de paréntesis/llamadas (máximo 64); `engine.rs` añade un límite de pila de evaluación (512) que cubre también funciones de usuario anidadas. Al superarlos se devuelve `ErrorKind::RecursionLimit` en línea; la interfaz lo muestra como «La expresión es demasiado compleja». Pruebas nuevas en `crates/rhex-core/tests/robustness.rs`: 1000 paréntesis, 1000 `Abs` anidados y 5000 sumandos o productos se rechazan sin caída; una función recursiva con cuerpo de 100 sumandos se corta sin agotar la pila; 120 sumandos y 60 paréntesis siguen funcionando. La columna de números usa el mismo evaluador, por lo que queda cubierta.
- **D‑A2 resuelto — prompter y cursor.** `open_prompter` obtiene la posición real del editor iced, identifica el identificador que rodea al cursor (no solo el final), y la vista previa, confirmación y cancelación reconstruyen el editor con el cursor después del nombre elegido o en la posición original. Con `2+Si+3` y el cursor tras `Si`, abrir el prompter propone `2+Sign+3`; confirmar otra fila sustituye el token completo (`2+Sin+3`) y escribir a continuación inserta justo después del nombre. Al cancelar se restaura `2+Si+3` y la posición original. La semántica implementada es sustituir el identificador bajo el cursor (la corrección de la expectativa inicial «insertar sin reemplazar» es la misma que ya se observaba al final de la expresión). Pruebas nuevas en `crates/rhex-app/tests/prompter.rs`.
- **D‑A3 resuelto — ayuda en gestores.** Nuevos temas `HelpTopic::Functions` y `HelpTopic::Variables`, con botón «Ayuda» en la cabecera de cada gestor. La ayuda se superpone sin cerrar el gestor y, al cerrarla, el formulario sigue operativo. Pruebas nuevas en `crates/rhex-app/tests/manager_help.rs`; la ayuda de ajustes y la lista de atajos se actualizaron.
- **Filtrado del prompter (GAP‑P1, decisión propia).** Con el prompter abierto se puede escribir para filtrar por prefijo del nombre (sin distinguir mayúsculas); Retroceso borra el último carácter del filtro. La expresión muestra como vista previa la primera coincidencia; con el filtro vacío se vuelve a la preselección inicial; sin coincidencias se muestra «Sin coincidencias», la expresión original queda intacta y Enter solo cierra sin insertar. Pruebas nuevas en `prompter.rs`, incluidas las teclas reales a través de `Message::KeyPressed`.
- **Arrastre entre teclas (GAP‑S4).** En la pestaña Teclado, pulsar sobre una tecla asignada arma su arrastre sin interferir con «elegir elemento y pulsar»; soltar sobre otra posición intercambia ambas teclas (si el destino está vacío, mueve la tecla). Soltar sobre la misma posición no cambia nada. Prueba nueva en `crates/rhex-app/tests/keyboards.rs`.
- **D‑A4 resuelto — documentación.** El desglose de D‑047 era 40 núcleo (39 pruebas + 1 doctest), 11 plataforma y 97 app = 148; con las tres pruebas de D‑048 el vigente es 40 + 11 + 100 = 151. Las fichas y `AGENTS.md` se actualizan con estos datos.
- **D‑048 — persistencia propia de la columna (GAP‑K1, decisión propia).** Se añade `PersistedColumn` en `storage.rs` con formato `rhex-columna=1` en `%APPDATA%\rhex-app\columna.txt` (máximo 10 000 filas; filas en hexadecimal UTF‑8; operador y ángulo validados). `App` conserva la última instantánea al cerrar la columna (también al abrir otra capa), restaura filas/operador/ángulo al abrirla, deja un campo vacío al final y guarda cualquier cambio; la carga de `run` avisa y aparta archivos ilegibles como los demás almacenes. La ayuda de la columna y la de ajustes ya no dicen que no se guarda. Pruebas nuevas en `crates/rhex-app/tests/column_persistence.rs` (3). El contenido exacto que guarda el `numbers.dat` original sigue sin observarse; el formato y el momento de guardado son decisión propia.

**Sigue pendiente tras esta tanda (no se implementó por requerir decisión o contraste con el original):**

- P‑001 (marca, licencia, icono propio, instalador/portable), P‑002 (idiomas del primer release) y la decisión de ventanas nativas independientes.
- Columna de números: el formato propio ya existe; falta contrastar con el original el contenido exacto de `numbers.dat` y los límites finos (GAP‑K1 residual).
- Momento exacto de «recordar fórmula» (GAP‑S1), validaciones finas de usuarios (GAP‑V1), redondeo fino y demás GAP de la sección 4.
- Ayuda de producto completa más allá de los temas propios actuales, accesibilidad, CI, rendimiento y verificación en otros DPI/monitores.
- Fuera de alcance: Chart 2D, divisas, publicación/descarga, versión, correo, páginas del autor, proxy/red y biblioteca de fórmulas.
