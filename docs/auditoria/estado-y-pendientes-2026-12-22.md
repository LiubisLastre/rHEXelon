# Auditoría de estado y pendientes — 22‑12‑2026

Revisión solicitada: analizar el proyecto, comprobar que lo implementado pasa las pruebas y es correcto, y elaborar la lista de lo que falta por implementar.

**Método.** Lectura del traspaso, el plan, las decisiones, la matriz G0, las fichas de Fase 5 y el historial de la ayuda inglesa; inspección de `rhex-core`, `rhex-app` y `rhex-platform`; ejecución de la batería automática en debug y release; y sondas temporales de estado sobre casos no cubiertos por la suite. Las sondas se retiraron al terminar. No se modificó código de producto, no se ejecutó el oráculo ni se repitieron las pruebas manuales del usuario. Se extrajo temporalmente la ayuda local solo para lectura y se eliminó la extracción.

## 1. Verificación automatizada ejecutada

| Comprobación | Resultado |
|---|---|
| `cargo fmt --all -- --check` | Limpio |
| `cargo clippy --workspace --all-targets --offline -- -D warnings` | Limpio |
| `cargo test --workspace --offline` | **172 superadas, 0 fallidas, 0 ignoradas** |
| `cargo test --workspace --release --offline` | **172 superadas, 0 fallidas, 0 ignoradas** |
| `cargo build -p rhex-app --offline` | Correcto |
| `cargo build -p rhex-app --release --offline` | Correcto |
| Regresiones del núcleo incluidas en la suite | 657/657 expresiones y 310/310 cadenas de unidades |

Desglose de las 172: **40 de `rhex-core`** (39 pruebas unitarias/de integración + 1 doctest), **16 de `rhex-platform`** (14 unitarias + 2 de integración Win32) y **116 de `rhex-app`** (26 unitarias + 90 de integración). La suma y el estado esperado del traspaso coinciden.

**Alcance de esta evidencia.** Las pruebas de la app siguen siendo de estado: llaman a `App::update` o a funciones puras y no arrancan el bucle gráfico ni inyectan ratón/teclado reales. Las confirmaciones manuales del usuario del 21‑12‑2026 cubren D‑040 a D‑046; las interacciones añadidas en D‑047 a D‑056 no tienen aún confirmación manual registrada. Las pruebas Win32 se ejecutaron en este entorno; otros DPI, monitores múltiples y el reinicio de Explorer no están cubiertos.

## 2. Defectos reproducibles fuera de la suite

Estos hallazgos contradicen el estado declarado o la propia ayuda de la aplicación. Deben corregirse antes de afirmar que «todo lo implementado es correcto». Las cifras marcadas como «sonda» se obtuvieron con pruebas temporales de estado, ya retiradas.

### A‑01 (media) · La columna admite más de 10 000 filas y luego falla al guardar

- **Dónde:** `crates/rhex-app/src/app.rs`, `commit_column_edit` y rama `Message::ColumnInsertBelow`; `crates/rhex-app/src/storage.rs`, `MAX_COLUMN_ROWS`, `PersistedColumn::decode` y `save_column`.
- **Contradicción:** la ficha de la columna y la ayuda visible dicen que el máximo es de 10 000 filas. El lector y el escritor lo hacen cumplir, pero la interfaz no: confirmar una fila nueva siempre hace `push` y «+ Fila» siempre hace `insert`.
- **Reproducción con mensajes públicos:** tras confirmar 10 000 filas, una nueva confirmación deja **10 001** y pulsar «+ Fila» deja **10 002**. `App::persist_column` devuelve entonces `StorageError { detail: "columna demasiado grande" }`. Como la app persiste tras cada cambio, el fallo se convierte en un modal de guardado que se repite al seguir editando; la columna en memoria sigue creciendo sin tope.
- **Corrección necesaria:** rechazar o no aplicar la creación/inserción al alcanzar el máximo, mostrar un aviso claro y añadir pruebas de los dos caminos (confirmar fila nueva e insertar debajo). El borrado y la edición de filas existentes deben seguir funcionando en el límite.

### A‑02 (baja) · F1 no cierra la ayuda y F8 no cierra el conversor, aunque la interfaz lo promete

