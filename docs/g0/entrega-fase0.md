# Entrega de Fase 0 para revisión de G0

**Fecha de consolidación:** 19-12-2026. **Estado posterior:** el usuario **aprobó G0** el 19-12-2026 con el alcance y los huecos residuales de la sección 4, y ordenó iniciar la Fase 1. La Fase 1 ya está ejecutada como motor puro en `crates/rhex-core`, sin UI; ver [la ficha de Fase 1](../fase1/motor-expresiones.md). El texto de la sección 8 y las afirmaciones «G0 no está aprobado todavía» / «No existe código de producto» conservan el estado histórico de la entrega y **no describen el estado actual**. No hay aislamiento temporal activo.

Este documento sustituye al resumen provisional del 18-12-2026. Las fichas de evidencia en `docs/oraculo/` son la fuente de detalle; aquí se resume qué está verificado, dónde está la evidencia, qué límites quedan y qué se pide decidir.

La matriz operativa de criterios de aceptación por bloque, con los huecos marcados GAP, está en [criterios-aceptacion.md](criterios-aceptacion.md).

## 1. Qué se propone aceptar como base del primer release

1. **Motor de expresiones con Extended de 80 bits (64 de mantisa)** como modelo de referencia, no `f64` ni decimal de alta precisión (D-010). Catálogo de 41 funciones nombradas, 8 constantes y 13 operadores/formas. Semántica, precedencia, dominios, errores, angulos y formato caracterizados en la medida aceptada en la sección 4.
2. **Interfaz principal local** con tres calculadoras independientes, memoria, historial, prompter, portapapeles básico, deshacer/rehacer y configuración de idioma/teclado según lo verificado.
3. **Gestión local de funciones y variables de usuario** con alta, edición, borrado, inserción y persistencia. No se incluye Publish/Download online (D-004). No se asume importación/exportación local de funciones: no se observó ese flujo en los botones rotulados Import/Export.
4. **Conversor de unidades** con las 14 categorías y 169 unidades reales, usando los factores del original.
5. **Herramienta Columna de números** con las operaciones verificadas en la sección 2.
6. **Ajustes locales** en el alcance verificado; integraciones opcionales con Windows quedan para fases posteriores (P-008).
7. **Chart 2D queda fuera del alcance inicial** (D-008): no es accesible en la interfaz real 6.07. No se implementará como función nueva ni se promete.

Quedan fuera del alcance inicial las divisas online, publicación/descarga de funciones, comprobación de versión, correo al autor, páginas del autor, publicidad y la supuesta biblioteca de fórmulas (D-004/D-005). Marca, licencia e idiomas del producto siguen pendientes (P-001/P-002) y no bloquean G0.

## 2. Evidencia consolidada por bloque

