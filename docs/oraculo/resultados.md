# Resultados del oráculo aislado — primera campaña

**Fecha:** 18-12-2026. **Fuente:** `hexelon.exe` original 6.7.0.8, SHA-256 `78F15B6C38A76DCCD19F9E15B7CED319857DB619577DADE5E35778689C4ED3F3`, ejecutado como copia aislada. Lo documentado aquí es observado, no inferido de la ayuda.

- Evidencia cruda: `observaciones.json` (702 registros, incluye intentos de ajuste descartados y repeticiones).
- Vista limpia: `casos-verificados.tsv` (658 filas únicas por entrada/contexto; 510 con resultado visible y 148 con error de expresión; excluye intentos de ajustes inválidos y comprobaciones de cambio de modo).
- Capturas propias de la ejecución aislada: `capturas/` (solo evidencia de verificación, no assets del producto).

Los casos documentales originales siguen en `../especificacion/casos-expresiones.tsv` para conservar la trazabilidad de lo que decía la ayuda antes de contrastarla.

**Segunda tanda de la campaña:** conversor de unidades ya verificado en [unidades-resultados.md](unidades-resultados.md): 14 categorías, **169 unidades reales** (el `.lng` tiene 170 etiquetas; `dyne per centimetre^2` no aparece en la UI), 155 conversiones medidas con sus dos sentidos y pruebas de magnitud/temperatura.

**Tercera comprobación:** el menú Tools real no ofrece Chart 2D, solo Units converter, Currency converter y Column of numbers. Los formularios de gráficas existen estáticamente pero no tienen entrada accesible en esta build; ver [chart2d-resultados.md](chart2d-resultados.md). No se pudo probar ningún `.ch2`. Demás pantallas siguen pendientes.

**Cuarta tanda:** [historial-y-persistencia.md](historial-y-persistencia.md) documenta persistencia comprobada de variable/función tras reiniciar, alta de dos entradas al historial con Ctrl+Insert, ventana Ctrl+H, recuperación por doble clic con confirmación y archivo `history.dat`. El prompter no se abrió con Espacio mediante entrada sintética; queda pendiente por otra vía.

## 1. Entorno y controles de aislamiento

- Se creó la cuenta local estándar temporal `rhex_oracle`, miembro de Usuarios y no de Administradores, con contraseña aleatoria no mostrada. Se autorizó expresamente tanto la cuenta como la regla de firewall temporal.
- La copia se instaló en `C:\Users\rhex_oracle\oracle-app`, con el mismo SHA-256 que el original y ACL para la cuenta aislada. No se ejecutó `hexwork.exe` ni el desinstalador.
- Se configuró en el perfil desechable un proxy WinINet inválido (`127.0.0.1:9`, `ProxyEnable=1`) y una regla de firewall **saliente, habilitada y limitada al programa copiado** (`rHEXelon-oracle-block-8aee1a2830`), en todos los perfiles. Es defensa en profundidad; ninguna de esas modificaciones toca el perfil real ni la instalación de `Legacy_app`.
- El original creó su propia configuración bajo `C:\Users\rhex_oracle\AppData\Roaming\HEXelon`: `config\hexelon.ini` y los directorios `user\{chart,colofnum,fun,var}\en`. El archivo real `%APPDATA%\HEXelon\config\hexelon.ini` conservó su tamaño, fecha y SHA-256 (`8852360F2C66E9874850B98DEADE0ECE8CBD905DACA8A6DCC383D644E2FEF7AD`).
- La ventana aislada se titula «HEXelon MAX 6.07», está en interfaz inglesa y mide 455×425 en esta sesión. La configuración limpia que creó el original incluía `Angle1=d`, `NumSys1=dec`, `Memory1=0`, `AutoStart=1`, `DigitGroup1=1`, `DigitCount1=-1`, `AlwaysOnTop=0`. `AutoStart=1` es un valor del perfil desechable, no una modificación al perfil real.
- La observación se hizo por entrada dirigida a la ventana y lectura del árbol de accesibilidad; para mensajes de error y apariencia se usaron capturas. La automatización de investigación no es código del producto.
- **Limpieza completada (18-12-2026):** al guardar toda la evidencia se eliminaron la cuenta `rhex_oracle`, su perfil/copia, la regla de firewall y la credencial temporal; se verificó su ausencia. El original ya no está en ejecución. No se tocó la configuración real.