- **Dónde:** `App::shortcut_message` devuelve `None` en cuanto `blocks_main_input()` es verdadero; ayuda y unidades forman parte de las capas que bloquean la entrada. En cambio, la ayuda de atajos rotula F1 «Abrir o cerrar esta ayuda» y la de unidades dice «F8 abre o cierra la ventana»; el pie del conversor repite «F8 abre y cierra esta ventana».
- **Sonda:** un `KeyPressed(F1)` abre la ayuda; otro `KeyPressed(F1)` la deja abierta (`f1_cierra=false`). Tras cerrarla, un `KeyPressed(F8)` abre el conversor y el siguiente lo deja abierto (`f8_cierra=false`). Además, `Message::OpenUnitsConverter` siempre construye un `UnitsState::default()`: no alterna ni conserva la selección si se invoca estando ya abierto.
- **Decisión necesaria:** o se permiten F1/F8 como atajos de cierre de su propia capa y F8 alterna sin perder categoría/unidades/magnitud, o se corrige el texto para no prometer un cierre que no existe. Dado que el original está documentado con F8 para abrir, conviene conservar la conducta observada y no inventar el cierre si no se contrasta; en cualquier caso, ayuda, pie y código deben coincidir.

### A‑03 (media) · Deshacer omite un salto de línea introducido al final

- **Dónde:** `editor_text` elimina todos los `\n`/`\r` finales y `App::on_editor_action` solo registra un paso de deshacer cuando cambia el texto resultante. Pulsar Intro al final aumenta `line_count` y la altura visible, pero no el texto lógico; por tanto no se añade a la pila.
- **Sonda:** tras `Insert("1+2")` y `Action::Edit(Edit::Enter)`, la expresión es `1+2` y ocupa dos filas. Un `Message::Undo` deja la expresión vacía y una fila: se salta el Intro y deshace la inserción anterior completa. La misma operación con caracteres individuales sí seguía la pila lineal verificada en el oráculo.
- **Corrección necesaria:** registrar también los cambios que solo afectan a saltos de línea finales, conservar el cursor y la posición vertical de forma coherente y añadir una prueba de Intro al final seguido de Deshacer/Rehacer. Si el original agrupara Intro de otra forma habrá que contrastarlo, pero la pila actual no es lineal respecto de las ediciones visibles.

### A‑04 (media) · «C» borra toda la expresión aunque haya una selección parcial

- **Dónde:** `App::clear_current` siempre reemplaza el contenido por la cadena vacía. No consulta `text_editor::Content::selection` ni aplica `Edit::Delete` a la selección.
- **Evidencia de referencia:** la ayuda original, tema *General information*, punto 16, describe el botón C como «delete all expression or it's selected part». El inventario `docs/funcionalidades.md` (CAL‑01) también recoge «borrado total o de selección». `docs/g0/criterios-aceptacion.md` solo había dejado abierto GAP‑C1 para portapapeles/selección parcial, no esta pérdida de texto.
- **Sonda:** con `12345`, cursor al inicio y dos `Action::Select(Motion::Right)`, `Message::Clear` deja la expresión vacía. La conducta esperada por la ayuda es conservar el resto (`345`).
- **Corrección necesaria:** si hay selección, borrar solo esa parte como un paso de deshacer; si no la hay, limpiar todo como ahora. Añadir pruebas de selección parcial, selección total y edición sin selección, y confirmar con el oráculo los detalles finos (por ejemplo Ctrl+Del y el foco).

## 3. Qué falta por implementar o terminar

La lista siguiente separa huecos de funcionamiento, decisiones de producto y contraste pendiente. Los códigos GAP remiten a `docs/g0/criterios-aceptacion.md`.

### Prioridad 0 · correcciones anteriores

1. Corregir A‑01 a A‑04 con pruebas de regresión y volver a ejecutar formato, Clippy y la suite completa en debug y release. No dar por cerrada la persistencia de la columna mientras A‑01 siga permitiendo un estado que el propio escritor rechaza.

### Prioridad 1 · comportamiento de la ayuda original aún no implementado o no caracterizado

