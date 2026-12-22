# Especificación de expresiones — base documental

**Estado:** base documental extraída de la ayuda y del archivo de idioma el 18-12-2026. El oráculo aislado **ya se ejecutó en una primera campaña**; sus resultados y matices están en [../oraculo/resultados.md](../oraculo/resultados.md). Las secciones 1–5 conservan la hipótesis documental y sus preguntas; la sección 6 resume el contraste. El banco documental de `casos-expresiones.tsv` no es el banco verificado: este está en `../oraculo/casos-verificados.tsv`.

Fuentes: ayuda inglesa 6.07 (temas «General information», «Functions», «List of build-in functions» y fichas individuales) y `english.lng` sección `[Functions]`. Cuando ambas fuentes dicen lo mismo se indica «H+L».

## 1. Léxico y escritura

| Tema | Lo que dicen las fuentes | Estado |
|---|---|---|
| Números | Se documentan reales, notación científica (`10E3` en el historial de cambios; constantes como `E-31`) y fracciones sin cero inicial (`,5` desde 6.06). | Confirmar aceptación y grafía exacta con el oráculo |
| Separador decimal | Los ejemplos de la ayuda inglesa mezclan `.` y `,`; el historial menciona compatibilidad con la configuración regional y el archivo de idioma usa comas en muchos ejemplos. El teclado principal muestra tecla decimal. | **Pendiente crítico:** probar con la configuración regional aislada; no asumir que ambos sean equivalentes |
| Agrupación de miles | El resultado puede agrupar dígitos y el separador es configurable. Aparece en ajustes generales y en el historial de cambios. | Determinar si el separador se acepta también al entrar y cómo afecta a octal/hexadecimal |
| Enteros en otras bases | `Bin(texto)`, `Oct(texto)` y `Hex(texto)` convierten a valor numérico. `Hex` usa `A-F`; los ejemplos usan mayúsculas. | Probar minúsculas, signos, ceros a la izquierda, dígitos inválidos y longitud |
| Paréntesis y separador de argumentos | Paréntesis para agrupar y `;` entre argumentos: `LogN(4;3)`. | Confirmar si se toleran espacios y comas como separador |
| Nombres de funciones y variables de usuario | Máximo 32 caracteres; `A-Z`, `a-z`, `0-9`, `_`; deben empezar por letra. Las funciones integradas no se pueden redefinir. | Confirmar si la implementación distingue mayúsculas y cómo resuelve colisiones |
| Espaciones y saltos | No documentados. El editor es de una expresión; se permiten saltos visuales en pantallas de ejemplo. | Probar espacios, tabuladores y saltos de línea |
| Multiplicación implícita | No aparece en la gramática documentada; solo `*`. | Probar si `2(3)`, `2Pi` o `(2)(3)` son válidos o error |

## 2. Operadores y formas operadoras

Las trece formas que el archivo de idioma describe como operadores u operadores con descripción propia son las siguientes. La ayuda y el `.lng` no publican una tabla de precedencia y asociatividad; el historial 6.05 solo dice que cambió la prioridad de las comparaciones.

| Forma | Sintaxis documentada | Semántica documentada | Ejemplos documentados y avisos |
|---|---|---|---|
| `+` | `a+b` | Suma de reales; también suma unaria en `3+-1=2` | `2+1=3`, `2,6+1,4=4` |
| `-` | `a-b`, prefijo negativo | Resta y signo negativo | `5--3=8`, `-5--3=-2` |
| `*` | `a*b` | Producto | `3*5=15`, `3*0=0` |
| `/` | `a/b` | Cociente; divisor distinto de cero | `8/2=4`, `8/-2=-4`; `2/0` es error |
| `^` | `base^exponent` | Potenciación | `2^3=8`, `2^-3=0,125`; base cero/negativa y exponente tienen restricciones en los mensajes de error |
| `%` | `number%` (postfijo) | Convierte a porcentaje dividiendo por 100; **no es el resto** | `5%=0,05`, `100%=1`; el resto se obtiene con `Mod` |
| `!` | `number!` (postfijo) | Factorial | `4!=24`, `0!=1`, `1!=1`; la ficha dice entero ≥0 pero también da `4,5!=24` y error para `-2!` |
| `<`, `>`, `==`, `<>`, `<=`, `>=` | `a op b` | Devuelven 1 o 0 | `2<3=1`, `4==4=1`, `4<>3=1`, `3<=3=1`, `5>=5=1` |

Preguntas que exigen oráculo, no suposición:

