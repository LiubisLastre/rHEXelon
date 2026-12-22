# Conversor de unidades — resultados verificados

**Fecha:** 18-12-2026. Ejecución aislada de HEXelon MAX 6.07 (misma copia y cuenta descritas en `resultados.md`). Categorías reales: `unidades-categorias.json`. Mediciones: `unidades-mediciones-1.json`. Interacción con la magnitud: `unidades-interaccion.json`. Captura inicial: `capturas/unidades-ventana-inicial.png`.

## 1. Interfaz y listas reales

La ventana «Units converter» (488×394 en esta sesión) se abrió con **F8**. Contiene lista de 14 categorías, campo de magnitud editable, dos paneles de resultado, lista roja izquierda, lista verde derecha y botones Close/Help. La lista real está en orden alfabético de categoría:

| Categoría | Nº de unidades reales | Primera unidad (referencia usada) | Última unidad de la lista |
|---|---:|---|---|
| angle | 6 | `radian` | `second` |
| area | 12 | `square kilometre [km^2]` | `square millimetre [mm^2]` |
| energy | 7 | `kilowatt-hour [kWh]` | `erg [erg]` |
| information | 19 | `brontobajt [BB]` | `bit [b]` |
| length | 20 | `parsec [pc]` | `micrometer` |
| mass | 19 | `quintal` | `pikogram [pg]` |
| power | 4 | `kilocalorie per second [kcal/s]` | `watt [W]` |
| prefix | 15 | `tera (1E+12) [T]` | `atto (1E-18) [a]` |
| pressure | 22 | `ton per inch^2` | `pascal [Pa]` |
| quantity | 6 | `ream` | `unit` |
| speed | 10 | `light speed [c]` | `kilometre per hour [km/h]` |
| temperature | 5 | `Kelvin [K]` | `Rankin [Rank]` |
| time | 4 | `day` | `second [s]` |
| volume | 20 | `register ton [RT]` | `milimetre [mm^3]` |
| **Total** | **169** | | |

Hechos que corrigen el inventario previo:

- El `.lng` tiene **170 etiquetas**, pero la interfaz real muestra **169**. La etiqueta `dyne per centimetre^2` existe en `english.lng` y no aparece en la lista de la UI.
- Las categorías del `.lng` estaban en otro orden; la UI las presenta alfabéticamente. Las unidades dentro de cada lista tienen un orden fijo distinto del orden de claves del `.lng` (por ejemplo longitud empieza por `parsec`, no por `inch`). El orden real completo está en `unidades-categorias.json`.
- Pulsar una categoría con selección mediante accesibilidad no disparaba el recargado de las listas; un clic real sobre el elemento sí. Las mediciones se hicieron con clic real y verificando el nombre seleccionado en ambos listados antes de aceptar cada lectura.
- Se elige una categoría haciendo clic; al cambiar, ambas listas vuelven a su primera unidad. Seleccionar una unidad izquierda o derecha recalcula inmediatamente.

## 2. Lectura y precisión de los resultados

Para cada una de las 155 unidades distintas de la referencia se fijó:

- magnitud = `1`;
- derecha (verde) = primera unidad de la categoría, usada como referencia;
- izquierda (roja) = cada una de las demás, en orden.

La ventana devolvió dos igualdades por medición; se obtuvieron **310 cadenas**. Todas fueron validadas en forma: una es `1 <referencia> = <número> <unidad>` y la otra `1 <unidad> = <número> <referencia>` con los nombres correctos. No hubo ninguna lectura obsoleta en el archivo final.

**Orden de almacenamiento:** en `unidades-mediciones-1.json`, `results[0]` es la conversión referencia→unidad (la línea de abajo en pantalla) y `results[1]` es unidad→referencia (la línea de arriba). La UI muestra primero la conversión de la unidad roja-izquierda a la verde-derecha. Ambas líneas se recalculan con la magnitud dada.