## 2. Modelo numérico: conclusión fuerte

**El original usa punto flotante extendido de 80 bits (probablemente `Extended` de Delphi/x87), con 64 bits de mantisa; no es IEEE `f64`.**

Evidencias observadas:

| Entrada | Resultado mostrado | Lectura |
|---|---|---|
| `Root(2)^2-2` | `-1.0842021724855E-19` | Coincide con el residuo de redondear una raíz cuadrada a 64 bits de mantisa: −2⁻⁶³. Un `f64` daría un residuo del orden de 10⁻¹⁶ |
| `10^4932` | `1E4932` | Exponente decimal muy superior al máximo de `f64` (≈1.8E308) |
| `2^16383` | `5.94865747678616E4931` | Cerca del máximo de Extended |
| `10^4933` | error modal «Floating point overflow.» | Desbordamiento de Extended |
| `Exp(11356)` / `Exp(11357)` | `7.04914579998567E4931` / error modal «Floating point overflow.» | Confirma el límite de exponente |
| `1.1897314953572317e4932` | aceptado y mostrado | Cerca del máximo representable |
| `1.1897314953572318e4932`, `1.2e4932` | error de expresión | Por encima del máximo |

Consecuencia para la arquitectura: usar `f64`, BigDecimal o racionales como modelo por defecto **no reproduciría** estos resultados. La opción a evaluar es una emulación fiel de Extended de 64 bits de significando y su redondeo. No se ha hecho aún una prueba exhaustiva de todos los modos de redondeo ni de subnormales; no se declara bit a bit cerrado.

## 3. Presentación automática y ajuste de decimales

Con `DigitCount1=-1` (automático):