2. **Ctrl+clic en un botón de función.** El historial de la ayuda 6.04 dice: «Press Ctrl key during click a button with math function for insert function with brackets into math expression». En el código, `Message::KeypadSlot` no recibe modificadores y `KeySlot::insertion()` ya inserta siempre `(` para casi todas las funciones (`Sin(`, `Root(`, etc.). No existe ninguna distinción con Ctrl y el clic normal tampoco se ha contrastado con el original. Hay que observar en el oráculo qué inserta el clic normal y qué añade Ctrl, y después implementar ambos o documentar la desviación. No está en la lista de pendientes actual.
3. **Ayuda de la función bajo el cursor.** El punto 20 de la ayuda general describe «description of functions placed under kursor in math expression». La línea `info` actual solo muestra una ayuda cuando el prompter está abierto; con el editor normal no describe la función bajo el cursor. Falta observarlo y, si se mantiene la fidelidad, reutilizar el catálogo de firmas propias sin copiar textos del original.
4. **«More info about the function».** La ayuda y la ficha de interfaz describen ese botón en *Functions and constants*. El gestor actual muestra una ficha breve dentro de la misma ventana, pero no ofrece ese botón ni una ayuda detallada por función. La ayuda propia solo tiene seis temas (atajos, unidades, columna, ajustes, funciones y variables), no un manual de producto equivalente a los 90 temas originales; redactar más ayuda propia es trabajo de acabado, no una copia del CHM.
5. **Persistencia y límites finos de la columna (GAP‑K1 residual).** El formato `rhex-columna=1` y el momento de guardado son decisión propia D‑048. Siguen sin contrastarse con `numbers.dat`: máximo real del original, contenido exacto, filas vacías intercaladas, otros errores de sintaxis/función y recuperación del redondeo. Además del límite A‑01, falta prueba manual del guardado al cerrar y reabrir.
6. **Comportamiento de los ajustes que no se observó ejecutando el original.** Guardado de fórmula (GAP‑S1): la app persiste la sesión al editar; el original solo se vio escribir `expression1.txt` tras Enter en una prueba y falló en el primer intento con `1+2`; no se sabe si el momento, las tres calculadoras o los cambios de base/ángulo/agrupación deben guardarse igual. Diferencias exactas entre Guardar/Aceptar/Cancelar y valores por omisión en instalación limpia (GAP‑S2), pistas originales frente a tooltips propios (GAP‑S5) y comportamiento en checo también quedan pendientes de contraste.
7. **Validaciones finas de funciones y variables (GAP‑V1).** Reglas propias ya cubiertas: nombres, parámetros, colisiones, descripción ≤255, límites de 1000, autor vacío. Faltan por contrastar nombres con caracteres no ASCII, dependencias al renombrar/borrar, funciones que llaman a otras funciones y el detalle exacto de aridad; Import/Export local no existe en el original observado y no debe añadirse sin nueva evidencia.
8. **Comportamiento de edición no cerrado (GAP‑C1, U1, H1, M1).** Selección parcial y pegado multilínea/vacío/desde otra app; agrupación de undo con pegado, selección, Intro (A‑03), Ctrl+Z real y Ctrl+clic; borrado y recuperación del historial; resta de memoria en el extremo negativo y combinación con overflow previo de la expresión. La memoria M+/M−/MR/MC básica y el modal de overflow ya están verificados.

### Prioridad 2 · decisiones que bloquean alcance o arquitectura

9. **Idiomas del primer release (P‑002).** La interfaz está solo en español provisional y la pestaña Idioma es informativa. Hay que decidir si se distribuye en español únicamente o si se implementa catálogo de textos propio, selector, persistencia y reinicio/cambio en caliente para otros idiomas. No copiar `.lng` del original (D‑002).
10. **Marca, licencia y recursos propios (P‑001).** El nombre `rHEXelon` es de trabajo; `Cargo.toml` declara `LicenseRef-Proprietary` pero no hay archivo `LICENSE`; el icono de bandeja es el genérico `IDI_APPLICATION` y no hay icono de aplicación propio. Decidir nombre, licencia, iconos, fuentes y avisos antes de publicar.
11. **Ventanas nativas independientes.** Unidades, Columna, Ajustes, Historial y gestores son capas dentro de la ventana principal. El original muestra ventanas independientes. Falta decidir si se convierten; afecta a foco, cierre de la principal, bandeja, atajos y tamaño.
12. **Opciones de sistema fuera de alcance.** Proxy/red, publicación/descarga de funciones, idioma original y conexión se excluyeron por D‑004/D‑008/D‑002. No son defectos mientras no cambie el alcance, pero no deben presentarse como «completados».