- Los números se presentan con el formato automático de hasta 15 cifras significativas y `E` mayúscula; no se observaron separadores de agrupación en estos resultados. Ejemplos: `39370.0787401575`, `1.0097419586829E-28`.
- La conversión no es de ida y vuelta exacta a nivel de texto: son dos evaluaciones con redondeo de visualización, no necesariamente el recíproco exacto de la cadena mostrada. Ejemplo: `1 brontobajt = 1024 yottabajt` y `1 yottabajt = 0.0009765625 brontobajt`.
- El campo de magnitud y los factores internos parecen tener más precisión que las 15 cifras mostradas. Al teclear `0.3333333333333333`, el campo conservó el texto completo y el resultado mostró `0.333333333333333`; `1e3` se aceptó y produjo los mismos resultados que `1000`.

## 3. Factores observados: no sustituirlos por definiciones modernas

El archivo `unidades-mediciones-1.json` es la fuente completa de los factores tal como los devuelve el original. Debe trasladarse a datos de referencia propios, sin inventar ni «corregir» constantes basándose en tablas actuales. Algunos ejemplos que muestran por qué:

- **Longitud (referencia parsec):** `1 parsec = 3.086E16 metre = 30860000000000 kilometre = 1.21496062992126E18 inch`. El factor del parsec está almacenado con solo unas pocas cifras significativas (3.086), no con la definición astronómica moderna. `1 metre = 39.3700787401575 inch` y `1 inch = 0.0254 metre`, como en la ayuda. `1 mil (thou) = 8.23071937783539E-22 parsec`; el mil aparece en la lista real (refuerza el historial 6.07).
- **Área (referencia km²):** `1 km² = 100 hectare = 247.105382834933 acre = 181.818181818182 morga`; `1 acre = 0.0040468564 km²`, `1 morga = 0.0055 km²`.
- **Tiempo (referencia día):** `1 day = 24 hour = 1440 minute = 86400 second`; `1 hour = 0.0416666666666667 day`.
- **Masa (referencia quintal):** `1 quintal = 100 kilogram = 0.1 ton = 220.462034720222 pound mass`; libra farmacéutica y onza troy/apotecaria tienen factores propios distintos de la libra/onza ordinarias. `1 kilogram = 0.01 quintal`.
- **Energía (referencia kWh):** `1 kWh = 3600000 joule = 859845.227858985 calorie = 859.845227858985 kilocalorie = 2.24692452206043E19 mega electron volt`; `1 caloría = 1.163E-6 kWh` (valor almacenado redondeado).
- **Potencia (referencia kcal/s):** `1 kcal/s = 4186.2 watt = 4.1862 kilowatt`; `1 horsepower [KM] = 0.175696036978644 kcal/s` (caballo de vapor métrico, factor 735.498… W).
- **Presión (referencia ton per inch²):** `1 ton per inch² = 2000.00027218387 PSI = 136.091935001403 atm = 13.7895153140172 MPa = 13789515.3140172 Pa`; `1 bar = 0.00725188650382433 ton per inch²`. Nótese que el factor a PSI no es exactamente 2000: el original usa sus constantes redondeadas. Están presentes `inch water`, `foot of water`, `meter water`, `millimeter water`, `milibar`, `megapascal`, etc.
- **Velocidad (referencia luz):** `1 light speed [c] = 299792000 metre per second = 299792 kilometre per second = 1079251200 km/h = 670758980.733375 mph = 582749028.077754 knot`. Usa 299792 km/s, no los 299792.458 exactos. Las cuatro velocidades cósmicas están como unidades propias.
- **Volumen (referencia register ton):** `1 register ton = 2.8317 cubic metre = 2831.7 litre = 100 cubic foot = 172801.611033136 cubic inch = 748.137384412153 US gallon = 622.912954530456 imperial gallon`. `1 cubic metre = 0.353144754034679 register ton`. El original llama `kubik` y `butla` a unidades propias; se conservan sus etiquetas. Varias representan unidades históricas o estadounidenses/imperiales distintas.
- **Información (referencia brontobajt):** la lista real contiene `brontobajt [BB]`, yottabajt…kilobyte, byte, yottabit…kilobit, bit. La relaciones observadas son binarias: `1 brontobajt = 1024 yottabajt = 1.23794003928538E27 byte = 9.90352031428304E27 bit`. No son los prefijos decimales SI; los nombres peculiares son los del original. `1 byte = 8 bit` se sigue de los factores mostrados (comprobar directamente si se requiere exactitud de bits internos).
- **Prefijos (referencia tera):** potencias exactas de 1000 o 10: `tera = 1000 giga = 1E12 one`, `atto =1E30 tera`, `micro (1E-06)` etc. `one` es el prefijo neutro.
- **Cantidad (referencia ream):** `1 ream = 500 unit = 41.6666666666667 tuzin = 33.3333333333333 mendel = 8.33333333333333 kopa = 3.47222222222222 gross`; `1 gross = 0.288 ream`, `1 tuzin = 0.024 ream`.
- **Ángulo (referencia radián):** `1 rad = 57.2957795130823 degree = 63.6619772367581 grad = 3437.74677078494 minute = 206264.806247096 second = 4.98224169678977 point`; `1 degree = 0.0174532925199433 rad`. `point` es una unidad propia del original (1 radián = 4.98224 puntos).