1. Orden exacto de `+ -`, `* /`, `^`, prefijos, postfijos `!` y `%`, y comparaciones. En particular `-2^2`, `2^3^2`, `2^-3`, `2^-3!`, `50%+2`, `2+50%`, `2^50%`, `3!^2`, `2*3!`.
2. ¿`^` es asociativa por derecha o por izquierda? ¿La resta y división son por la izquierda? ¿Se pueden encadenar comparaciones (`1<2<3`)?
3. ¿Cómo se comportan potencias con cero o base negativa y exponentes fraccionarios? Los mensajes de error distinguen varios casos.
4. ¿`!` trunca la parte fraccionaria (el ejemplo `4,5!=24` sugiere que sí) o es una errata? ¿Qué rango admite y qué ocurre al pasar el límite?
5. ¿`%` se aplica a literales, expresiones entre paréntesis, resultados de `^` o funciones? ¿Cómo interactúa con la suma?
6. ¿Los operadores unarios `+` y `-` encadenados están todos permitidos? ¿El signo negativo forma parte del número o es un operador?
7. ¿Se admite una expresión vacía, un punto final (`1.`), notación `.5`, `1E3`, `1e+3`, `1E-3`, `1E3.5`, nan/inf como texto?

## 3. Catálogo de funciones y constantes

La ayuda lista 41 funciones nombradas y 8 constantes. Se incluyen aquí las 49 entradas. Los nombres se transcriben tal como aparecen en inglés; en particular `AverageA` lleva dos aes finales.

### 3.1 Funciones matemáticas, lógica y utilidades

| Nombre | Firma documentada | Reglas, límites y ejemplos documentados |
|---|---|---|
| `Abs` | `Abs(Value)` | Valor absoluto real ≥0. `Abs(-1)=1`. |
| `Sign` | `Sign(Value)` | −1 si negativo, 1 si positivo, 0 si cero. `Sign(-5)=-1`. |
| `Int` | `Int(Value)` | Parte entera, al parecer truncando hacia cero: `Int(2,7)=2`, `Int(-2,7)=-2`. Probar negativos y valores enormes. |
| `Exp` | `Exp(Value)` | `e^Value`. `Exp(1)=2,71828182845904524`. |
| `Ln` | `Ln(Value)` | Logaritmo natural; documenta `Value>0`. `Ln(2)=0,693147180559945309`. Probar 0 y negativos. |
| `Log10` | `Log10(Value)` | Logaritmo decimal; documenta `Value>0`. `Log10(0,5)=-0,301029995663981195`. |
| `Log2` | `Log2(Value)` | Logaritmo binario; documenta `Value>0`. `Log2(3)=1,58496250072115618`. |
| `LogN` | `LogN(number;base)` | Número >0; base >1 según la ficha. `LogN(4;3)=1,26185950714291487`. Probar los límites y la relación con `Ln`. |
| `Sin`, `Cos`, `Tan` | `Sin(angle)` etc. | Interpretan el ángulo según el modo activo: grados, radianes o grados centesimales. `Sin(45)` documenta 0,70710678 grados, 0,85090352 radianes y 0,64944805 grad. `Tan(45)=1` en grados. Probar ángulos singulares: 90°, 180°, 270°, Pi/2, etc. |
| `ASin`, `ACos`, `ATan` | `ASin(x)` etc. | Devuelven el ángulo en el modo activo. Dominio documentado de `ASin`/`ACos`: [−1,1]. `ASin(1)=90` grados; `ATan(1)=45` grados. Probar los bordes y fuera de dominio. |
| `SinH`, `CosH`, `TanH` | `SinH(Value)` etc. | Hiperbólicas; la ayuda no indica que dependan del modo angular. `SinH(2)=3,62686040784701877`, `CosH(2)=3,76219569108363146`, `TanH(2)=0,964027580075816884`. |
| `Root` | `Root(number[;index])` | Índice omitido = raíz cuadrada. Documenta raíces de índice impar con número negativo y ejemplos de índice negativo: `Root(-8;3)=-2`, `Root(-8;-3)=-0,5`, `Root(8;-3)=0,5`. Hay mensajes de error sobre índice negativo que parecen contradecir estos ejemplos. |
| `Mod` | `Mod(dividend;divisor)` | Resto de una división real; divisor no nulo. `Mod(11;4)=3`. Probar dividendos negativos, decimales, divisor mayor que dividendo y redondeo. |
| `Div` | `Div(dividend;divisor)` | «División sin resto»; los ejemplos incluyen divisores fraccionarios: `Div(8;4)=2`, `Div(5;2,5)=2`, `Div(5;2,6)=1`, `Div(-9;4)=-2`. Comprobar si equivale a truncar el cociente y qué pasa con cero. |
| `AverageA` | `AverageA(n1[;n2;...])` | Media aritmética; un solo argumento devuelve ese número. `AverageA(1;2;3)=2`. Probar cero argumentos y exactitud de la división. |
| `If` | `If(condition;number1;number2)` | Elige el primer valor si la condición es 1 y el segundo si es 0. `If(1==1;10;20)=10`, `If(1>2;10;20)=20`. No está documentado si evalúa perezosamente las ramas o si acepta condiciones distintas de 0/1. |
| `And` | `And(n1;n2[;n3;...])` | Conjunción lógica: 1 si todos son 1; 0 en otro caso. Documenta al menos dos argumentos. |
| `Or` | `Or(n1;n2[;n3;...])` | Disyunción lógica: 1 si al menos uno es 1; 0 si todos son 0. `Or(1;0;0;0;0)=1`. |
| `Not` | `Not(value)` | Invierte 0↔1. `Not(1)=0`, `Not(0)=1`. |