| Bloque | Resultado verificado | Fuente principal |
|---|---|---|
| Números, gramática, funciones, constantes, errores | Extended 80 bits; 147 ejemplos documentales ejecutados (130 exactos, 11 solo formato/redondeo, 3 erratas de ayuda, 2 errores documentados, 1 sorpresa: `AverageA` exige 2 args). Reglas de precedencia, postfijos, trigonometría de 8 decimales, lógica estricta sin cortocircuito, combinatoria, bits, raíces, dominio y mensajes. 658 casos únicos limpios (510 valor, 148 error). | [resultados.md](../oraculo/resultados.md), [casos-verificados.tsv](../oraculo/casos-verificados.tsv), [observaciones.json](../oraculo/observaciones.json) |
| Formato y bases | Auto hasta 15 cifras significativas; científica a partir de exponente decimal ≥15 o ≤−5; separador ASCII 96. Bin rellena y agrupa por 4 bits; hex rellena por pares y agrupa por 2 con mayúsculas; octal sin relleno. Solo enteros exactos. Rangos y casos límite observados con huecos finos declarados. | [resultados.md](../oraculo/resultados.md), secciones 5–7 |
| Unidades | 14 categorías y 169 unidades reales (el `.lng` tenía 170). 155 unidades medidas contra su referencia en ambos sentidos = 310 igualdades/cadenas validadas. Temperatura afín. El campo magnitud acepta −1, 0, 0.5, 1e3, 1e15; `1,5`/abc muestran `...`. Algunos factores son aproximados de 2007 y se conservan. | [unidades-resultados.md](../oraculo/unidades-resultados.md), [unidades-categorias.json](../oraculo/unidades-categorias.json), [unidades-mediciones-1.json](../oraculo/unidades-mediciones-1.json), [unidades-interaccion.json](../oraculo/unidades-interaccion.json) |
| Ventana principal, pestañas, memoria, portapapeles | Tres calculadoras con expresión/resultado independientes (`1+2→3`, `6*7→42`, `8+9→17`) que conservan estado al cambiar pestaña. M+ suma el resultado actual a la memoria; M− lo resta; MC pone 0; MR inserta el texto de memoria en el cursor. Con memoria5 y resultado3, M− deja2; M+ repetido acumula; con2.5 M+→2.5, resultado1.25 M+→3.75, M−→2.5. Ante error1/0, ni M+ ni M− cambian memoria y MR inserta igualmente el literal. Al superar el máximo finito con M+ aparece modal «Floating point overflow.» y, tras aceptar, se conserva el máximo anterior. Ctrl+A/C copia la expresión al portapapeles (no el resultado); Ctrl+V inserta en el cursor y reevalúa (`2*` + `8+1` → `2*8+1`=17). Undo/Redo de los botones: pila lineal coherente con entrada individual (`1+2+4`→`1+2+`→`1+2`→`1+`; Redo inverso hasta7). | [ventana-principal-resultados.md](../oraculo/ventana-principal-resultados.md) |
| Historial y persistencia | Ctrl+Insert añade con confirmación; Ctrl+H abre lista con más reciente arriba, expresión/resultado y borrado por entrada; doble clic en entrada antigua pide confirmación y sustituye la expresión. `history.dat` creado. Funciones y variables de usuario sobreviven al reinicio y reevalúan. | [historial-y-persistencia.md](../oraculo/historial-y-persistencia.md), capturas propias en `oraculo/capturas/` |
| Prompter | Lista desplegable de funciones/constantes al pulsar Espacio; tipo a la izquierda, funciones negras y constantes verdes con valor. Con `2+Si`, autocompleta a `Sign` y preselecciona esa fila sin filtrar la lista. Flechas mueven selección; Enter o doble clic insertan el nombre elegido sustituyendo el parcial, sin paréntesis; un clic solo selecciona. Escape restaura exactamente lo tecleado (`2+Si`). Insertar respeta el cursor y el prefijo (`2+Abs`). | [prompter-observacion-manual.md](../oraculo/prompter-observacion-manual.md), capturas del usuario en `reference/capturas-usuario/prompter-*.png` |
| Column of numbers | Ventana independiente abierta desde Tools. Angle Degrees/Radians/Grads; Default operator suma/multiplica/resta/divide. Fila con operador inicial aplicado al acumulador; sin operador usa el configurado. La columna derecha muestra el valor de la expresión de la fila sin aplicar el operador; el Result inferior es el acumulador. `;` al inicio deja fila gris deshabilitada. F2 edita fila existente y recalcula en cascada. Botón izquierdo inserta fila debajo de la seleccionada; derecho elimina la seleccionada. `+1/0` deja la fila en rojo y Result `error`. Clear vacía y devuelve 0 sin confirmación. | [columna-numeros-resultados.md](../oraculo/columna-numeros-resultados.md), capturas del usuario y propias `reference/capturas-usuario/columna-*.png` |
| Funciones de usuario | F2 abre Functions and constants. New: nombre, variables, fórmula, autor (`unknown`), descripción. Save crea `.fun` con `def` codificado (`x+1 → v0t23#1`, `x+2 → v0t23#2`) y cabecera/versionado. Insert inserta solo el nombre sin paréntesis; completar `ZzTest123(41)` dio42. Edit permite cambiar fórmula/autor/descripción y la expresión existente se recalculó a43; el nombre es fijo. Delete elimina archivo sin confirmación y la referencia pasa a `unknown phrase (info: 2)`. Export abre Publish functions e Import abre Download functions (online, D-004); no son import/export local. | [gestion-usuario-resultados.md](../oraculo/gestion-usuario-resultados.md) |
| Variables de usuario | F3 abre Variables of user. New guarda `.var` CP1252 con `value=2.5`. Edit permite renombrar la variable y cambiar el valor; el archivo antiguo se elimina y se crea el nuevo (`zz_var_editada`, 7.25). Insert pone el nombre en la expresión y evalúa7.25. Delete elimina sin confirmación y la referencia queda en rojo `unknown phrase (info: 2)`. | [gestion-usuario-resultados.md](../oraculo/gestion-usuario-resultados.md) |
| Program settings | General: casillas remember angle/numeral system/formula/memory; snap, start with Windows, show hints, tray/minimize; separador de miles. Language: English/Polski mostrados; Polaco se aplica tras reinicio automático con aviso. Keyboard configuration: lista arrastrable a cinco conjuntos y botón de restablecer. Internet: proxy desactivado. Save persiste sin cerrar; OK aplica y cierra. | [ajustes-resultados.md](../oraculo/ajustes-resultados.md), capturas `ajustes-*.png` |
| Chart 2D | No accesible en Tools real; solo Units converter, Currency converter, Column of numbers. Formularios y cadenas vestigiales. Excluido por D-008. | [chart2d-resultados.md](../oraculo/chart2d-resultados.md) |