### Prioridad 3 · validación manual y cierre de calidad

13. **Probar manualmente con ratón y teclado reales D‑047 a D‑056.** La suite solo prueba estado. Lista mínima:
    - D‑047: prompter con cursor intermedio, filtro, Retroceso y «Sin coincidencias»; ayuda de ambos gestores conservando el estado; arrastre de una tecla asignada a otra posición e intercambio.
    - D‑048: guardar/restaurar columna al cerrar y reabrir, con Unicode y archivo ilegible apartado a `.bak`.
    - D‑049, D‑055 y D‑056: barra de título propia (arrastre, «Siempre encima», minimizar, cerrar con y sin icono de bandeja), cinta con `grp`/`dec` a la izquierda y bases a la derecha, hueco de 4 px y esquinas redondeadas.
    - D‑050 a D‑054: arrastre de altura hacia abajo y hacia arriba, cursor ↕ y tooltip, tope 1–7, anclaje superior y recolocación cerca del borde inferior; crecimiento/decrecimiento automático al escribir o borrar sin saltos; doble clic 1 ↔ filas necesarias; rueda y deslizador del editor; botón «Escalar texto a 7 líneas» / «Escalando texto»; que la barra y el botón no interfieran con la escritura.
14. **Cerrar la cola fina del núcleo y formato (GAP‑N1, L1, B1, T1, F1, F2).** Empates y subnormales del Extended, caracteres no ASCII, cotas de operaciones de bits, trigonométricas inversas/compuestas, decimales fijos 0–4 y redondeo de empates, fronteras de bin/oct/hex. Los 657 casos actuales son una regresión sólida, no una prueba exhaustiva de todos los dominios.
15. **Cerrar GAP‑U2 y otros límites del conversor.** Entradas vacías/no numéricas, redondeo fino de factores y DPI/monitores múltiples. La matriz 310/310 y la temperatura afín están verdes.
16. **Bandeja y sistema.** Falta considerar el re-registro del icono tras reiniciar Explorer (`TaskbarCreated`) y confirmar doble clic frente a clic simple si el original difiere. El clic simple y el doble clic actuales restauran; el icono no se recupera si Explorer se reinicia mientras la app sigue abierta.

### Prioridad 4 · producto y distribución (Fase 7)

17. **Instalador o paquete portable**, versión y avisos legales. Hoy el entregable es el workspace y los binarios de desarrollo; no hay `LICENSE`, icono propio ni empaquetado.
18. **Accesibilidad:** foco y navegación por teclado de todos los controles, contraste, escalado de texto, lectores de pantalla. No hay pruebas de accesibilidad.
19. **Rendimiento:** cada edición reconstruye la `Session` de usuario y persiste los cinco almacenes; con 1000 funciones o historiales largos puede notarse. La medición del editor con `cosmic-text` en cada cambio puede ser costosa en textos largos (la propia suite tarda varios segundos en debug). No hay presupuesto de rendimiento ni benchmark.
20. **CI y verificación visual automatizada:** no hay `.github/workflows` ni pruebas de bucle gráfico/regresión de píxeles. Las capturas actuales son evidencia manual de estados sembrados.

## 4. Lo que ya está implementado y no debe contarse como pendiente

- Núcleo de expresiones con Extended de 80 bits/x87, 41 funciones, 8 constantes, operadores, ángulos, formato, bases, errores, `Session` y columna pura; regresiones 657/657 y 310/310 verdes.
- Tres calculadoras, edición, botonera con cinco conjuntos, memoria, ángulos/bases, deshacer/rehacer base, historial, prompter con usuarios y filtro, cobro de cursor, persistencia propia.
- Gestores locales de funciones y variables, validaciones propias, ayuda contextual de gestores y exportación/importación online diligentemente omitidas.
- Conversor de 14 categorías y 169 unidades, temperatura afín, persistencia propia de la columna.
- Ajustes generales, de idioma informativo, teclado, separador de miles, inicio con Windows, pistas, siempre encima, bandeja, instancia única, ajuste a bordes, barra de título y editor automático con sus límites documentados.
- D‑040 a D‑046 confirmados manualmente por el usuario el 21‑12‑2026; no hace falta repetirlos salvo cambio de código relacionado.

## 5. Fuera de alcance (no presentar como tareas pendientes)

