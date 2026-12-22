# Chart 2D — dosier estático preliminar

**Estado:** recursos VCL y cadenas del archivo de idioma, contrastados con la UI real el 18-12-2026. **El menú Tools de la copia aislada 6.07 solo ofrece Units converter, Currency converter y Column of numbers: no hay orden Chart 2D accesible.** Ver [../oraculo/chart2d-resultados.md](../oraculo/chart2d-resultados.md) y la captura `capturas/menu-herramientas-real.png`. Los formularios existen en los recursos pero parecen vestigiales/deshabilitados. No se pudo abrir la herramienta. Todo lo relativo a eje, muestreo, fórmulas o formato de archivo es **hipótesis estática sin comportamiento observado**, no una especificación. Se recomienda sacar Chart 2D del alcance inicial mientras no exista una entrada real en la versión de referencia.

## 1. Evidencia de existencia

- `english.lng`, sección `[FrmMain]`, clave 28: menú `Tools > Chart 2D` («Chart 2D»). Otros dos idiomas contienen la misma sección traducida.
- Recursos RCDATA del ejecutable: `TFRMCHART2D` (4.137 bytes de datos de formulario) y `TFRMCHART2DSERIA` (2.950 bytes). Son formularios VCL propios; no se observa un control de una biblioteca de gráficas de terceros en la lista de componentes.
- En `%APPDATA%\HEXelon\user` existen directorios `chart\en` (observados antes de cualquier ejecución nuestra). Sugiere almacenamiento local de gráficas, pero su contenido y formato no se han inspeccionado ni se usarán datos previos como fixtures.
- El historial de versiones antiguas menciona mejoras de «chart» hasta 4.10; el tema actual del CHM ya no documenta la herramienta.

## 2. Formulario principal `TFrmChart2D`

Los nombres de componentes y sus eventos presentes en los recursos indican la siguiente estructura probable:

| Grupo | Componentes observados | Interpretación pendiente de confirmar |
|---|---|---|
| Superficie de dibujo | `TPaintBox PBox` con eventos de pintado y ratón; `TLabel LabelPosKursor` | El gráfico se dibuja a medida; puede mostrar coordenadas/serie bajo el cursor |
| Barra de estado | `TStatusBar StatusBar1` con `Panels` | Información de estado; contenido desconocido |
| Series | `TCheckListBox ListBoxSeria`, con tres cadenas de ejemplo en tiempo de diseño (`sss…`, `ddd…`, `fff…`) | Lista de series con casilla para activar/desactivar. El significado real de las casillas y el texto de cada fila están por observar |
| Gestión de series | `TButton ButtonCreate`, `ButtonEdit`, `ButtonDelete`, casillas/menús equivalentes | Crear, editar y eliminar series |
| Desplazamiento | `TSpeedButton ButRight`, `ButLeft`, `ButBottom`, `ButTop` | Mover la vista a derecha, izquierda, abajo y arriba |
| Escalas | `TSpeedButton ButSkalaXplus`, `ButSkalaXminus`, `ButSkalaYplus`, `ButSkalaYminus` | Botones de zoom o cambio de escala X/Y; dirección exacta por medir |
| Menú Archivo | `SaveDialog_Wykres`, `OpenDialog_Wykres`; extensión por defecto `*.ch2`; ítems con eventos de abrir, guardar y cerrar | Guardar y abrir gráficas en un formato propio; también hay un ítem de cierre |
| Menú Edición | Ítems de crear, editar y eliminar serie; ítem de parámetros del gráfico | La gráfica tiene parámetros propios además de los de cada serie; controles y valores aún no identificados |
| Ayuda | Ítem de índice y eventos de teclado, cierre, destrucción, resize y show | Hay atajos propios de la ventana; falta observarlos |
| Otros formularios | `TFrmChart2DSeria` | Diálogo de edición de serie |

No debe confundirse la plantilla en tiempo de diseño de `ListBoxSeria` con gráficas reales: son cadenas de ejemplo.

## 3. Formulario de serie `TFrmChart2DSeria`

