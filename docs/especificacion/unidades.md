# Conversor de unidades — base documental

**Estado:** inventario estático conservado como evidencia documental. El conversor **ya se ejercitó en el oráculo aislado** el 18-12-2026: resultados y factores observados en [../oraculo/unidades-resultados.md](../oraculo/unidades-resultados.md), datos en `../oraculo/unidades-categorias.json` y `../oraculo/unidades-mediciones-1.json`. La UI real muestra **169 unidades** en 14 categorías: las 170 etiquetas del `.lng` incluyen `dyne per centimetre^2`, que no aparece en la lista real. Las secciones siguientes son la base documental previa; donde difieran de los resultados observados, mandan los resultados.

## 1. Interfaz documentada

La ayuda («Units converter», Tools > Units converter) describe:

- lista izquierda de categorías;
- campo superior blanco para la magnitud a convertir;
- lista roja de una unidad y lista verde de la otra; la captura muestra que la selección inversa también es posible;
- campo gris con dos igualdades, una por sentido, con nombre y símbolo de unidad de origen y destino;
- botones Close y Help.

Ejemplo de la ayuda: con categoría `length`, un metro a la izquierda y una pulgada a la derecha se lee **1 metro = 39,3700787401575 inch** y **1 inch = 0,0254 metro**. Es un ejemplo documental, no un resultado que hayamos reproducido.

Las recetas y atajos de la ayuda sitúan el conversor en Tools > Units converter y F8 en la ventana principal. La versión 6.05 cambió Escape en el conversor; el comportamiento exacto de cierre/confirmación está por observar.

## 2. Categorías y recuentos

El archivo inglés contiene 14 nombres de categoría y 170 etiquetas de unidad no vacías y distintas. Las claves de unidad iniciales forman catorce bloques contiguos en el archivo de idioma (claves 65–216). Las claves 217–234 son añadidos posteriores y su categoría se infiere por el nombre, no por una marca explícita en el `.lng`.

| Categoría | Bloque contiguo | Añadidos posteriores probables | Total probable |
|---|---:|---:|---:|
| `pressure` | 19 | 4 | 23 |
| `time` | 4 | 0 | 4 |
| `length` | 19 | 1 | 20 |
| `energy` | 7 | 0 | 7 |
| `quantity` | 6 | 0 | 6 |
| `information` | 8 | 11 | 19 |
| `angle` | 6 | 0 | 6 |
| `mass` | 17 | 2 | 19 |
| `power` | 4 | 0 | 4 |
| `volume` | 20 | 0 | 20 |
| `area` | 12 | 0 | 12 |
| `prefix` | 15 | 0 | 15 |
| `speed` | 10 | 0 | 10 |
| `temperature` | 5 | 0 | 5 |
| **Total** | **152** | **18** | **170** |

Los añadidos probables son: `megapascal`, `kilobit`…`brontobajt`, `millimeter water`, `meter water`, `decagram`, `hectogram`, `milibar` y `mil (thou)`. La pertenencia de `mil (thou)` a longitud está además respaldada por el historial de la versión 6.07, que la describe como nueva unidad de longitud. El listado completo con clave, etiqueta y base de la asignación está en `unidades-catalogo.tsv`.

**Precaución:** los recuentos son de etiquetas en el archivo inglés. Pueden existir unidades no traducidas, alias, unidades por prefijo u ocultas en el binario. La lista de la captura es antigua y no coincide necesariamente con todas las unidades de 6.07.

## 3. Observaciones de los nombres

Se transcriben literalmente en el catálogo, incluidas las particularidades que probablemente sean erratas del inglés original: `Celsjusz`, `cental`, `miligram`, `mililitre`, `milimetre`, `cubic centymetre`, `cubic decymetre`, `pikogram`, `Rankin`, `decy`, `kubik`, `morga`, `kopa`, `mendel`, `tuzin`, `butla`. Para el producto se decidirá una localización propia sin perder la correspondencia con la unidad original; no se corrigen en silencio en este inventario.

El archivo inglés mezcla símbolos y abreviaturas; algunos nombres utilizan `[m^3]`, `[g/cm^2]`, `[mm H2O]`, etc. La clave de idioma no es necesariamente un identificador estable ni el símbolo que se muestra al resultado. Algunos prefijos declaran su factor en la etiqueta: por ejemplo `tera (1E+12) [T]`, `atto (1E-18) [a]`, `one` como prefijo neutro. Esos factores son parte del nombre; los demás no aparecen.

## 4. Lo que falta y cómo obtenerlo

La ayuda solo da un ejemplo y ninguna tabla de factores, ni algoritmo de redondeo. La Fase 0 debe:

1. Confirmar la categoría real de cada etiqueta y las que aparezcan en el binario que no estén en el idioma.
2. Obtener para cada categoría una unidad de referencia y medir la relación de las demás contra ella con suficiente precisión para distinguir constantes parecidas (por ejemplo millas, galones, onzas y bushels ingleses frente a estadounidenses; calorías; caballos de vapor; temperaturas).
3. Determinar si los factores son exactos o aproximados y con cuántos dígitos se calcula la conversión.
4. Medir cómo se introduce la magnitud, qué pasa con negativos, cero, notaciones científicas y valores no numéricos, y cuántos dígitos decimales se muestran.
5. Medir el redondeo y la presentación de ambos sentidos, y si la conversión directa e inversa usan el mismo factor o recalculan.
6. Comprobar el comportamiento de las escalas que no son proporcionales (temperatura) y la conversión dentro de la misma unidad.
7. Comprobar si el resultado depende del idioma o de la configuración regional.

Ninguno de esos puntos se puede decidir honestamente leyendo solo el `.lng`. El oráculo aislado ya está autorizado y operativo; esta es una de las próximas tandas de la Fase 0. Hasta entonces los factores quedan **no especificados**, no como «unidades estándar supuestas».
