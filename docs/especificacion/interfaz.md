# Inventario de interfaz y estados — base documental

**Estado:** inventario de las 24 imágenes del CHM inglés y de los recursos VCL estáticos, complementado el 18-12-2026 con la observación aislada de las pantallas principal, gestor de funciones y gestor de variables. Los tamaños de esta tabla son los de las imágenes de la ayuda, no el tamaño real de 6.07. Las imágenes y los formularios originales son solo referencia: no se incorporan al producto. Evidencia de ejecución: `../oraculo/resultados.md` y `../oraculo/capturas/`.

## 0. Adenda de observación real (6.07)

- La ventana principal aislada mide 455×425 y se titula «HEXelon MAX 6.07»; interfaz inglesa. La disposición general coincide con la captura, pero las etiquetas y tamaños actuales deben medirse sobre capturas reales, no sobre el CHM.
- El gestor de funciones real se titula «Functions and constants». Sus botones son **New, Edit, Import, Export, Delete**, casilla **Clear math expression**, **Insert, Cancel, Help**. No aparecen Publish/Download en la lista, pero **Import y Export abren las pantallas online Download functions y Publish functions** (corrección 18-12-2026; fuera de alcance, no pulsados). New/Edit muestran un formulario dentro de la misma ventana, no un diálogo separado: campos Function name, Variables for function, Formula (editor), Author (inicialmente `unknown`) y Description; Save/Cancel/Help. En Edit el nombre de función es fijo; en variables el nombre sí se edita/renombra.
- El gestor de variables real ofrece New, Edit, Delete, Insert, Cancel, Help. New habilita Variable name, Value y Save. Al guardar, la fila queda listada y los campos se deshabilitan. Insert sustituye al OK de la ayuda y añade el nombre en el cursor.
- La configuración actual incluye claves por calculadora que la ayuda no detalla; el archivo limpio del perfil aislado las enumeró. La propia aplicación se encargó de crear sus carpetas de datos.

Estas diferencias respecto al CHM son un aviso concreto: antes de implementar una pantalla hay que contrastar la captura histórica con el oráculo; no reconstruir a ciegas las etiquetas o botones antiguos.

## 1. Fuentes visuales

- `hexelon_en.chm` descomprimido: 24 JPG; las imágenes están en la ayuda inglesa, con rótulos en inglés. Varias muestran un HEXelon MAX 6 con estética Windows clásica: barras de título azules, controles grises con relieve, fondos crema/azul claro, texto negro y resaltados azules.
- Recursos `TPF0` del ejecutable: nombres de formularios y componentes, no una captura de su estado actual.
- La captura de divisas y posiblemente otras reflejan una versión anterior. No se toman como medida exacta sin contrastar.
- La ayuda no contiene ninguna captura de Chart 2D.

## 2. Pantallas y diálogos localizados