### 3.2 Combinatoria y geometría

| Nombre | Firma documentada | Reglas, límites y ejemplos documentados |
|---|---|---|
| `Combinations` | `Combinations(n;k)` | Combinaciones sin repetición; `n!/(k!·(n−k)!)`; los fraccionarios se convierten a entero. Ejemplos `Combinations(10;3)=120`, `Combinations(8;2)=28`. La ayuda dice «n mayor que k» y el `.lng` dice `n≥k`: probar igualdad. |
| `CombinationsA` | `CombinationsA(n;k)` | Combinaciones con repetición; `(n+k−1)!/(k!·(n−1)!)`; `CombinationsA(10;3)=220`. También hay que probar si admite n=k. |
| `Permutations` | `Permutations(n)` | Permutaciones sin repetición; `n!`; entero resultante ≥1. `Permutations(5)=120`. |
| `PermutationsA` | `PermutationsA(n[;repeticion1;repeticion2;...])` | Permutaciones con repetición; `n!/(k1!·k2!·…)`; convierte a enteros; n≥suma de repeticiones. `PermutationsA(18;5;3;4)=370507737600`, `PermutationsA(11;2;2;2)=4989600`. Probar sin repeticiones, suma igual, suma mayor y exceso. |
| `Variations` | `Variations(n;k)` | Variaciones sin repetición; `n!/(n−k)!`; entrada convertida a entero. `Variations(4;2)=12`, `Variations(9;4)=3024`. Hay discrepancia entre `n>k` y `n≥k`. |
| `VariationsA` | `VariationsA(n;k)` | Variaciones con repetición; `n^k`; `VariationsA(4;2)=16`, `VariationsA(6;2)=36`. Probar límites de rango del resultado. |
| `LinesAngle` | `LinesAngle(Ax;Ay;Bx;By;Cx;Cy;Dx;Dy)` | Ángulo entre las rectas AB y CD, expresado en el modo angular activo. Ejemplo de la ficha: `LinesAngle(-2;0;2;-2;-2;-1;2;2)` documenta 63,434948822922 grados, 1,10714871779409 radianes y 70,4832764699133 grados centesimales. El `.lng` muestra otro ejemplo con resultado 37,74 grados. Probar rectas paralelas, coincidentes, verticales y orientación. |

### 3.3 Conversión de base y operaciones de bits

| Nombre | Firma documentada | Reglas y ejemplos documentados |
|---|---|---|
| `Bin` | `Bin(BinValue)` | Convierte un texto binario a número decimal. `Bin(01)=2`, `Bin(1111)=15`. |
| `Oct` | `Oct(OctValue)` | Texto octal a número decimal. `Oct(7)=7`, `Oct(10)=8`. |
| `Hex` | `Hex(HexValue)` | Texto hexadecimal a número decimal. `Hex(F)=15`, `Hex(FF)=255`, `Hex(10)=16`. El historial 6.06 menciona la corrección de un fallo con `Hex(FF1A)`. |
| `BitAnd` | `BitAnd(n1;n2)` | AND bit a bit; `BitAnd(234;134)=130`. La ficha de ayuda muestra además `BitAnd(21;13)=5`: son ejemplos distintos, no contradictorios. |
| `BitOr` | `BitOr(n1;n2)` | OR inclusivo bit a bit; `BitOr(234;134)=238`. |
| `BitXor` | `BitXor(n1;n2)` | XOR bit a bit; `BitXor(234;134)=108`. |
| `BitNot` | `BitNot(number)` | NOT bit a bit; `BitNot(234)=-235`, compatible con complemento a dos de ancho no acotado. |
| `BitLeft` | `BitLeft(value;offset)` | Desplazamiento a izquierda; `BitLeft(7;1)=14`. Hay errores para desplazamiento negativo. |
| `BitRight` | `BitRight(value;offset)` | Desplazamiento a derecha; `BitRight(8;1)=4`. Hay errores para desplazamiento negativo. |

