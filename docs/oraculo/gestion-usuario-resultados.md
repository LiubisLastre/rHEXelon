# Gestión de funciones y variables de usuario — pruebas interactivas (18-12-2026)

Instancia original 6.07 abierta por el usuario (`D:\Portable\HEXelon MAX 6\hexelon.exe`), operada con Computer Use en su mayor parte mediante controles accesibles. Se partió de `%APPDATA%\HEXelon\user` sin funciones ni variables guardadas (solo `colofnum/en/numbers.dat`).

## Corrección importante a la observación anterior

En la primera campaña solo se leyeron las etiquetas de los botones **Import** y **Export** del gestor y se concluyó erróneamente que eran flujos locales. Al pulsarlos ahora:

- **Export** no abre un guardado local: abre `tabUpload`, con rótulo **Publish functions**, una tabla (Function name, Variables, Description) con la función seleccionada, y botones **Publish**, **Cancel**, **Help**.
- **Import** no abre un selector de archivos: abre `tabDownload`, con rótulo **Download functions**, campo de búsqueda, catálogo de muchas funciones (p. ej. `Absolute_Humidity (r,tc)`), detalles y botones **Download**, **Cancel**, **Help**.

No se pulsaron Publish ni Download: son los flujos online en inglés que D-004 deja fuera del alcance inicial. Se cancelaron ambos y no se observó transferencia de red. Debe corregirse el inventario previo: la UI real sí rotula sus botones Import/Export, pero éstos conducen a las pantallas de descarga/publicación; no se encontró por esta vía un import/export local de archivos. No se investigó si existe otra vía local (línea de comandos, arrastre, copia manual de `.fun`).

## Funciones: New y Save

F2 abrió **Functions and constants** (560×531). En el estado de lista hay New, Edit, Import, Export, Delete, Insert, Cancel, Help y casilla Clear math expression. El campo de filtro contenía `sin` (estado persistente de la instancia); el botón User's mostró solo lo del usuario. Los botones New y Edit abren un formulario dentro de la misma ventana.

- **New** abrió `tabNew`, rótulo New function. Campos: Function name, Variables for function, Formula (editor con barra), Author name/e-mail (inicialmente `unknown`) y Description. Se rellenó función `ZzTest123`, variable `x`, fórmula `x+1`. Save volvió a la lista con la función seleccionada y los botones Edit/Export/Delete/Insert habilitados.
- Archivo creado `%APPDATA%\HEXelon\user\fun\en\ZzTest123.fun` (121 bytes), texto (comentarios con ©):
  ```
  ; HEXelon © Function File
  ; http://www.HEXelon.com
  hex="6.07"
  var="x"
  def="v0t23#1"
  aut="unknown"
  pub="0"
  des=""
  ```
  El nombre de la función no está en el contenido: se deriva del nombre del archivo. `def` está codificado (no se descifró); `x+1` produjo `v0t23#1`.
- **Insert** cerró el gestor y colocó solo `ZzTest123` en la expresión, sin paréntesis; la línea info mostró `ZzTest123(x)` y el error falta de paréntesis `'('` (info 27). El foco tras Insert quedó en el campo de memoria; hubo que hacer clic en la expresión y añadir `(41)`. Entonces `ZzTest123(41)` dio **42**.

## Funciones: Edit, Delete y reacción en la calculadora

- **Edit** abrió `tabEdit` en la misma ventana. El nombre de la función se muestra en un campo amarillo fijo (no expuesto como Edit editable); sí son editables Variables, Fórmula, Autor y Descripción. Se cambió el autor a `Tester` y la fórmula `x+1` → `x+2`, y Save volvió a la lista con los detalles actualizados.
- El archivo pasó a 120 bytes: `def="v0t23#2"`, `aut="Tester"`, resto igual. El nombre `ZzTest123` no cambió; el formulario Edit no permitió renombrar la función (no se probó otro mecanismo como copiar el archivo).
- Con la calculadora aún mostrando `ZzTest123(41)`, tras cerrar el gestor con Cancel el resultado se recalculó automáticamente de 42 a **43**. Editar la definición afecta a la evaluación siguiente de la expresión existente.
- **Delete** sobre la función seleccionada la eliminó inmediatamente, sin confirmación ni modal. La lista quedó vacía y el archivo `ZzTest123.fun` desapareció. Al cerrar el gestor, la expresión `ZzTest123(41)` pasó a rojo con `unknown phrase (info: 2)` y sin resultado. Se vació la expresión a continuación.

## Variables: New, Edit/Rename, Insert y Delete

F3 abrió **Variables of user** (337×304). Lista con columnas Variable name y Value; botones New, Edit, Delete, Insert, Cancel, Help. Hasta pulsar New o Edit, los campos inferiores Nombre y Valor y el botón Save están deshabilitados.

- **New:** se habilitaron Variable name, Value y Save. Se introdujo nombre `zz_var_prueba` y valor `2.5`; Save añadió la fila a la lista y deshabilitó de nuevo los campos. Archivo `%APPDATA%\HEXelon\user\var\en\zz_var_prueba.var` (64 bytes), texto CP1252 con comentarios © y `value=2.5`.
- **Edit:** abrió los campos inferiores cargados y ambos editables (nombre seleccionado). Se cambió a `zz_var_editada` y `7.25`; Save actualizó la fila. El archivo antiguo desapareció y quedó `zz_var_editada.var` (65 bytes) con `value=7.25`: renombrar una variable sí cambia el nombre del archivo y mueve el dato.
- **Insert** con la variable seleccionada cerró el gestor y dejó la expresión exactamente en `zz_var_editada`, con resultado **7.25**. No se probó Insert en mitad de una expresión en esta tanda.
- **Delete** eliminó la variable seleccionada inmediatamente, sin confirmación. Lista vacía y archivo borrado. Al cerrar el gestor, la expresión `zz_var_editada` quedó en rojo con `unknown phrase (info: 2)`; se vació la expresión.

## Estado final y límites

No quedaron funciones ni variables de prueba: `%APPDATA%\HEXelon\user` vuelve a contener solo `colofnum/en/numbers.dat`. Se borró la copia temporal `_ZzImported.fun`; no se llegó a importar. La calculadora quedó abierta, con la expresión vacía y el mensaje habitual de falta de fórmula. La personalización manual de teclado del usuario se conservó (`keyboard.ini` SHA-256 `6904D12A9C9149F94110AD648938D2640B611DDA67003C66FB1AC11BE409671F`).

No se probaron: validación de nombres duplicados o inválidos; errores de sintaxis en fórmulas durante Save; varias variables o funciones; binomio función→variable eliminada; persistencia tras reinicio de estas altas (ya hay evidencia previa de persistencia de usuario en la primera campaña); límites de longitud; importación local real; ni Publish/Download online (fuera de alcance). La evidencia de esta ficha es la interacción registrada en esta sesión; las capturas de los estados principales se conservan en las referencias de CUA de la sesión, sin nuevos assets del producto.