- Se muestran hasta **15 cifras significativas**, eliminando ceros finales y el punto decimal innecesario. Ejemplos: `1/3=0.333333333333333`, `Pi=3.14159265358979`, `Ln(2)=0.693147180559945`, `0.1+0.2=0.3`.
- Cambio a notación científica: `10^14` se muestra normal y agrupado (`100`000`000`000`000`); `10^15` se muestra `1E15`. En el extremo pequeño, `0.0001` es normal y `0.00001` es `1E-5`; `0.000123456789` permanece normal. La E es mayúscula; los exponentes positivos no llevan `+` (`1E15`, `1.100000E100`) y los negativos llevan `-`.
- El separador de miles por defecto es la comilla grave invertida `` ` ``: `123456789→123`456`789`, `123456.7890123456→123`456.789012346`. El signo queda fuera del grupo: `-2`147`483`648`. Los ceros fraccionarios de relleno no aparecen en automático.
- El cero negativo se presenta como `0`: `-0`, `0*-1`, `-0.0` dieron `0`.
- `1e-4932` y menores probados se mostraron `0`; falta caracterizar con precisión el umbral de desbordamiento inferior/subnormales.

Con `DigitCount1` fijo:

- `5` y `6` fueron aceptados. Con `6`: `1/3→0.333333`, `2/3→0.666667`, `Pi→3.141593`, `0.1+0.2→0.300000`, `1/1000000→1.000000E-6`, `123456789→123`456`789.000000`. Los ceros a la derecha son significativos en pantalla y la notación científica también rellena la mantisa.
- Con `5`: `1/3→0.33333`, `Pi→3.14159`, `0.1+0.2→0.30000`, `1/1000000→1.00000E-6`.
- Se probaron candidatos `7`, `8`, `10`, `14`, `15`, `18`, `20`: al arrancar, el original los descartó y volvió a `-1` en el archivo de configuración. No se probaron `0`–`4`; no afirmar todavía que el rango válido sea exactamente 0..6.
- Todos estos ejemplos de precisión son de `dec`; el efecto de `DigitCount` sobre bin/oct/hex no se ha medido.

## 4. Léxico de entrada

- **Separadores decimales:** se aceptaron tanto `1.5` como `1,5`; el campo de expresión normalizó la coma a punto (`1,5` se ve como `1.5`). No se aceptan dos separadores (`1.234,56`, `1,234.56` son error). `1,234` es mil doscientos treinta y cuatro milésimas, no mil doscientos treinta y cuatro.
- **Formas válidas:** `.5` y `,5`→`0.5`; `.5e2` y `,5e2`→50; `1e3`, `1E3`, `1e+3`, `1E+3`, `1e-3`; `1e3`→`1`000`. `1.` y `1,` son incompletos/error; `1e`, `e3`, `1e3.5` son error.
- **Espacios:** se eliminan antes de interpretar. ` 1 + 2 ` se normalizó a `1+2`; `1 2` se convirtió en `12` (no es error, se concatenan los dígitos).
- **Agrupación al entrar:** las comillas invertidas se eliminan: `1`234`→1234 y `12`345.67→12345.67. La agrupación es cosmética.
- **Nombres:** funciones integradas, funciones de usuario y variables de usuario se reconocen sin distinguir mayúsculas/minúsculas (`sin(30)`, `PI`, `oracleaddone`, `ORACLE_X`). El texto tecleado conserva su grafía en el campo. Se toleró `Sin (30)`, normalizado a `Sin(30)`.
- **Multiplicación implícita:** no existe en los casos probados: `2(3)`, `2Pi`, `(2)(3)` son error.
- **Signos unarios:** el prefijo `+` no se aceptó (`+2`, `++2`, `2++3`, `2-+3` dieron error). Un menos binario seguido de menos unario sí: `3+-1=2`, `2--3=5`, `5--3=8`. `2---3` dio error.

## 5. Precedencia y asociatividad observadas

De mayor a menor prioridad, según los casos de esta campaña:

1. Paréntesis, literales, nombres y llamadas. **El signo menos unario se agrupa con su operando antes que los postfijos y que `^`:** `-2^2=4` (equivale a `(-2)^2`), `-(2^2)=-4`, `-3!` es error porque intenta `(-3)!`, `-0!=1`.
2. Postfijos `!` y `%`, que se aplican a lo inmediatamente anterior: `2^3!=2^(3!)=64`; `3!^2=36`; `(2^3)! = 40`320`; `2^50%=2^(50%)=1.4142135623731`; `50%^2=0.25`; `2^3%=2^(0.03)=1.02101212570719`; `2%^3=8E-6`.
3. `^`, **asociativa por la izquierda**: `2^3^2=64` y `2^2^3=64`; por tanto `(2^3)^2`, no `2^(3^2)`.
4. `*` y `/`, izquierda a derecha: `8/4/2=1`, `8/4*2=4`.
5. `+` y `-`, izquierda a derecha: `8-4-2=2`, `8-4+2=6`, `8+4-2=10`.
6. Comparaciones `< > == <> <= >=`, al mismo nivel y de izquierda a derecha: `1+2==3` es 1; `2==2<3` es 1 por `((2==2)<3)`; `3>2>1` es 0 por `((3>2)>1)`; `2<>3==1` es 1. Se permiten cadenas de comparaciones, no es una comparación matemática encadenada.