- **Chart 2D** (D‑008): no accesible en el menú real 6.07; excluido del alcance inicial.
- **Divisas, publicación/descarga de funciones, comprobación de versión, correo de errores, páginas del autor, publicidad y proxy/red** (D‑004): pospuestos; no implementar sin nueva decisión.
- **Biblioteca de fórmulas matemáticas/físicas** (D‑005): no confirmada como módulo independiente.

## 6. Recomendación de orden

1. Corregir A‑01 a A‑04 y añadir sus regresiones; repetir la batería completa y comprobar que el recuento vuelve a verde.
2. Decidir P‑002 (idiomas), P‑001 (marca/licencia/icono) y ventanas nativas; son las decisiones que más bloquean el release.
3. Contrastar con el original Ctrl+clic, ayuda bajo cursor, «More info», guardado de fórmula y límites de la columna; cerrar los GAP de edición y redondeo de mayor impacto.
4. Completar la prueba manual D‑047 a D‑056 y dejar constancia por escrito.
5. Abordar empaquetado, accesibilidad, rendimiento y CI antes de publicar.

**Conclusión:** la base automatizada está verde (172/172 en debug y release, Clippy y formato limpios) y las regresiones del oráculo siguen pasando, pero la suite no cubre cuatro comportamientos defectuosos demostrables y varias interacciones recientes solo están probadas a nivel de estado. Por tanto, **no puede afirmarse todavía que todo lo implementado sea correcto ni que el producto esté listo para distribución**; la lista anterior es el camino restante.

---

## 7. Actualización — D‑057 a D‑073 y corrección de A‑01 a A‑04 (22‑12‑2026, tarde)

Esta sección sustituye las cifras y la conclusión de la primera pasada. Entre ambas se añadieron D‑057 (español e inglés), D‑058 (Ctrl+Enter), D‑059 (icono propio de aplicación y bandeja), D‑060 y D‑061 (ventanas independientes), D‑062 y D‑063 (Escape), D‑064 y D‑065 (menús), D‑066 (rediseño de las ventanas secundarias), D‑067 y D‑068 (arrastre visual y desplazamiento del inventario), D‑069 a D‑071 (rediseño, marco continuo y separador de la principal), D‑072 (modo oscuro) y D‑073 (borde exterior).

### 7.1 Verificación ejecutada tras las correcciones

| Comprobación | Resultado |
|---|---|
| `cargo fmt --all -- --check` | Limpio |
| `cargo clippy --workspace --all-targets --offline -- -D warnings` | Limpio |
| `cargo test --workspace --offline` | **244 superadas, 0 fallidas, 0 ignoradas** |
| `cargo test --workspace --release --offline` | **244 superadas, 0 fallidas, 0 ignoradas** |
| `cargo build -p rhex-app --offline` | Correcto |
| `cargo build -p rhex-app --release --offline` | Correcto |

Desglose de las 244: **41 de `rhex-core`** (incluye 1 doctest), **20 de `rhex-platform`** y **183 de `rhex-app`** (46 unitarias y 137 de integración). Las regresiones del núcleo siguen incluidas: 657/657 expresiones y 310/310 cadenas de unidades. Las pruebas de la app siguen siendo de estado: no arrancan el bucle gráfico ni sustituyen la prueba manual con ratón y teclado físicos.

### 7.2 Defectos corregidos con prueba de regresión

Las cuatro pruebas nuevas están en `crates/rhex-app/tests/auditoria_regresiones.rs`; cada una reproduce con mensajes públicos el fallo que las sondas temporales habían encontrado.

