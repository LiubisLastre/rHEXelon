# Catálogo de funcionalidades y evidencia

Estado: inventario inicial de la revisión del 18-12-2026. No es todavía la especificación detallada. Una capacidad inventariada no implica que su comportamiento exacto esté especificado.

## Fuentes y códigos de evidencia

- **H:** ayuda inglesa descomprimida de `help/hexelon_en.chm`, versión 6.07 (28-06-2007); 90 temas y 24 imágenes. La ayuda polaca tiene la misma cantidad de temas e imágenes.
- **L:** `lang/english.lng` (información de versión 6.07), contrastado con los otros dos archivos de idioma. Los `.lng` están en CP1250.
- **R:** inspección estática de recursos y metadatos de `hexelon.exe`; no se ejecutó el binario.
- **Usuario:** decisión confirmada, ver `decisiones.md`.

`H`, `L` y `R` acreditan que la función existe o que la documentación dice algo. Las reglas finas se marcan como pendientes de contraste con el oráculo.

## Inventario

| Id | Capacidad inventariada | Evidencia | Estado para el plan |
|---|---|---|---|
| CAL-01 | Calculadora de expresiones; entrada signo a signo, edición, portapapeles, borrado total o de selección | H 1, 11, 12, 26; L `FrmMain` | En alcance inicial; gramática y errores en Fase 0 |
| CAL-02 | Tres calculadoras con expresiones distintas en una ventana | H 1 punto 21; L; L `FrmMain` | En alcance |
| CAL-03 | Resultado en binario, octal, decimal o hexadecimal; fraccionarios/científicos solo en decimal | H 21 | En alcance; límites y formato en Fase 0 |
| CAL-04 | Agrupación de dígitos, cantidad de decimales del resultado y redondeo | H 1 puntos 2–5; L; configuración guardada | En alcance; comportamiento exacto en Fase 0 |
| CAL-05 | Grados, radianes y grados centesimales para trigonometría e inversas | H 88, 107; L | En alcance; dominios y tangente en Fase 0 |
| CAL-06 | Memoria M+, M-, MR, MC y visualización de su valor | H 1 punto 11; L `FrmMain` | En alcance |
| CAL-07 | Deshacer y rehacer | H 1, 12, 26 | En alcance; granularidad por observar |
| CAL-08 | Llevar el resultado a la expresión; copiar/pegar | H 1, 11, 26 | En alcance |
| CAL-09 | Cinco conjuntos de teclado; teclas programables por el usuario | H 1, 11, 86; L | En alcance; editor completo en Fase 5 |
| CAL-10 | Historial: añadir expresión y recuperarla | H 105; L `FrmHistoria` | En alcance; persistencia/duplicados por observar |
| CAL-11 | Prompter de funciones, variables, constantes y operadores | H 106; R `TFrmSufler`/`TFrmFuncGlobal` | En alcance; lógica exacta en Fase 0 |
| CAL-12 | Atajos de teclado, «siempre encima», minimizar a bandeja, inicio con Windows, instancia única | H 26, 83; L; R | Atajos en alcance; integraciones Windows en fases finales y opt-in |
| CAT-01 | 41 funciones nombradas: trigonometría, hiperbólicas, logaritmos, raíces, combinatoria, lógica, condiciones, bits, conversión de base, geometría | H 77 y fichas individuales; L `Functions` | En alcance; semántica de cada una en Fase 0/1 |
| CAT-02 | 13 operadores o formas operadoras: `+ - * / ^ % !` y comparaciones `< > == <> <= >=` | H 27–63; L `Functions` | En alcance; precedencia, asociatividad y dominios en Fase 0 |
| CAT-03 | 8 constantes: Pi, Euler, LightSpeed, gAccel, ConstPlanck y masas de electrón, neutrón y protón | H 67–74; L `Functions` | En alcance; valores y cifras en Fase 0 |
| CAT-04 | Funciones y constantes integradas tratadas como catálogo de «Functions and constants» | H 78; L `FrmFunkcje`; R | En alcance |
| FUN-01 | Funciones de usuario: nombre, variables, fórmula, autor, descripción; crear, editar, borrar, insertar | H 12, 78, 79, 82, 90, 91; L | En alcance; persistencia y límites por observar |
| FUN-02 | Publicar y descargar funciones por internet | H 12, 80, 81, 87; L | **Fuera del alcance inicial** (D-004). La lista real rotula Export/Import, pero al pulsarlos abre Publish functions / Download functions con botones Publish/Download (comprobado 18-12-2026); no se ejecutaron |
| FUN-03 | Importar y exportar funciones mediante archivos locales | **Corrección 18-12-2026:** los botones Import/Export de la lista abren los flujos online Download/Publish, no un selector de archivos. No consta otro mecanismo local observado | No asumir import/export local ni incluirlo sin nueva evidencia; ver `docs/oraculo/gestion-usuario-resultados.md` |
| VAR-01 | Variables de usuario: crear, editar, borrar, insertar valor en la expresión | H 14; L `FrmZmienne` | En alcance; sintaxis, valores y reemplazo en Fase 0 |
| UNI-01 | Conversor de unidades bidireccional con magnitud editable, categorías y dos listas | H 22; L `FrmMiary` | En alcance |
| UNI-02 | 14 categorías; 169 unidades reales (170 etiquetas en el `.lng`) | L `FrmMiary`: 14 categorías y 170 etiquetas; R ejecución aislada: 169 en la UI, falta `dyne per centimetre^2` | **Verificado** en el oráculo: `docs/oraculo/unidades-resultados.md` contiene los factores y ambas direcciones |
| UNI-03 | Categorías: presión, tiempo, longitud, energía, cantidad, información, ángulo, masa, potencia, volumen, área, prefijo, velocidad, temperatura | L `FrmMiary`; H 22 como ejemplo | En alcance |
| DIV-01 | Conversor de divisas con tabla de tasas, banco/base, importe y resultado | H 23; L `FrmWaluty`; configuración | **Fuera del alcance inicial** (D-004); la ayuda y la captura se contradicen en banco/base |
| HER-01 | Columna de números: filas con operador inicial o operador por omisión, resultado, `;` desactiva fila, insertar/borrar/limpiar | H 108; L `FrmSlupek`; R | En alcance; gramática y precisión en Fase 0/5 |
| GRA-01 | Chart 2D accesible desde Herramientas | L `FrmMain` decía Chart 2D; **R ejecución real 18-12-2026: el menú Tools solo muestra Units converter, Currency converter y Column of numbers** | **No accesible en la UI 6.07.** Recomendación: fuera del alcance inicial; decisión de usuario pendiente. Ver `docs/oraculo/chart2d-resultados.md` |
| GRA-02 | Lista de series con crear, editar, borrar; fórmula(s), tipo, rango desde/hasta/kroku, nombre | R `TFrmChart2D.bin`, `TFrmChart2DSeria.bin` | Observado estáticamente; semántica por investigar |
| GRA-03 | Color y grosor de serie; botones de desplazamiento y escala X/Y; guardar/abrir `.ch2` | R formularios y diálogos | Observado estáticamente; flujos y formato por investigar |
| HIS-01 | Historial incluido en la calculadora | H 105 | Ver CAL-10 |
| SET-01 | Pestañas Generales, Idioma, Publicación de funciones, Configuración de teclado y Conexión a internet | H 83–87; L `FrmSetup` | Local en alcance; publicación/proxy fuera del alcance inicial |
| SET-02 | Recordar ángulo, sistema numérico, fórmula y memoria; ajuste; bandeja; inicio automático; pistas; separador de miles | H 83; L; configuración | En alcance según D-004; residencia/formatos exactos en Fase 0 |
| SET-03 | Selección de idioma inglés, polaco o checo; nombre de traductor y archivo | H 84; tres `.lng` presentes | Idiomas del producto pendientes (P-002) |
| RED-01 | Comprobar versión, correo al autor, página del autor, publicidad y otros enlaces | H 11; L; R | **Fuera del alcance inicial** |
| FOR-01 | Fórmulas matemáticas y físicas integradas y ampliables por el usuario | Sin evidencia local de módulo separado | **Incógnita fuera del alcance inicial** (D-005) |