| Grupo del formulario | Componentes observados | Pregunta para el oráculo |
|---|---|---|
| Tipo | `TComboBox ComboBoxRodzaj` con estilo de lista desplegable | ¿Qué tipos de serie/función ofrece y en qué orden? No están en la ayuda |
| Fórmulas | Dos `TRichEdit`: `RichEdit_Formula1`, `RichEdit_Formula2`, con etiquetas propias | ¿Son dos funciones simultáneas, dos ramas, intervalos o entradas alternativas? ¿Qué sintaxis adicional admiten? |
| Apariencia | `TPanel PanelColor`, `TButton ButtonColor`, `TColorDialog ColorDialog`; `TSpinEdit SpinEditWidth` con mínimo, máximo y valor | Colores disponibles, valor inicial y rango de grosor. La serie parece tener color y grosor configurables |
| Rango | `TEdit EditOd`, `EditDo`, `EditKrokow` bajo un grupo de «rango» | Valores desde, hasta y paso/krok. ¿Inclusivos? ¿Qué pasa con paso cero/negativo? ¿Cómo se relaciona con la cantidad de muestras? |
| Nombre | `TEdit EditNazwa` con longitud máxima | Nombre visible en la lista/leyenda; límites y unicidad desconocidos |
| Acciones | `ButtonZapisz`, `ButtonAnuluj`, `ButtonHelp` | Guardar, cancelar y ayuda. ¿Validación al guardar? ¿Cancelar revierte cambios? |
| Diálogos y eventos | `OnShow`, `OnClose`, `OnClick`, etc. | No aportan comportamiento hasta ejecutar |

## 4. Incógnitas críticas para especificar Chart 2D

1. Cómo se abre desde Tools > Chart 2D: ¿ventana independiente, modal, integrada? ¿Se puede tener más de una?
2. Cuántas series admite, cómo se ordenan, si se dibujan superpuestas y cómo se representa cada una (color, grosor, nombre, visibilidad).
3. Qué tipos de función admite la lista y cuántas fórmulas usa cada tipo. La existencia de dos editores no demuestra por sí sola dos curvas ni una función paramétrica.
4. Gramática disponible: ¿solo variable `x`?, ¿funciones de usuario?, ¿parámetros?, ¿expresiones definidas a trozos?, ¿intervalos discontinuos?
5. Cómo convierte rango y paso en puntos: número de muestras, precisión, puntos fuera de dominio, saltos, asíntotas, valores enormes, comportamiento si x no es uniforme.
6. Límites de ejes: si son automáticos o manuales, relación de aspecto, márgenes, rejilla, etiquetas, unidades, representación de números, tema y tamaño de la superficie de dibujo.
7. Semántica exacta de botones de desplazamiento y escala: ¿cuánto desplazan/amplían? ¿Hay rueda, arrastre o teclado?
8. Qué guarda `.ch2`: serie, fórmulas, rango, estilo, vista, ejes. ¿Es texto o binario? ¿Tiene versión? ¿Qué pasa con archivo inválido o de otra versión?
9. Errores y validación, textos visibles, idioma de la herramienta. El `.lng` inglés no contiene una sección propia de Chart 2D; parte de los recursos podría estar en polaco.
10. Si imprime o exporta imagen; no aparece evidencia de eso en los componentes observados.

## 5. Cómo obtener el dosier definitivo (próxima tanda con el oráculo ya operativo)

- Abrir la herramienta en el perfil desechable y guardar capturas de la ventana vacía, con una serie, con varias, con cada tipo de la lista y con los botones de escala/desplazamiento tras cada acción.
- Crear series con fórmulas sencillas y casos conocidos; transcribir valores del cursor/estado si existen. Probar fórmulas inválidas, rangos vacíos o invertidos y pasos extremos.
- Guardar una gráfica mínima con el diálogo del original en el perfil aislado, cerrar y reabrir; analizar el archivo generado como **resultado de nuestra prueba**, no como recurso a copiar. Hacer una segunda versión cambiando un solo campo para diferenciar qué guarda.
- Contrastar con la documentación histórica solo como pista; ninguna conclusión de este documento se marca verificada hasta la observación.

Hasta completar lo anterior, Chart 2D sigue en alcance pero su implementación está condicionada; no se estima como «ya especificada» ni se rellena con una biblioteca de gráficas supuesta.