- **A‑01 — máximo de filas de la columna, resuelto.** `commit_column_edit` y la rama `Message::ColumnInsertBelow` respetan `storage::MAX_COLUMN_ROWS` (10 000). Al alcanzarlo ya no crecen: en la confirmación se conserva el texto en edición para no perderlo, en la inserción se conserva la selección y en ambos casos se muestra un aviso rojo sobre la tabla (`ColumnState.notice`, con clave española y traducción en el catálogo; acceso público `App::column_notice()`). Editar o eliminar filas existentes sigue funcionando en el máximo, liberar una fila permite volver a añadir y `persist_column` escribe correctamente la instantánea de 10 000 filas (antes devolvía «columna demasiado grande»).
- **A‑02 — F1 no cerraba la ayuda, resuelto.** `App::shortcut_message` deja pasar F1 cuando está abierta la ayuda de atajos de la ventana principal y devuelve `ToggleHelp`. La parte de F8 ya había quedado resuelta por D‑060: en la ventana del conversor F8 la cierra (prueba existente en `tests/tool_windows.rs`) y desde la principal abre o enfoca sin perder estado, cosa que admite el texto vigente. La prueba nueva `a02_…` comprueba abrir y cerrar con F1 sin tocar la expresión ni el resultado.
- **A‑03 — Deshacer omitía un Intro final, resuelto.** Las pilas de deshacer/rehacer guardan ahora `EditorSnapshot { expression, lines }` en lugar de solo el texto lógico. `restore_editor_snapshot` reconstruye la expresión y vuelve a añadir los saltos de línea finales necesarios; `on_editor_action` e `insert_text` registran también los cambios que solo alteran el número de líneas. Intro al final es un paso propio y Deshacer/Rehacer lo recorren antes de pasar a la inserción anterior. La prueba `a03_…` cubre dos Intro finales, tres Deshacer y tres Rehacer sin pasos extra.
- **A‑04 — C borraba toda la expresión con selección parcial, resuelto.** `clear_current` consulta `text_editor::Content::selection()`: si hay selección aplica `Edit::Delete` y conserva el resto; si no la hay limpia todo como antes. En ambos casos hay un único paso de deshacer. La prueba `a04_…` cubre selección parcial inicial, selección interior, selección total y edición sin selección.
- **Corrección documental menor.** `docs/plan.md` tenía siete líneas del anexo D‑073 precedidas por un `+` literal, resto de un parche; se eliminó el prefijo sin cambiar el contenido.

### 7.3 Lo que falta por implementar o contrastar (lista vigente)

Lo ya resuelto desde la primera pasada **no** debe seguir contándose como pendiente: P‑002 (idiomas) está hecho en D‑057; el icono propio en D‑059; las ventanas independientes en D‑060 y D‑061; los defectos A‑01 a A‑04 están corregidos arriba.

#### Prioridad 1 · comportamiento de la ayuda original aún no implementado o no caracterizado

1. **Ctrl+clic en un botón de función.** La ayuda 6.04 dice que mantener Ctrl al pulsar inserta la función con paréntesis. `Message::KeypadSlot` no recibe modificadores y la inserción actual no distingue Ctrl del clic normal. Hay que observar ambos en el oráculo (si se reabre el aislamiento) e implementar o documentar la desviación.
2. **Ayuda de la función bajo el cursor.** La ayuda general describe la descripción de la función bajo el cursor; la línea `info` hoy solo muestra ayuda cuando el prompter está abierto. Falta observarlo y, si se conserva la fidelidad, reutilizar el catálogo de firmas propias.
3. **«More info about the function» y ayuda de producto.** El gestor muestra una ficha breve, pero no ofrece ese botón ni ayuda detallada por función; la ayuda propia tiene seis temas y no un manual de producto equivalente a los 90 temas originales (redactar más ayuda propia, sin copiar el CHM).
4. **Columna de números, contraste fino (GAP‑K1 residual).** Ya están el formato propio `rhex-columna=1`, el máximo de 10 000 filas con aviso (A‑01) y las pruebas de guardado. Siguen sin contrastarse con `numbers.dat` el contenido exacto, las filas vacías intercaladas, otros errores de sintaxis o función y la recuperación del redondeo. Falta también la prueba manual de cierre y reapertura.
5. **Ajustes no observados ejecutando el original:** momento de guardar la fórmula (GAP‑S1), valores por omisión y diferencias exactas entre Guardar/Aceptar/Cancelar (GAP‑S2), pistas originales frente a tooltips propios (GAP‑S5) y comportamiento en checo. El modo oscuro y los temas visuales son decisiones propias (D‑066 a D‑073), no defectos.
6. **Validaciones finas de funciones y variables (GAP‑V1):** caracteres no ASCII en nombres, dependencias al renombrar o borrar, funciones que llaman a otras funciones y detalle exacto de la aridad. Import/Export local no existe en el original observado; no añadirlo sin evidencia.
7. **Edición no cerrada (GAP‑C1, U1, H1, M1):** pegado multilínea, vacío o desde otra aplicación; agrupación de deshacer con pegado y selección; Ctrl+Z con teclado físico; borrado y recuperación del historial; memoria en el extremo negativo y combinación con desbordamiento previo de la expresión. A‑03 y A‑04 ya cerraron Intro final y C con selección.