## Notas de interpretación

- Los recuentos de CAT y UNI son recuentos de las listas de referencia, no una promesa de que no existan más nombres o comportamientos en el binario. La Fase 0 los contrastará y los cerrará.
- La presencia de un formulario VCL o de una cadena de menú demuestra que la función fue compilada; no demuestra por sí sola que sea accesible o que funcione en el Windows actual.
- Hay 216 entradas en `[Errors]` del archivo de idioma; describen muchos casos límite del analizador. Son pistas de comportamiento, no textos que vayamos a copiar.
- La ayuda histórica menciona «chart» en versiones antiguas, pero no tiene tema ni captura de Chart 2D contemporánea. El dosier de Fase 0 deberá producir su propia evidencia con el oráculo.

## Fuera de este inventario inicial

Instalador/desinstalador, publicidad, servicios online y cualquier fórmula no confirmada no se implementan en el primer alcance. Los datos preexistentes en `%APPDATA%\HEXelon` no forman parte del producto ni se usarán como fixtures sin revisarlos y aislarlos.

## Desglose documental de la Fase 0

El detalle de la base documental estática está en `docs/especificacion/`:

- `expresiones.md` y `casos-expresiones.tsv` (catálogo, operadores y 147 casos documentales);
- `errores.md` (familias de los 216 mensajes de error y preguntas dirigidas al oráculo);
- `unidades.md` y `unidades-catalogo.tsv` (170 etiquetas y categorías probables);
- `interfaz.md` (pantallas, capturas de la ayuda y estados);
- `chart2d.md` (solo recursos estáticos y preguntas abiertas);
- `README.md` (índice y estado del aislamiento).

Son hipótesis documentales, no resultados verificados. El original sigue sin ejecutarse y la especificación no puede cerrarse hasta contar con el oráculo aislado autorizado.

## Primera campaña verificada (18-12-2026)

El oráculo aislado se ejecutó y sus datos están en `docs/oraculo/`. Hechos observados que modifican o precisan este inventario:

- El modelo numérico es Extended de 80 bits, no `f64`; la salida automática usa 15 cifras significativas y agrupación con comilla invertida. Bases binaria/hexadecimal rellenan y agrupan por bits/nibbles; octal no.
- El gestor real de funciones ofrece New, Edit, **Import, Export**, Delete, Clear math expression e Insert; Import/Export abren las pantallas online Download/Publish (corrección 18-12-2026), no un flujo local. El de variables ofrece Insert, no OK. Las capturas del CHM son antiguas.
- Las funciones de usuario se guardan en `user\fun\en\<nombre>.fun` con `def` codificado; las variables en `user\var\en\<nombre>.var` con `value` en claro. Se probó alta y llamada/uso; falta reapertura, edición, borrado, import/export y validación de nombres.
- La ayuda y el `.lng` tienen varias afirmaciones falsas o anticuadas para 6.07. La lista de pendientes de unidades, Chart 2D, historial/prompter/columna, ajustes e integraciones Windows sigue vigente.