Pendiente de las operaciones de bits: rango de valores, comportamiento con fracciones, negativos en desplazamientos y si el resultado se limita a 32/64 bits.

### 3.4 Constantes integradas

Valores **tal como los imprime la ayuda inglesa**, con coma decimal; sirven de expectativa documental, no de verdad numérica interna.

| Nombre | Valor documentado | Nota |
|---|---|---|
| `Pi` | `3,14159265358979324` | Proporción circunferencia/diámetro |
| `Euler` | `2,71828182845904524` | Número de Euler |
| `LightSpeed` | `299792458` | m/s |
| `gAccel` | `9,80665` | m/s² |
| `ConstPlanck` | `6,626075540404E-33` | J·s (la ayuda escribe `[J*s]`/`[J*sek]`) |
| `ElectronMassKg` | `9,10938188727273E-31` | kg |
| `NeutronMassKg` | `1,67492716131313E-27` | kg |
| `ProtonMassKg` | `1,67262158131313E-27` | kg |

El archivo de idioma no publica valores numéricos de varias constantes; la ficha de ayuda sí lo hace en seis de ellas. Habrá que comprobar la cifra interna y la presentación. Los nombres de constantes se usan sin paréntesis.

## 4. Evaluación, errores y presentación

- El historial de la versión 6.00 dice que la expresión se puede escribir «signo a signo» y que los errores se comprueban sin retardo, mostrando posición y descripción. Hay 216 textos en `[Errors]`; deben clasificarse por entrada (incompleta, sintaxis, dominio, rango, resultado, nombre de usuario, etc.).
- La ayuda documenta errores de: número fuera de rango, división por cero, dominio de logaritmos y trigonométricas inversas, restricciones de potencias y raíces, cardinalidad de funciones, nombres duplicados, variables no usadas, argumentos de más o de menos, etc. El comportamiento de `0^0`, `0!`, `0/0`, `Mod(x;0)`, `Root(0;n)`, `Ln(0)` no está claro sin ejecutar.
- `If` es candidato a evaluación perezosa o a evaluación de ambas ramas con error. `And`/`Or` podrían evaluar todos los argumentos. **No asumir cortocircuito.**
- Las funciones `Bin`/`Oct`/`Hex` son especiales sintácticamente (su argumento se lee como texto en otra base), por lo que no necesariamente siguen las mismas reglas de evaluación que una función numérica.
- Resultado: admite binario, octal, decimal y hexadecimal; solo decimal para fraccionarios y científicos. La cantidad de decimales, redondeo, ceros a la derecha, separador de miles, notación científica y signo de cero están por medir.
- Modos angulares iniciales en la configuración revisada: `d` (grados) para las tres calculadoras. Los valores guardados son `AngleN`, `NumSysN`, `MemoryN`, `DigitGroupN`, `DigitCountN`; no se conoce aún el rango válido de cada uno.
- Los mensajes de error y los textos de interfaz definitivos serán propios; lo que se estudia es su semántica, posición y condición de aparición, no copiar cadenas del original.

## 5. Casos documentales

`casos-expresiones.tsv` transcribe los ejemplos de la ayuda que se usaron para este resumen. El campo `modo` solo se rellena cuando la fuente lo hace explícito; `estado` será siempre `documental, sin ejecutar` hasta que exista una observación aislada. Las entradas con coma decimal se conservan como las escribe la fuente para no normalizar en silencio. Las erratas evidentes se anotan, no se corrigen sin prueba.

## 6. Contraste con el oráculo y lo que falta

La primera campaña confirmó, entre otros puntos, que el original no usa `f64` sino punto flotante extendido de 80 bits; que `^` es asociativa por la izquierda y los postfijos ligan más fuerte; que ambos separadores decimales se aceptan; que `-2^2=4`; que las ramas de `If` se evalúan ambas; y que las salidas en base tienen reglas propias de relleno y agrupación. El detalle con ejemplos está en [../oraculo/resultados.md](../oraculo/resultados.md) y los datos en `../oraculo/`.

Preguntas de las secciones 1–4 aún abiertas: igualdad de redondeo en empates, subnormales, rango exacto de `DigitCount`, comportamiento de edición/selección, fronteras de varias funciones y exactitud del modelo extendido más allá de los residuos observados. Las secciones anteriores se conservan como evidencia de lo que decía la ayuda, no como sustituto del resultado observado cuando ambos difieren.