#### Prioridad 2 · decisiones de producto

8. **P‑001 — marca, licencia y recursos.** `rHEXelon` es nombre de trabajo, `Cargo.toml` declara `LicenseRef-Proprietary` y no hay archivo `LICENSE`; faltan nombre público, licencia, fuentes y avisos legales. El icono propio ya existe (D‑059).
9. **Extras online aplazados (D‑004) y Chart 2D (D‑008).** No son defectos ni tareas de esta fase; no implementarlos sin una decisión nueva. La posible biblioteca de fórmulas sigue como incógnita fuera del alcance (D‑005).

#### Prioridad 3 · verificación manual y cierre de calidad

10. **Prueba manual con ratón y teclado físicos de D‑047 a D‑073.** La suite solo prueba estado. Incluye: filtro y cursor del prompter, arrastre/intercambio de teclas y ficha flotante, persistencia de la columna, barra de título y «Siempre encima», cierre/minimizado con bandeja, arrastre de altura y autoeditor (tope 7, doble clic, escala, rueda), cinta de utilidades, ventanas nativas independientes y su foco/atajos/ayudas, Escape sin repetir, menús con iconos y teclado, rediseños, modo oscuro, borde de 1 px y hover/foco/clic reales.
11. **Cola fina del núcleo y formato (GAP‑N1, L1, B1, T1, F1, F2):** empates y subnormales del Extended, caracteres no ASCII, cotas de operaciones de bits, trigonométricas inversas/compuestas, decimales fijos 0–4 y redondeo de empates, fronteras de bin/oct/hex. Los 657 casos son una regresión sólida, no una prueba exhaustiva.
12. **GAP‑U2 y límites del conversor:** entradas vacías o no numéricas, redondeo fino de factores, DPI y monitores múltiples.
13. **Bandeja y sistema:** falta el re-registro del icono si Explorer se reinicia (`TaskbarCreated`), la comprobación visual del icono nuevo en una bandeja real y su refresco al cambiar de DPI; valorar si el original distingue clic simple y doble clic.
14. **DPI, monitores múltiples y otros escritorios:** las pruebas Win32 se ejecutaron en este entorno; no cubren otros DPI, varios monitores ni el reinicio de Explorer.

#### Prioridad 4 · producto y distribución (Fase 7)

15. **Instalador o paquete portable**, versión y avisos legales. El entregable actual es el workspace y los binarios de desarrollo.
16. **Accesibilidad:** foco y navegación por teclado de todos los controles, contraste, escalado de texto y lectores de pantalla. No hay pruebas de accesibilidad.
17. **Rendimiento:** cada edición reconstruye la sesión de usuario y persiste los cinco almacenes; con 1000 funciones o historiales largos puede notarse. Medir y fijar presupuesto/benchmark del editor y de la persistencia.
18. **CI y verificación visual automatizada:** no hay `.github/workflows` ni pruebas de bucle gráfico o de regresión de píxeles; las capturas actuales son evidencia de estados sembrados.

#### Fuera de alcance (no presentar como pendientes)

- **Chart 2D** (D‑008): no accesible en el menú real 6.07.
- **Divisas, publicación/descarga de funciones, comprobación de versión, correo de errores, páginas del autor, publicidad y proxy/red** (D‑004).
- **Biblioteca de fórmulas matemáticas o físicas** (D‑005): no confirmada como módulo independiente.

### 7.4 Conclusión vigente

La base automatizada está verde: **244/244 pruebas en debug y release**, 657/657 expresiones, 310/310 unidades, Clippy `-D warnings`, formato y builds debug/release limpios. Los cuatro defectos reproducibles de la primera pasada (A‑01 a A‑04) están corregidos y tienen regresiones que fallaban antes del cambio. Sin embargo, la suite es de estado y no sustituye las pruebas manuales; siguen faltando comportamientos descritos por la ayuda original, contraste fino de los GAP y acabado de producto. Por tanto, **el estado implementado está verificado y en verde, pero el producto aún no es un clon completo ni está listo para distribución**; la lista de §7.3 es el camino restante.