## 3. Detalle de los ajustes locales comprobados

- **remember angle:** se marcó, se puso la principal en rad y se reinició: reapareció rad resaltado. Después se restauró el estado original.
- **remember numeral system, remember value of memory:** con las casillas marcadas, tras cerrar y relanzar reaparecieron `hex` y memoria3.
- **remember formula:** el archivo `config/expression1.txt` se escribió al confirmar `4+5` con Enter y al relanzar volvieron la expresión y `hex: 09`. Un primer intento con `1+2` sin Enter no persistió; la causa exacta (Enter/momento de escritura) no se aisló. Las calculadoras 2/3 no se probaron para estas casillas.
- **show hints:** al desmarcarlo y guardar se escribió `ShowHints=0`, pero las líneas info de la calculadora permanecieron visibles antes y después de reiniciar. No se determinó su efecto concreto.
- **Idioma:** selección English→Polski; Save escribió `LangFile=polski.lng`; al pulsar OK apareció el mensaje «New language requires program restart. Please wait - HEXelon will be restart now.» y la aplicación se reinició sola mostrando menús y botones en polaco (algunos acentos se veían dañados). Después se restauró inglés.
- **Teclado:** el usuario hizo manualmente el arrastre de `Abs` a un botón; al pulsar Save la etiqueta de la UI cambió y el botón funcionó con el nuevo elemento. `keyboard.ini` pasó a hash `6904D12A…09C671F`; en `ButtonDef1`, B16 cambió de `a48` a `a39`. Es cambio voluntario del usuario y se conserva. No se probaron los cinco conjuntos completos ni arrastrar entre botones.
- Los intentos de arrastre sintético de Computer Use no completaron el drag OLE de teclado (solo seleccionaron el elemento de la lista); hizo falta el arrastre humano. No se pulsaron Publish/Download.

## 4. Huecos residuales que se declaran para la decisión G0

Ninguno de estos puntos invalida el modelo numérico, el catálogo de funciones ni la arquitectura propuesta. Se listan para no venderlos como verificados:

1. **Redondeo fino:** empates, subnormales, rango exacto de `DigitCount` bajo 5, fronteras finas de rango en bases (sobre todo octal) y precisión de las funciones inversas/compuestas fuera de los casos ya barridos.
2. **Undo/Redo:** la pila de teclado quedó verificada con entrada individual en dos ráfagas: `1+2+4`→Undo `1+2+`→`1+2`→`1+`; Redo devolvió `1+2`→`1+2+`→`1+2+4` y se detuvo. El caso anómalo anterior se debió a `typeText` como inserción sintética en bloque, no a la pila normal. Queda pendiente cómo agrupa selección reemplazada/pegado y el atajo Ctrl+Z (no fiable por entrada sintética). Los botones de la barra están confirmados.
3. **Portapapeles:** solo se probó copiar toda la expresión y pegar texto de expresión válido. Falta selección parcial, portapapeles vacío, texto inválido, multilínea y otra aplicación.
4. **Prompter:** falta ver cómo aparecen variables/funciones del usuario, si se puede teclear dentro de la lista para filtrar, comportamiento con texto sin coincidencias y si ofrece operadores además de funciones/constantes.
5. **Funciones/variables:** validación de nombres duplicados/inválidos, errores de fórmula al guardar, dependencias al borrar, límites de longitud, varias variables/argumentos y persistencia de los archivos renombrados tras reinicio. La importación/exportación local no se encontró accesible; los flujos online quedan fuera.
6. **Columna de números:** casos de error distintos de división por cero, filas vacías intercaladas, inserción/eliminación en extremos, límite de filas y persistencia de filas/ajustes. Lo esencial de cálculo, edición y controles está verificado.
7. **Ajustes:** efectos concretos de `show hints`, casillas de bandeja/autoarranque/snap, opciones del desplegable de separador, idioma checo y cambio desde otro idioma; persistencia de configuraciones de teclado más allá de lo confirmado por el usuario.
8. **Texto de interfaz:** los textos se registrarán en español/idiomas propios; no se copian recursos, iconos, imágenes, ayuda ni textos largos del original. La similitud visual será de disposición y aspecto general conforme D-001/D-002.