Los postfijos no se encadenan directamente: `50%!` y `50!%` fallaron; con paréntesis `(50%)!=1` y `(2^3)!=40`320` sí. `%` es porcentaje (divide por 100), nunca resto. `4.5!` trunca a 4 y da 24; es decir, el factorial trunca la parte fraccionaria positiva. Los detalles de por qué `-3!` falla encajan con que el signo forme parte del operando del postfijo.

## 6. Funciones y constantes: resultados verificados

### Aritmética elemental, ángulos y funciones reales

- `+ - * /`: resultados usuales. División entre cero es error de expresión en línea. Desbordamiento de punto flotante es distinto: abre un **diálogo modal**; al cerrarlo, la expresión queda sin resultado. El único observado fue `Exp(11357)` con «Floating point overflow.».
- `%` postfijo divide entre 100. `Mod(a;b)` es el resto; **el signo del resultado sigue al dividendo** con independencia del signo del divisor: `Mod(-11;4)=-3`, `Mod(11;-4)=3`, `Mod(-11;-4)=-3`, `Mod(5.5;2)=1.5`; divisor cero es error.
- `Div(a;b)` trunca el cociente hacia cero: `Div(-5;2)=-2`, `Div(5;-2)=-2`, `Div(-5;-2)=2`, `Div(1;0.3)=3`, `Div(5.5;2.5)=2`; divisor cero es error. `Div(5;2.6)=1` coincide con truncar el cociente real.
- `Int` trunca hacia cero: `Int(2.7)=2`, `Int(-2.7)=-2`, `Int(-0.5)=0`. `Abs` y `Sign` se comportaron como documenta la ayuda; `Sign(-0)=0`, `Abs(-0)=0`.
- `!` acepta no enteros no negativos y trunca: `4.9!=24`, `4.99!=24`, `0.5!=1`, `0.999!=1`, `5.5!=120`; negativos como `(-1)!` son error. `1000! = 4.02387260077094E2567` funciona (Extended). `170!` y `171!` también, al contrario de lo que ocurriría en `f64`.
- `^`: `0^0=1`, `0^1=0`, `0^0.5=0`; `0^-1` error; base negativa con exponente entero funciona (`(-2)^3=-8`, `(-8)^2=64`, `(-8)^3=-512`); base negativa con exponente no entero, incluidas `(-2)^2.1`, `(-2)^2.5`, `(-1)^0.5`, `(-8)^(1/3)` y `(-8)^(2/3)`, da error. Para la raíz cúbica negativa hay que usar `Root(-8;3)`.

### Trigonometría e hiperbólicas

- El modo inicial es grados (`deg`) y se corroboró que `Sin(45)`, `Cos(45)`, `Tan(45)` cambian al pulsar los botones `rad` y `grad`. Ejemplos: `Sin(30)=0.5`, `Sin(90)=1`, `Sin(180)=0`, `Cos(90)=0`, `Cos(180)=-1`, `Tan(30)=0.57735027`, `Tan(60)=1.73205081`, `Tan(180)=0`, `ASin(0.5)=30`, `ACos(0.5)=60`, `ACos(-1)=180`, `ATan(1)=45`.
- **Las trigonométricas directas muestran ocho decimales y, en `Sin`, se comprobó que el redondeo es interno:** `Sin(60)` muestra `0.8660254`; `Sin(45)*100000000` da exactamente `70`710`678`, y `Sin(45)*1E8-70710678` da `0`. No es solo formato: `Sin(1e-8)` en grados da `0`. `Tan(30)=0.57735027`, `Tan(60)=1.73205081`, etc. son coherentes con ese redondeo, pero no se repitió la prueba de multiplicación para `Cos`/`Tan`. Falta medir si las inversas usan el mismo redondeo interno.
- `Tan(90)` y `Tan(270)` en grados son error; `Tan(Pi/2)` en grados no es singular, da `0.02742244` porque Pi/2 grados no es 90. El modo importa.
- Dominios: `ASin`/`ACos` rechazan valores fuera de [−1,1] (probado ±1.0000001). `Ln`, `Log10`, `Log2` rechazan 0 y negativos; `LogN` exige número>0 y base>1 (`LogN(8;1)`, base 0, 0.5, −2 fallan; `LogN(8;10)=0.903089986991944`, `LogN(1;2)=0`).
- `SinH`, `CosH`, `TanH` dieron los valores documentados a la precisión mostrada; no se ha hecho el barrido de sus límites de desbordamiento.
- `Root(n;i)` resultados no obvios verificados: `Root(9;0)=1`; `Root(9;1)` y `Root(9;-1)` son error; índice negativo se admite y significa potencia recíproca (`Root(9;-2)=0.333333333333333`, `Root(8;-3)=0.5`, `Root(9;-3)=0.480749856769136`); el índice puede ser fraccionario si el resultado es válido (`Root(16;0.5)=256`); base negativa exige índice entero impar (`Root(-8;3)=-2`, `Root(-8;-3)=-0.5`, `Root(-8;3.0)=-2`; con 2,4,−2,3.0001 o base0 con índice negativo da error). Contrastar estos bordes con los mensajes de error del `.lng`, que parecían prohibir índices negativos.

### Lógica, `If`, funciones estadísticas y geometría

- `If(cond;verdadero;falso)` exige exactamente 0 o 1 como condición (`If(2;10;20)` e `If(-1;10;20)` son error; `If(0.0;… )` e `If(1.0;… )` se aceptan como 0 y1). **Evalúa las dos ramas:** `If(0;1/0;5)` e `If(1;5;1/0)` son error aunque la rama problemática no sea la elegida. No hay pereza.
- `And` y `Or` exigen al menos dos argumentos y solo valores 0 o1; `And(1)` y `Or(1)` son error; aceptan más de dos (`And(1;1;1)=1`, `Or(0;0;1;0)=1`). **No hay cortocircuito:** `And(0;1/0)` y `Or(1;1/0)` son error. `Not` exige 0 o1 estrictamente (`Not(2)` error; `Not(0.0)=1`).
- `AverageA` requiere **al menos dos argumentos**, aunque la ayuda dé `AverageA(2)=2`: en el original `AverageA(2)` es error (`info: 107`) y `AverageA()` también. `AverageA(2;4)=3`, `AverageA(1;2;3;4)=2.5`, `AverageA(2;-2)=0`.
- `LinesAngle(...)` en grados: el ejemplo de la ficha da `63.434948822922`; el ejemplo del `.lng` da en realidad `37.7468053872747`, no el `37,74` impreso. Líneas paralelas o coincidentes dieron `0`; perpendiculares `90`. Una primera recta con sus dos puntos iguales `(0;0;0;0;1;0;1;1)` dio `0`, aunque existe un mensaje de error para puntos coincidentes: el camino y la condición exacta de ese error están pendientes.

### Combinatoria: quirk importantes

Las entradas fraccionarias se convierten en entero por truncación (hacia cero al menos para positivas); `n` y `k` se truncan por separado.

| Función | Casos observados |
|---|---|
| `Combinations` | Exige n≥k y ambos no negativos; admite igualdad y cero: `(5;5)=1`, `(0;0)=1`, `(5;0)=1`. `(5.9;2.9)=(5;2)=10`, `(1000;2)=499`500`. `(4;5)` y `(-1;2)` error |
| `CombinationsA` | `(5;5)=126` (fórmula con repetición C(n+k−1,k)); `(5;0)=1`; `(5.9;2.9)=(5;2)=15`; **`(0;0)=0`**, no 1; `(0;1)` y `(-1;2)` error |
| `Permutations` | `(1)=1`, `(5.9)=120`, `(1000)=4.02387260077094E2567`; **`(0)` es error**, pese a `0!=1`; `(-1)` error |
| `PermutationsA` | Fórmula n!/(k1!·k2!·…) con truncación de cada entrada: `(5;2;2)=30`, `(5)=120`, `(0)=1`, `(5;0)=120`, `(5.9;2.9)=60`. Rechaza repetición >total o suma>total: `(5;6)`, `(5;2;2;2)` error |
| `Variations` | n≥k, igualdad admitida: `(4;4)=24`, `(4;0)=1`, `(0;0)=1`, `(4.9;2.9)=12`, `(9;4)=3024`; `(4;5)` error |
| `VariationsA` | `(4;2)=16`, `(4;0)=1`, `(0;0)=1`, `(4.9;2.9)=16`, `(0;1)=0`. **Admite k>n**: `(4;5)=1`024, pese a que la ayuda decía que n≥k; no hay error de rango en ese caso |

