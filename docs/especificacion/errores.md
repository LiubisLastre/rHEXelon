# Errores y límites — pistas del archivo de idioma

**Estado:** análisis estático de las 216 entradas de `[Errors]` de `english.lng`. La primera campaña con el oráculo ya reprodujo varios de estos errores (división por cero, dominios, aridad, bases, bits, etc.) y otros mensajes resultaron inalcanzables en casos aparentemente cubiertos por ellos (por ejemplo, índices negativos de `Root` que la ayuda ejemplifica y el `.lng` parecía prohibir). Que exista un mensaje no demuestra que su camino sea alcanzable ni que se muestre con ese texto. Aquí se resumen las pistas; resultados observados en `../oraculo/resultados.md`.

## 1. Grupos observados

| Clave(s) aproximadas | Foco | Lo que sugiere |
|---|---|---|
| 001–004, 013–032, 116–120 | Sintaxis y expresión incompleta | Falta de fórmula, frases desconocidas tras `(`, `;`, operador, constante o número; paréntesis sin cerrar; número o paréntesis incompletos. Hay varios mensajes parecidos con matices que solo el oráculo puede distinguir |
| 005–010, 030–032, 113–127 | Números en base distinta de decimal | Indicaciones para introducir dígitos binarios/octales/hexadecimales; carácter inaceptable; número incorrecto o demasiado largo. Los mensajes 124–126 declaran máximo de 128 caracteres para la entrada en base 2, 8 y 16 |
| 035–043 | Nombres de funciones/variables de usuario | Nombre inválido, colisión con función integrada, variable global u otra función de usuario; variables duplicadas o no usadas; elemento incorrecto tras variable |
| 044, 025, 033–034 | Desconocido / sin texto | No hay especificación útil; investigar si son alcanzables |
| 045–052 | Rango aritmético | Suma, resta, multiplicación, división, exponenciación, porcentaje y factorial con resultado o valor fuera de rango. División por cero (046). El modelo numérico tiene límites observables, no es ilimitado |
| 053–054 | Paréntesis vacíos y `;` mal situado | Casos sintácticos adicionales |
| 055–093 | Argumentos y dominio de trigonométricas, hiperbólicas, raíces, logaritmos, `Abs`, `Exp` | «Sin número»/«demasiados números» por función; resultado fuera de rango; `ASin`/`ACos` fuera de [−1,1]; neperianos y logaritmos de número no positivo; `LogN` exige base >1; `TanH` con rango; etc. No todos los mensajes cubren cero y negativos por igual |
| 094–103 | Potencia, raíz, logaritmo | Base cero con exponente negativo; base negativa con exponente no entero; índice de raíz negativo, ±1 o par con base negativa; «base negativa para raíz cúbica»; logaritmo con primer número no positivo; base de logaritmo ≤1. Algunos límites contradicen ejemplos de la ayuda y deben probarse |
| 096, 211 | Tangente | Dos mensajes distintos: resultado fuera de rango y tangente que «no existe» para un valor. Probar 90°, 270°, π/2, 3π/2, modo graduado/grad y valores próximos |
| 104–109 | `Mod` y `AverageA` | Pocos/demasiados argumentos, división por cero de `Mod`, resultado de media fuera de rango. Hay que probar dominio y redondeo de `Mod` |
| 110–112 | Funciones de usuario | Pocos/demasiados números, función que no requiere parámetros, nombre incorrecto, descripción de más de 255 caracteres (128) |
| 129–156 | Combinatoria | Recuentos de argumentos, positividad, objetos elegidos > totales, repeticiones > total o suma > total, resultados fuera de rango. Hay copias/erratas del texto en distintos mensajes; la condición exacta (por ejemplo ≥ frente a >) se prueba con valores límite |
| 157–159 | Salida en binario/hexadecimal/octal | Un resultado que no se puede convertir a la base solicitada; relacionado con fraccionarios/científicos, signo y rango |
| 160–173 | Lógica | `If`, `And`, `Or`, `Not`: número de argumentos y exigencia de que el valor sea exactamente 1 (verdadero) o 0 (falso) |
| 174–178 | `Int`, `Div` | Argumentos; divisor cero en `Div` |
| 179–210 | Operaciones de bits | Argumentos, requisito de entero, operandos/desplazamientos/resultados fuera de rango. `BitLeft`/`BitRight` mencionan desplazamiento negativo; varias operaciones comparten las mismas familias de error |
| 212–215 | `LinesAngle` | Argumentos faltantes o sobrantes, parámetros incorrectos y dos puntos de una misma recta con coordenadas iguales |