**Recomendación:** aceptar G0 sobre el alcance y la base documental descritos, dejando los puntos de la sección 4 como cola de contraste para las primeras fases de implementación cuando afecten a una función concreta. Si el usuario exige cerrar todos esos puntos antes de escribir código, la Fase 0 continúa en pausa; no se debe pasar a código por cuenta del agente.

## 5. Matriz de casos y trazabilidad

- Expresiones: `docs/oraculo/casos-verificados.tsv` (658 únicos, columnas de entrada/resultado/estado etc.) y `observaciones.json` (registros crudos). Es el banco de regresión de referencia; los 147 de la ayuda están en `docs/especificacion/casos-expresiones.tsv` con sus erratas marcadas.
- Unidades: `unidades-categorias.json` (nombres y orden reales), `unidades-mediciones-1.json` (155 filas con results en ambos sentidos), `unidades-interaccion.json` (magnitudes y temperaturas). Las capturas del original sirven para contraste visual; los JSON son los datos de prueba.
- Historial, ajustes, teclado, funciones/variables, prompter y columna tienen sus fichas de evidencia y capturas propias en `docs/oraculo/` y `reference/capturas-usuario/`. No son assets distribuibles del producto.
- Las reglas de presentación de la interfaz (tamaños, paleta, textos propios) se concretarán en las fases de UI comparando capturas; la base de alcance no autoriza copiar recursos ajenos.

## 6. Decisiones confirmadas y pendientes

- D-001 fidelidad visual practicable con recursos propios; D-002 distribución pública y marca/licencia pendientes; D-003 oráculo solo `hexelon.exe`; D-004 offline y sin extras online; D-005 fórmulas fuera de alcance; D-006 plan por fases y G0; D-008 Chart 2D excluido; D-009 completar pantallas locales; D-010 Extended 80 bits.
- D-007 y sus ampliaciones: todas las cuentas temporales `rhex_oracle`, copias, perfiles, reglas de firewall y credenciales se eliminaron; no queda aislamiento activo ni proceso de la copia aislada.
- Pendientes que no bloquean G0: P-001 marca/licencia/recursos propios; P-002 idiomas del primer release; P-007 futuro de extras online; P-008 integraciones Windows opt-in.

## 7. Estado real del entorno del usuario

Las pruebas finales se hicieron en la instancia original que el usuario abrió manualmente en `D:\Portable\HEXelon MAX 6\hexelon.exe`, con Computer Use sobre su ventana y con consentimiento para operarla. Se respaldaron y restauraron los archivos que se cambiaron temporalmente; se vaciaron los archivos de prueba de funciones/variables. No quedaron funciones ni variables de prueba. `Legacy_app` no se modificó.

La personalización manual de teclado del usuario (arrastrar Abs a un botón y pulsar Save) sí quedó persistida en su `keyboard.ini`, SHA-256 `6904D12A9C9149F94110AD648938D2640B611DDA67003C66FB1AC11BE409671F`. Su `hexelon.ini` quedó con 942 bytes y SHA-256 `35008BD10BC684B13560A38995C7834EE3B62925555BFBA2A42318A3466C2A44`, incluyendo las claves de posiciones y preferencias escritas por el propio original al guardar; ya no conserva el tamaño/hash inicial del perfil. La aplicación quedó abierta con la expresión vacía tras la última prueba de Undo/Redo y no se usó red para Publish/Download.

## 8. Decisión solicitada

**¿Se aprueba G0 y el alcance descrito para iniciar la Fase 1 (motor de expresiones en Rust, sin interfaz todavía), aceptando los huecos residuales declarados en la sección 4 como cola de contraste, o se prefiere seguir probando antes de escribir código?**

No se ha creado ningún proyecto Rust ni código de producto mientras esta respuesta no sea afirmativa.
