# Historial, persistencia y comprobaciones de cierre de la tercera tanda

**Fecha:** 18-12-2026. Oráculo aislado 6.07; ampliación de `resultados.md`. Observaciones nuevas en `observaciones.json` (706 registros).

## 1. Persistencia de variables y funciones de usuario

Tras cerrar normalmente el original y relanzarlo desde la copia aislada, `oracle_x` volvió a dar `2.5` y `OracleAddOne(41)` volvió a dar `42`. Por tanto los archivos `.var` y `.fun` creados por la aplicación se leen en un inicio posterior. La fórmula seguía funcionando sin volver a guardarla. El perfil real no se modificó.

## 2. Historial de expresiones

- Con `OracleAddOne(41)` calculada se pulsó **Ctrl+Insert**: apareció un diálogo modal titulado «Message» con el texto «The math expression is added into the history.» y botón Aceptar. Es la confirmación de que la expresión actual se añadió.
- Se repitió con `2+3*4` (resultado 14) y la misma confirmación.
- **Ctrl+H** abrió la ventana «History of math expression» (312×258 en esta sesión). La captura propia es `capturas/historial-dos-entradas.png`. Mostró dos entradas, **la más reciente arriba**, cada una con su botón rojo de borrado a la izquierda, dos líneas (expresión y `= resultado`) y fondo crema para la primera/activa. El orden observado fue: arriba `2+3*4` / `= 14`; abajo `OracleAddOne(41)` / `= 42`.
- Al **doble clic** en la entrada antigua apareció el diálogo de confirmación: «This expression will erase existing math expression in the calculator.» con Aceptar/Cancelar. Al aceptar, el historial se cerró y la calculadora principal quedó con la expresión antigua recuperada y su resultado: `OracleAddOne(41)` → `42`. Sustituye la expresión existente, no la inserta parcialmente.
- Los controles de las entradas no se exponen individualmente en accesibilidad; se comprobaron por interacción y captura. No se probó el botón rojo de borrado por entrada, el máximo de entradas, el comportamiento al cancelar ni la recuperación de entradas guardadas en base no decimal/ángulo distinto.
- Después de guardar se creó `%APPDATA%\HEXelon\config\history.dat` (69 bytes con los dos registros de prueba). Es un archivo de texto CP1250 con líneas separadas por CRLF; en la prueba almacenó, por cada entrada y con la más reciente primero: expresión, resultado, `sysDec`, `miradaDeg` (la grafía exacta de estas dos últimas etiquetas debe verificarse en bytes: se leyó `sysDec` y `miradaDeg`/`miaraDeg`; no se fijó aún). Ejemplo de la evidencia: `2+3*4`, `14`, `sysDec`, `…Deg`, `OracleAddOne(41)`, `42`, `sysDec`, `…Deg`. Es formato propio del original; no se decide todavía si nuestro producto lo replicará. El archivo pertenece al perfil desechable y no se usará como asset.

## 3. Prompter y otros controles en esta tanda

- Se intentó abrir el prompter con Espacio tras enfocar la expresión; la ventana permaneció solo con la calculadora. No se concluye que el atajo no exista: la entrada sintética de un espacio puede haber sido absorbida por el editor. Queda pendiente abrirlo por otra vía (menú/ayuda o interacción real de teclado) y observar su lista/filtro/inserción.
- No se probó Column of numbers, ni los paneles de ajustes/idioma/teclado, ni las tres calculadoras, portapapeles, undo/redo. El menú Tools confirmó que Column of numbers está presente.
- El original se cerró normalmente tras las pruebas; no quedó proceso `hexelon.exe`.

## 4. Estado de cierre

Con esta tanda quedan verificados: expresión y modelo numérico, presentación en bases, funciones/constantes, variables y funciones de usuario (alta, llamada, persistencia), unidades, historial (alta, lista, recuperación con confirmación) y disponibilidad real del menú Tools (sin Chart 2D). Siguen pendientes antes de considerar Fase 0 exhaustiva: prompter, columna de números, ajustes y atajos restantes, edición/borrado/import/export de funciones y variables, y detalles de redondeo ya anotados. La cuenta/copia/regla temporales y los temporales de análisis ya fueron eliminados y su ausencia verificada; la config real conserva SHA-256 y fecha.