## 2. Consecuencias para el diseño futuro (sin elegir aún el tipo numérico)

1. Los errores de rango aparecen hasta en operadores aritméticos básicos. Hay que descubrir cotas y si el redondeo a la precisión del tipo convierte o no un resultado en «fuera de rango».
2. La lógica solo admitiría 1 y 0 como valores válidos; falta comprobar si `And`/`Or` evalúan perezosamente y si `If` exige 0/1 estricto o admite cualquier distinto de cero.
3. Las operaciones de bits parecen trabajar con enteros; falta el ancho y el tratamiento de complemento a dos (el ejemplo `BitNot(234)=-235`).
4. Las entradas explícitas en otras bases tienen un límite declarado de 128 caracteres; no implican que el resultado quepa en un entero de 64 bits.
5. Los nombres de usuario tienen validaciones adicionales: variables duplicadas o no usadas, colisiones con integradas/globales. Hay que observar cuándo se valida (al guardar, al evaluar) y qué ocurre al renombrar.
6. Algunos textos dicen «demasiados» donde se esperaría «pocos» (por ejemplo el rango de 055–076 alterna); es una señal más de que no conviene derivar la lógica de los mensajes.

## 3. Tandas mínimas de contraste con el oráculo

- **Sintaxis:** vacío, solo espacios, `1+`, `(1`, `1)`, `()`, `Sin`, `Sin()`, `Sin(1;2)`, `Sin(1`, `LogN(4)`, `LogN(4;3;2)`, `3(4)`, `2Pi`, `Sin 45`, `1,2,3`, `1..2`, `1e`, `Hex()`, `Hex(G)`, `Hex(ff)`, `Hex(FF1A)`, `Bin(102)`, `Oct(8)`.
- **Cotas:** 127/128/129 caracteres en Bin/Oct/Hex; descripciones de 255/256; enteros grandes; resultados que rozan el límite; factoriales altos; potencias enormes/ínfimas.
- **Dominios:** `Log*(0)`, `Log*(-1)`, `LogN` con base ≤0, =0, entre 0 y 1, =1; `Exp` con positivos y negativos grandes; raíces con índice 0, ±1, negativos pares/impares, base 0 y negativa; potencias `0^0`, `0^-1`, `(-8)^(1/3)`, `(-2)^2.5`; tangente en singularidades.
- **Lógica:** `If` con 0/1/2/−1/fracciones/otra expresión, rama no escogida con error, anidamiento; `And`/`Or` con valores no booleanos y número variable de argumentos.
- **Bits:** operandos decimales con fracción, negativos, cero, límites; `BitLeft/Right` con desplazamiento negativo, cero, enorme; resultados con signo.
- **Errores de usuario:** nombres vacíos, con acento, dígito inicial, >32; variable que colisiona; función con variable no usada; redefiniciones; descripción >255. Registrar el texto propio que corresponda, no copiar el original.

## 4. Presentación del error

La ayuda y las capturas muestran el mensaje en una línea bajo la expresión, posiblemente con indicación de posición o firma. Hay códigos de error para distintas etapas de una entrada incompleta; el historial de 6.00 menciona comprobación sin retardo. Queda por medir:

- si la expresión incompleta se considera error visible o estado normal de edición;
- qué error gana cuando hay varios y cómo cambia al añadir caracteres;
- cómo se marca la posición exacta (cursor, subrayado, color);
- si el resultado anterior permanece o se borra ante error;
- si el texto de error se localiza con el idioma activo y qué longitud/presentación tiene.

Los textos visibles de nuestra aplicación serán propios. Las claves numéricas anteriores solo sirven para localizar la evidencia en la referencia local.