## 4. Temperatura: es afín, no basta un factor

La referencia es Kelvin. Casos con magnitud 1 observados: `1 K = -272.15 C = -457.87 F = -217.72 Reaumur = 1.8 Rankin`; `1 C = 274.15 K`, `1 F = 255.927777777778 K`, `1 Reaumur = 274.4 K`, `1 Rankin = 0.555555555555556 K`.

Se comprobó Celsius↔Fahrenheit con varias magnitudes y la relación afín correcta con las constantes del original:

| Magnitud | Celsius → Fahrenheit | Fahrenheit → Celsius |
|---:|---|---|
| 100 | `100 Celsjusz [C] = 212 Fahrenheit [F]` | `100 Fahrenheit [F] = 37.7777777777778 Celsjusz [C]` |
| 0 | `0 C = 32 F` | `0 F = -17.7777777777778 C` |
| -40 | `-40 C = -40 F` | `-40 F = -40 C` |
| 37 | `37 C = 98.6 F` | `37 F = 2.77777777777778 C` |
| 1 | `1 C = 33.8 F` | `1 F = -17.2222222222222 C` |

No se probaron todas las parejas afines posibles (p. ej. Rankin↔Reaumur con varios importes), pero las fórmulas contra Kelvin y el caso Celsius/Fahrenheit son consistentes con las escalas usuales usando exactamente los factores mostrados.

## 5. Magnitud: validación observada

En la ventana de unidades, a diferencia de la expresión principal:

- Se aceptan signo negativo y notación científica: `-1`, `0.5`, `1e3`, `1000000000000000`.
- El separador decimal usado es el punto. `1,5` **no** se aceptó como número; mostró `...` en ambas líneas de resultado. `abc` también mostró `...` en ambas líneas. No apareció diálogo modal.
- `0` produjo `0` en ambas direcciones; `-1` produjo resultados negativos correctos; la magnitud se escala linealmente en las unidades proporcionales (`2 metre = 78.740157480315 inch`).
- La salida puede cambiar a notación científica según el formato automático (`1E15`, `3.93700787401575E16`).
- No se ha explorado el límite máximo, el pegado, el redondeo exacto de los factores internos ni el orden de tabulación/foco; son detalles de implementación a cerrar antes de G0 si resultan necesarios para aceptación.

## 6. Consecuencias

El conversor de unidades queda sustancialmente especificado: 14 categorías, 169 etiquetas reales, 310 igualdades numéricas verificadas y comportamiento de entrada conocido. El siguiente trabajo puede convertir estos datos en criterios de aceptación propios. Los datos JSON son evidencia generada por nuestra prueba, no un archivo a empaquetar como asset; la implementación futura almacenará sus propias tablas y pruebas.
