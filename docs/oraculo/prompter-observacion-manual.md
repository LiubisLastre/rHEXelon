# Prompter — observación manual del usuario (18-12-2026)

Capturas aportadas por el usuario en `reference/capturas-usuario/`: `prompter-01-lista-parte1.png`, `prompter-02-lista-parte2.png`, `prompter-03-con-Sin.png`. La segunda es continuación vertical de la primera; la tercera corresponde a escribir `Sin` y pulsar Espacio.

## Observado en las capturas

- Al pulsar Espacio con la expresión vacía aparece una lista desplegable de filas compactas, ordenada alfabéticamente por nombre en el tramo visible (Abs, ACos, And, ASin, ATan, AverageA, Bin, … hasta VariationsA).
- Cada fila tiene una columna izquierda de tipo en gris: `function` o `constant`.
- Las funciones se ven en negro y negrita; las constantes en verde y con formato `Nombre = valor` (p. ej. `ConstPlanck = 6.626075540404E-34`, `ElectronMassKg = 9.10938188727273E-31`, `Euler = 2.71828182845905`, `gAccel = 9.80665`, `LightSpeed = 299792458`, `NeutronMassKg = 1.67492716131313E-27`, `Pi = 3.14159265358979`, `ProtonMassKg = 1.67262158131313E-27`).
- El tramo visible contiene funciones de todas las categorías (matemáticas, lógica, bits, bases, etc.) y constantes. No se ven operadores ni variables en las capturas; el perfil no tenía variables/funciones de usuario. La lista parece incluir al menos las 41 funciones nombradas y las 8 constantes.
- Con `Sin` escrito y Espacio se ve `Sin` en la cabecera de la lista y la fila `function Sin` resaltada en azul al final del tramo visible. No se puede deducir solo de la captura si la lista está filtrada o si únicamente se selecciona la coincidencia.

## Enter sobre Sin (captura del usuario)

`prompter-04-enter-deja-Sin.png` (en `reference/capturas-usuario/`): tras escribir `Sin`, pulsar Espacio y pulsar Enter en la lista con `Sin` resaltado, la expresión quedó exactamente en `Sin`, con el cursor al final igual que antes de Espacio. No se insertaron paréntesis ni cambió la posición del cursor. El panel mostró el error en línea «uncomplete expression - lack of bracket '(' (info: 29)» y la línea de ayuda `info Sin(Angle)`. Por tanto Enter con la coincidencia ya escrita no aporta una plantilla; falta probar elegir otro elemento distinto del texto tecleado.

## Elegir Cos con el ratón (informado por el usuario)

Con la expresión vacía se abrió la lista con Espacio. Un solo clic sobre `Cos` únicamente seleccionó la fila. Un doble clic insertó `Cos` en la expresión, con el cursor al final; no añadió paréntesis. El panel mostró el error en línea «uncomplete expression - lack of bracket '(' (info: 29)» y la línea de ayuda `info Cos(Angle)`. Captura: `prompter-05-elegir-Cos.png`. Enter/doble clic insertan el nombre; la construcción de la llamada queda a cargo del usuario.

## Inserción en el cursor tras `2+`

Capturas `prompter-06-tras-2mas-espacio.png` y `prompter-07-2masAbs.png`: con la expresión `2+` (error en línea `uncomplete expression (info: 28)`), pulsar Espacio abrió la lista desplegada bajo la expresión con la fila `Abs` resaltada; la cabecera de búsqueda de la lista apareció vacía. Tras doble clic en `Abs`, la expresión quedó `2+Abs` con el cursor al final y el error cambió a falta de paréntesis `'(' (info: 29)`. Por tanto la elección se inserta en la posición actual y no sustituye el prefijo `2+`; el símbolo `+` no entra en el texto de búsqueda. El error de expresión incompleta sigue siendo visible mientras el prompter está abierto.

## Texto parcial `2+Si` y preselección

Captura `prompter-08-2masSi-preselecciona-Sign.png` e informe del usuario: con `2+Si` escrito y al pulsar Espacio, la expresión pasó a `2+Sign` y la línea de ayuda mostró `Sign(Value)`; la lista seguía mostrando todas las funciones, pero preseleccionó `Sign`. Es decir, el prompter autocompleta el token parcial con la primera coincidencia (Sign antes que Sin/SinH) sin filtrar la lista visualmente. El error en línea seguía siendo falta de paréntesis `'(' (info: 29)`. El usuario iba a comprobar Enter a continuación.

## Navegación con flechas y Enter (informado por el usuario)

Captura `prompter-09-2masRoot.png`: tras escribir `2+Si`, pulsar Espacio (autocompletó a `2+Sign`) y desplazarse con las teclas de dirección por la lista, el usuario seleccionó `Root` y pulsó Enter. La expresión quedó `2+Root`, sustituyendo el texto parcial/autocompletado por la función elegida. La línea de ayuda mostró `Root(Number[; Index])` y persistió el error falta de paréntesis `'(' (info: 29)`. Por tanto flechas cambian la fila resaltada y Enter confirma la elegida; no añade paréntesis.

## Escape cancela la autocompletación

Captura `prompter-10-escape-restaura-2masSi.png` e informe del usuario: con `2+Si` y Espacio la lista se abrió mostrando `2+Sign`; al pulsar Escape la lista se cerró y el editor volvió a `2+Si`, con el cursor al mismo lugar, listo para seguir escribiendo. El panel mostró `unknown phrase (info: 2)` y la ayuda seguía siendo `Root(Number[; Index])` de la fila previamente explorada. Es decir, la sustitución por la coincidencia preseleccionada es una vista previa cancelable; Escape restaura lo tecleado y no selecciona nada.

## Pendiente de confirmar por el usuario

1. Tras la captura 3, pulsar Enter y decir qué texto exacto se inserta en la expresión (¿`Sin()`, `Sin(`, `Sin`? ¿queda el cursor dentro de los paréntesis?).
2. Con la lista abierta, comportamiento de flechas y ratón, y de Escape (¿se cierra sin insertar?).
3. Si al escribir texto en el campo de la lista se filtra la lista o solo se mueve la selección; si filtra, por prefijo o subcadena, y qué pasa si no hay coincidencias.
4. Inserción de una constante (p. ej. Pi) y de una función sin argumentos o de variable de usuario; cómo aparecen variables/funciones definidas por el usuario.
5. Si aparece automáticamente al escribir o sólo con Espacio; qué pasa con Espacio dentro de una expresión ya iniciada y si sustituye texto seleccionado.

Hasta completar esto, solo están verificados la existencia y el aspecto de la lista; la inserción y navegación siguen sin especificar.