### Bits y bases

- Operaciones de bits exigen operandos enteros (no fracciones) y rechazan desplazamientos negativos. El rango útil observado llega a 64 bits con signo: `BitLeft(1;62)=4.61168601842739E18`, pero `BitLeft(1;63)`, `64`, `65` fallan. `BitLeft(1;32)=4`294`967`296`. `BitLeft(-1;1)=-2`.
- Complemento a dos y signo: `BitNot(0)=-1`, `BitNot(-1)=0`, `BitNot(234)=-235`, `BitNot(2147483647)=-2`147`483`648`; `BitAnd(-1;255)=255`, `BitAnd(-5;3)=3`, `BitOr(-8;3)=-5`, `BitXor(-1;0)=-1`.
- `BitRight(-8;1)=-4` y `BitRight(-1;1)=0`: se observa truncación hacia cero, no un desplazamiento aritmético clásico que conservaría −1.
- `Bin`, `Oct`, `Hex` leen texto sin signo; aceptan ceros a la izquierda y `Hex` acepta minúsculas (`Hex(af)=175`). `Bin(102)`, `Bin(-1)`, `Bin(1.1)`, `Oct(8)`, `Oct(78)`, `Hex(-F)`, `Hex(1G)`, `Hex(0x10)` son error. `Hex(FF1A)=65`306`, `Oct(777)=511`.
- **Erratas de la ayuda:** `Bin(01)` da `1`, no `2`; `(0;0)` de `CombinationsA` da `0`, no se deduce de la fórmula habitual; `VariationsA(4;5)=1024` y `Div(5;2.6)=1` son válidos.
- Longitud máxima: `Bin` y `Hex` aceptaron 128 caracteres y rechazaron 129; el resultado de 128 unos binarios es `3.40282366920938E38`, es decir, se convierte a Extended y no se limita a un entero de 64 bits. `Hex` con 128 efes da `1.34078079299426E154`. No se probó la longitud límite de `Oct`.

## 7. Presentación en binario, octal y hexadecimal

Los botones de la barra superior cambian la base del **resultado**; la expresión tecleada sigue siendo decimal (o usa `Bin/Oct/Hex`). El resultado accesible incluye prefijo `hex:`, `oct:` o `bin:`.

- **Binario:** entero no negativo, sin signo `+`; se rellena a grupos de 4 bits y se separan con `` ` `` cada 4 bits. `0→bin: 0000`, `15→bin: 1111`, `255→bin: 1111`1111`, `256→bin: 0001`0000`0000`. Negativos con prefijo menos y misma agrupación (`-5→bin: -0101`).
- **Hexadecimal:** mayúsculas; relleno a cantidad par de dígitos y grupos de 2 dígitos separados por `` ` ``. `0→hex: 00`, `15→hex: 0F`, `256→hex: 01`00`, `4095→hex: 0F`FF`, `74565→hex: 01`23`45`, `2^32-1→hex: FF`FF`FF`FF`. Negativos: `-255→hex: -FF`. El doble signo menos no crea negativo: `-2^32` es `(-2)^32`.
- **Octal:** sin relleno ni separadores en los casos observados; `15→oct: 17`, `255→oct: 377`, `256→oct: 400`, `1e3→oct: 1750`; negativos con menos.
- **Solo enteros exactos:** los fraccionarios (`1.5`, `0.5`, `1/3`, `Pi`, `Root(2)`, `1e-5`) fallan con el mensaje en línea «result of calculations can not be converted to … number» (p. ej. `info: 158` en hex). Una notación científica de valor entero como `1e3=1000` sí se convierte. El error de conversión es en línea, no modal.
- **Rango de salida:** en binario y octal `999999999999999` se convirtió y `1E15` falló. En hex `2^48` y `(2^48)-1` funcionaron; `2^50`, `2^52-1`, `2^53` y superiores fallaron. La frontera fina y si depende de la base o de un límite común están pendientes de barrido.
- En `dec`, el ajuste de dígitos fijos produce ceros finales y cambia la notación; los comportamientos análogos en bin/oct/hex no se han probado todavía.

## 8. Funciones y variables de usuario: interfaz y persistencia reales

La interfaz real 6.07 difiere de las capturas antiguas del CHM:

- El gestor se titula «Functions and constants». En esta versión los botones son **New, Edit, Import, Export, Delete**, la casilla **Clear math expression** e **Insert/Cancel/Help**; no aparecen Publish/Download en la lista. **Corrección posterior (18-12-2026):** al pulsarlos, Export abre la pantalla **Publish functions** con botón Publish e Import abre **Download functions** con catálogo y botón Download. Son por tanto los flujos online, no un guardado/carga local de archivos; no se pulsó Publish/Download (fuera de alcance D-004). Ver `gestion-usuario-resultados.md`.
- Se creó la función de prueba `OracleAddOne`, variable `x`, fórmula `x+1`, autor `Oracle`, descripción propia. Al guardar volvió a la lista. Se llamó desde la ventana principal: `OracleAddOne(41)=42`; también funcionaron minúsculas (`oracleaddone(41)=42`) y `OracleAddOne(0)=1`. Con cero o dos argumentos, o con un argumento con error, falla; la aridad es estricta. Llamar `OracleAddOne(x)` fuera de la función es error porque allí `x` no está definida.
- Se creó la variable `oracle_x=2.5`. `oracle_x` sustituyó a `2.5`; `oracle_x+1=3.5`, `ORACLE_X` y `Oracle_X` funcionan (sin distinción de mayúsculas), `oracle_x*oracle_x=6.25`, `OracleAddOne(oracle_x)=3.5`. `oracle_x(2)` y `oracle_x2` son error.
- El botón **Insert** del gestor de variables **añade el nombre en la posición actual del cursor** de la expresión existente, sin separador automático. En la prueba, con `OracleAddOne(x)` y el cursor al final, insertar dejó `OracleAddOne(x)oracle_x` (inválido).
- El gestor de variables real ofrece New, Edit, Delete, Insert, Cancel, Help; New habilita los campos Nombre y Valor y un botón Save. El vacío mostró la cuadrícula enfocada sin filas. La fila guardada quedó seleccionada y los campos se deshabilitaron de nuevo.
- Al guardar se escribieron archivos propios en el perfil aislado:
  - `%APPDATA%\HEXelon\user\fun\en\OracleAddOne.fun`: campos pares clave/valor entrecomillados. Entre ellos `hex="6.07"`, `var="x"`, `aut="Oracle"`, `pub="0"`, `des="Suma uno para prueba aislada"` y **`def="v0t23#1"`**. La fórmula no se guarda en claro; la codificación de `def` es desconocida y no se intentó copiar. No asumir que futuras versiones lean este formato.
  - `%APPDATA%\HEXelon\user\var\en\oracle_x.var`: texto CP1250, con `value=2.5` (y comentarios de cabecera del original). El nombre del archivo coincide con la variable.
- Persistencia tras reiniciar sigue confirmada de la primera campaña. Edición, borrado, renombrado de variable, Insert y límites de validación se ampliaron después en la instancia del usuario; ver `gestion-usuario-resultados.md`. Import/Export no son locales según la corrección anterior. Los archivos observados son datos generados por nuestras pruebas en perfiles de prueba, no recursos que vayamos a incorporar.

## 9. Contraste de los 147 ejemplos documentales

Se ejecutaron los 147 casos de `casos-expresiones.tsv` bajo el modo angular correspondiente (los de modo vacío se probaron en `deg`, que es el inicial). Resultados al normalizar solo coma decimal y separadores de agrupación:

- **130** coincidencias exactas de texto mostrado.
- **11** diferencias solo de precisión de visualización: la ayuda imprime más cifras de las que muestra el modo automático, pero al redondear el valor documentado a las cifras mostradas coinciden (Exp, Ln, Log, hiperbólicas, Pi, Euler).
- **3 discrepancias numéricas reales de la documentación:** `Bin(01)` (ayuda 2, original 1); `ConstPlanck` (ayuda `6,626075540404E-33`, original `6.626075540404E-34`); `LinesAngle(-1;2;4;4;1;4;8;2)` (ayuda 37,74; original 37.7468053872747, que redondeado a dos decimales es 37,75).
- **1 error inesperado:** `AverageA(2)` es error en el original (info 107), pese al ejemplo `AverageA(2)=2`. Requiere al menos dos argumentos.
- **2 errores documentados** confirmados (`2/0`, `-2!`).

Además, la auditoría detectó que el ejemplo `If(4+2>3;Sin(Pi);Cos(Pi))` se interpreta en grados por defecto y da `0.05480367`: confirma que el redondeo a 8 decimales de las trigonométricas es real y que la ayuda mezclaba modos. Las interfaces reales de funciones/variables y la disponibilidad de Import/Export no coinciden con las capturas del CHM.

## 10. Lo que sigue sin verificar

- Factores, redondeo y flujos del conversor de unidades; no se tocó.
- Chart 2D: no se abrió ni se guardó ningún `.ch2`.
- Pantallas de historial, prompter, columna de números, ajustes, teclados, tres calculadoras, bandejas/atajos y portapapeles.
- Reglas finas de edición (selección, undo/redo, deshacer por caracteres, pegado), persistencia entre reinicios, edición/borrado/import/export de objetos de usuario y archivos malformados.
- Límites minuciosos: modos de redondeo en empates, rango exacto de `DigitCount`, subnormales, todas las fronteras de salida en bases, longitud de `Oct` y otros bordes de funciones.
- Limpieza final de la cuenta/firewall/copia temporales.

Ninguna afirmación de este documento autoriza a copiar recursos del original. Los descubrimientos sirven para fijar comportamiento y escribir nuestras propias pruebas y código cuando se apruebe G0.