| Ventana / forma | Evidencia visual (JPG de ayuda, ancho×alto) | Contenido y flujo documentado | Estado para el producto |
|---|---|---|---|
| Ventana principal de calculadora | `1b1.JPG` (411×392) | Título visible «HEXelon MAX 6». Menús File, Edit, Tools, Options, Help. Zona de resultado grande y zona de expresión; indicadores de ángulo, sistema numérico y mayúsculas/minúsculas de funciones; conjunto de teclas; memoria; botones Functions, Variables, botón C, Undo/Redo, historial, tamaño de letra, «Carry result». La ficha «General information» numera 21 zonas funcionales. | En alcance; reconstruir con recursos propios. La forma VCL real es `TFrmMain` |
| Variables de usuario | `14b1.JPG` (277×247) | Título «Variables of user». Tabla Nombre/Valor, botones New/Edit/Delete; campos inferiores Variable name/Value y botón Save deshabilitado hasta editar; OK/Cancel/Help. La ayuda añade que OK inserta la variable seleccionada en la expresión. | En alcance; `TFrmZmienne` |
| Funciones y constantes | `78b1.JPG` (399×382) | Lista con filtro y botones Filter off, Built-in, User's, All; columnas Name/Description. Panel «Function details» con nombre, variables, fórmula, autor, descripción y botón «More info about the function». Botones New/Edit/Delete/Publish/Download y OK/Cancel/Help. | En alcance sin Publish/Download; `TFrmFunkcje` |
| Nueva función / editar función | `79b1.JPG` y `82b1.JPG` (399×382) | Campos Function name, Variables for function, Formula, Author name y Description; Save/Cancel/Help. La lista de variables usa comas y la llamada usa punto y coma. | En alcance; validar nombres, argumentos, duplicados y almacenamiento |
| Descargar funciones; publicar función | `80b1.JPG`, `80b2.JPG`, `81b1.JPG` | Diálogos de descarga, confirmación y envío al servidor del autor. | **Fuera del alcance inicial** (D-004); no se construyen |
| Historial de cálculo | `105b1.JPG` (258×202) | Título «History of math expression». Lista con entradas de expresión y su resultado, botón rojo de borrado por entrada y barra de desplazamiento. Cada entrada parece mostrar la forma de salida elegida (por ejemplo `= bin 0001'0111`). | En alcance; `TFrmHistoria`; confirmar persistencia, máximo, borrado y si guarda modo/base |
| Prompter | `106b1.JPG` (355×334) | Ventana superpuesta a la calculadora. Muestra una fila de ayuda para la función resaltada (categoría `info`, firma, descripción) y una lista desplegable con tipo (function/constant/operator) y elemento. En la captura también se ve un mensaje de error de expresión incompleta. | En alcance; `TFrmSufler` y `TFrmFuncGlobal`; falta medir filtros, navegación, teclas, doble clic e inserción |
| Conversor de unidades | `22b1.JPG` (332×230) | Lista de categorías a la izquierda; campo de magnitud arriba; dos listas de unidades con colores/leyenda; panel de igualdades en ambos sentidos; Close/Help. | En alcance; `TFrmMiary`; nombres actuales en `unidades-catalogo.tsv` |
| Conversor de divisas | `23b1.JPG` (365×397) | Selector de banco, campo de importe con flechas, resultado amarillo con dos igualdades, selectores de moneda, tabla con país/moneda/símbolo/tasa y fecha de actualización. La captura muestra BCE/base EUR; el texto de ayuda dice NBP. | **Fuera del alcance inicial** (D-004) |
| Programa: ajustes | `83b1.JPG` (461×317) | Título «Program settings». Solapas General, Language, Functions publication, Keyboard configuration, Internet connection. General muestra recordar ángulo/sistema/fórmula/memoria, snap al borde, inicio con Windows, pistas, icono/minimizar a bandeja, separador de miles con ejemplo y botones OK/Save/Cancel/Help. | La parte local en alcance; las solapas online/publicación quedan fuera. Forma `TFrmSetup` |
| Ajustes: idioma | `84b1.JPG` (461×318) | Lista de idioma, archivo de idioma actual, traductor y aviso de que el cambio requiere reiniciar. | En alcance; idiomas del producto pendientes (P-002) |
| Ajustes: configuración de teclado | `86b1.JPG` (461×317) | Lista de elementos arrastrables a la izquierda, cinco conjuntos (1–5), vista de la botonera de la calculadora y botón «Default settings of all sets». | En alcance; `TFrmSetup`; medir el arrastrar/soltar, tamaños, valores permitidos y persistencia |
| Ajustes: publicación / conexión | `85b1.JPG`, `87b1.JPG` (461×318) | Autor para publicación; uso de proxy, host y puerto. | **Fuera del alcance inicial** |
| Columna de números | `108b1.JPG` (202×296) | Título «Column of numbers»; menús File, Edit, Settings; botones de insertar/borrar fila, Clear y Help; tabla de dos columnas (entrada y resultado), campo Result dorado y barra de estado con Angle: Degrees. | En alcance; `TFrmSlupek` |
| Selección de medida angular | `88b1.JPG` (166×100) | Pequeña captura de botones deg/rad/grad; la ayuda pide escoger rad para `Sin(Pi)`. | En alcance; botones/controles de la ventana principal |
| Distintas salidas numéricas | `21b1.JPG`–`21b4.JPG` (172×107) | Cuatro miniaturas que muestran el mismo resultado en base binaria, octal, decimal y hexadecimal. | En alcance; el formato exacto de cada base está por observar |
| Calculadora con diagrama de ángulo | `107b1.JPG` (331×251) | Ilustración de dos rectas y puntos para `LinesAngle`. No es una pantalla del programa. | Material explicativo |
| «About», licencia y dedicatoria | Texto de ayuda; `TFrmOprogramie` | Ventana con solapas Logo/Licence/Dedication. | No es funcionalidad de cálculo; marca y textos serán propios. Revisar antes de distribution |

Formas VCL adicionales observadas estáticamente: `TFrmMessage`, `TFrmReklama` (publicidad, fuera de alcance), `TFrmPobierzZwww`/`TFrmWyslijDoWww` (descarga/publicación, fuera), `TFrmFuncGlobal`, auxiliares de terceros para login/contraseña/acerca de (no implica que el producto necesite esas pantallas). `TFrmChart2D` y `TFrmChart2DSeria` se estudian en `chart2d.md`.

## 3. Estados y comportamiento que la ayuda menciona pero no cuantifica

- Al escribir «signo a signo» hay verificación sin retardo de errores; se muestra su posición y descripción. Hay errores de expresión incompleta, argumentos, dominio y rango.
- La ayuda dice que bajo el cursor en la expresión se muestra la descripción de la función; además hay una ventana de pistas (prompter) con Espacio y sugerencias de atajos en las pistas.
- El resultado se puede llevar a la expresión. El historial permite añadir la expresión actual y recuperar una anterior; recuperarla advierte que borrará la expresión actual.
- La interfaz mantiene tres calculadoras independientes en la misma ventana; la configuración revisada guarda ángulo, sistema numérico, memoria, agrupación y decimales por calculadora. La ayuda muestra botones para cambiar de teclado (1–5) y de calculadora.
- Las opciones de ventana (siempre encima, snap a bordes, bandeja, inicio con Windows, instancia única) se mencionan en la ayuda y el historial. No se ha medido ninguna.
- La ayuda dice que se puede usar Ctrl al pulsar un botón de función para insertar la función con paréntesis. Es una interacción a comprobar.

## 4. Dirección visual propuesta, sin fijar aún medidas

La interfaz de referencia es compacta y densa, de estilo escritorio clásico: gris de controles, azul de títulos y zonas de edición, acentos amarillos/verdes suaves y botones con relieve. La reconstrucción en iced requerirá componentes propios para reproducir esa apariencia. Antes de fijar medidas y paleta definitiva hay que obtener capturas de la versión 6.07 en el oráculo aislado, a tamaños conocidos y en cada estado; las miniaturas del CHM sirven para el inventario y la disposición general, no para medir píxeles con precisión.

Los textos del producto serán propios. No se copiarán literalmente párrafos de la ayuda ni se reutilizarán sus imágenes, iconos, logotipos o archivos de idioma.
