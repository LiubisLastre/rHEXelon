# Column of numbers — observación directa por Computer Use

**Fecha:** 18-12-2026. La ventana fue abierta manualmente por el usuario sobre su instancia original 6.07 (`D:\Portable\HEXelon MAX 6\hexelon.exe`). El agente operó después esa ventana con Computer Use. Capturas propias: `reference/capturas-usuario/columna-01-vacia.png` (estado vacío aportado por el usuario) y `columna-02-tres-filas-cua.png` (calculado por el agente).

## Interfaz inicial

- Título «Column of numbers», 236×388 px en esta sesión, aparece encima de la calculadora; es una ventana independiente con File, Edit, Settings, botones con iconos de insertar/eliminar fila (sin texto), Clear, Help, una tabla de dos columnas y un campo amarillo «Result :». Barra de estado: «Angle : Degrees».
- Vacía: la primera celda de la tabla tiene el cursor, la columna derecha está vacía y el resultado visible es `0`.
- Computer Use expone el resultado inferior como un control Edit de solo lectura y la celda activa como Document; las demás celdas se observan por captura.

## Operación verificada

1. Se tecleó `5` en la primera fila. Tras pulsar Enter, la celda izquierda se normalizó a `+5` (la herramienta añade el operador + inicial), la derecha mostró `=5` y el resultado inferior `5`.
2. En la segunda fila se escribió `/2` y se pulsó Enter. Fila: `/2`, derecha mostró `=2`, resultado inferior `2.5`. La columna derecha muestra el **valor de la expresión de la fila sin aplicar aún el operador inicial** (aquí el operando 2), no el acumulador parcial; el resultado inferior sí aplica el operador sobre el acumulador. Lo confirma la prueba posterior `*5`: derecha `=5`, Result `50` tras `+10`.
3. En la tercera fila se escribió `+sin(45)*100` (minúsculas aceptadas) y se pulsó Enter. Con el ángulo en grados que anuncia la barra de estado, la derecha mostró `=70.710678`, el resultado final pasó a `73.210678` = 5/2 + 70.710678. La fila con función trigonométrica respeta el ángulo activo y la evaluación de expresiones.
4. El botón **Clear** vació todas las filas de prueba y devolvió el resultado a 0; en esa interacción no apareció confirmación modal. Después se cerró la ventana con su botón de cerrar, dejando la calculadora como estaba. No se guardó ningún dato de estas filas.

## Menú Settings, operador por omisión y ángulo (segunda operación Computer Use)

La ventana se abrió de nuevo manualmente por el usuario y el agente la operó por accesibilidad. Los MenuItem de esta ventana sí admiten `ExpandCollapse.Expand`.

- **Settings → Angle:** opciones `Angle : Degrees` (marcada inicialmente), `Angle : Radians`, `Angle : Grads`. Se cambió a Radians; la barra de estado pasó a «Angle : Radians». Se añadió la fila `+sin(90)`: la derecha mostró `=0.89399666` y el resultado inferior pasó de 50 a `50.89399666`. Al restaurar Degrees, la misma fila se recalculó como `=1` y el resultado a 51. Confirma que la herramienta reevalúa las filas trigonométricas al cambiar el ángulo y usa el modo elegido en esa ventana. Captura: `reference/capturas-usuario/columna-03-opciones-avanzadas-cua.png` (en radianes). Se restauró Degrees.
- **Settings → Default operator:** submenú con `+ addition` (marcada inicialmente), `- subtraction`, `* multiplication`, `/ division`. Se cambió a multiplication y se borraron las filas. Con `+10` en la primera fila (Result10) y `5` sin operador inicial en la segunda, la celda izquierda se normalizó a `*5`, la derecha mostró `=5` y el Result inferior `50`. Se restauró `+ addition`.
- **Fila deshabilitada:** tras las filas `+10` y `*5` (Result50), se añadió `;+100`. La fila quedó en gris, su columna derecha vacía y el Result no cambió (50). Por tanto `;` al inicio deshabilita toda la fila.
- Después se restauraron `+ addition` y `Angle : Degrees` (la fila trigonométrica pasó a `=1`, Result51), se pulsó Clear (ventana vacía) y se cerró. Los ajustes de la ventana parecen de sesión/instancia; no se verificó si se guardan para próximas aperturas.

## Edición de filas, insertar/eliminar y error (tercera operación Computer Use)

Con la ventana reabierta por el usuario (estado inicial Angle: Degrees y Result0), el agente introdujo `+10`, `/2`, `+7`: Result=12. Hizo clic en la segunda fila y pulsó F2: la celda entró en edición con el texto `/2` seleccionado; al teclear `*3` y Enter la fila quedó `*3`, la columna derecha `=3` y el Result se recalculó a 37. Por tanto editar una fila intermedia recalcula las siguientes en cascada. Sin F2, un clic sobre la celda existente solo la selecciona.

- Botón de icono izquierdo (tabla con flecha azul): seleccionada la segunda fila, insertó una fila vacía **debajo** de ella y dejó el cursor en la nueva. Al teclear `+5` y Enter quedaron `+10`, `*3`, `+5`, `+7` y Result=42.
- Botón de icono derecho (tabla con flecha roja): seleccionada la fila `+5`, la eliminó y recalculó Result=37. Es decir, elimina la fila actualmente seleccionada.
- Error: en la cuarta fila se escribió `+1/0`. Quedó en **rojo**, su columna derecha quedó vacía y el campo Result mostró el texto `error`; no apareció diálogo modal. Evidencia: `reference/capturas-usuario/columna-04-filas-editadas-cua.png` y `columna-05-error-fila-cua.png`.
- Clear volvió a vaciar todas las filas (Result0) y se cerró la ventana. El original quedó sin filas de prueba.

## Pendiente

- Atajos de teclado de los dos botones de fila; comportamiento de Insert/Remove en primera y última fila, sin selección o con fila vacía.
- Otros tipos de error (sintaxis, funciones, dependencia de variables), filas vacías intercaladas y persistencia de las filas/ajustes al cerrar y reabrir.
- Límite de filas, pegado, guardado/apertura si lo hubiera, y si el resultado puede llevarse a la calculadora.
- Cambio de ángulo desde Settings o barra de estado (solo se observó Angle: Degrees).

Esta ficha acredita los puntos descritos; otros comportamientos no probados no se declaran especificados. La evidencia de estas operaciones es la propia ejecución interactiva del agente sobre la instancia del usuario, registrada aquí y en las capturas referenciadas.
