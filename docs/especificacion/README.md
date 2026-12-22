# Fase 0 — especificación en construcción

Tras aprobarse G0, la Fase 1 añadió el motor puro `crates/rhex-core` (sin UI); esta carpeta conserva la base documental de Fase 0. Reúne la documentación obtenida de la ayuda `.chm`, de los archivos de idioma `.lng` y de los recursos estáticos de `hexelon.exe`. El oráculo se ejecutó el 18-12-2026 y el usuario aportó/operó después las pantallas locales; los resultados, ya contrastados, están en `docs/oraculo/` y el resumen de entrega en [../g0/entrega-fase0.md](../g0/entrega-fase0.md). Cuando una hipótesis antigua difiera de una ficha de oráculo, prevalece la evidencia observada o el hueco declarado.

## Documentos

| Archivo | Contenido | Estado |
|---|---|---|
| [expresiones.md](expresiones.md) | Léxico, 13 operadores/formas, catálogo de 41 funciones y 8 constantes, preguntas de precedencia, dominio y formato | Base documental contrastada en la primera campaña; ver `../oraculo/resultados.md` |
| [casos-expresiones.tsv](casos-expresiones.tsv) | 147 casos transcriptos de la ayuda, con tema, entrada, resultado documentado, modo angular y nota | Documental; su contraste observado está en `../oraculo/resultados.md` y `casos-verificados.tsv` |
| [errores.md](errores.md) | Clasificación de las 216 entradas de error del `.lng` y tandas mínimas de contraste | Pistas estáticas, no comportamiento verificado |
| [unidades.md](unidades.md) | Interfaz documentada, categorías y límites del inventario de unidades | Contrastado con el oráculo; ver `../oraculo/unidades-resultados.md` |
| [unidades-catalogo.tsv](unidades-catalogo.tsv) | 170 etiquetas inglesas con clave `.lng` y categoría probable | Evidencia del `.lng`; la UI real muestra 169 (no aparece `dyne per centimetre^2`). Usar `../oraculo/unidades-categorias.json` para la lista real |
| [interfaz.md](interfaz.md) | Mapa de ventanas, capturas de la ayuda, componentes y estados mencionados | Inventario inicial + notas reales; complementar con las fichas de `docs/oraculo/` (ventana principal, prompter, columna, ajustes, usuario) |
| [chart2d.md](chart2d.md) | Recursos de los dos formularios y preguntas críticas | **No accesible en la UI real 6.07**: el menú Tools no lo ofrece; recursos aparentemente vestigiales. Ver `../oraculo/chart2d-resultados.md` |

## Evidencia y límites

- Se descomprimieron ambos CHM con `hh.exe -decompile` en carpeta temporal; los archivos normalizados y las copias UTF-8 de los `.lng` son de análisis y no se distribuyen.
- Las citas H corresponden a temas de la ayuda inglesa 6.07; L a `english.lng`; R a recursos del ejecutable. No se usó internet para estas conclusiones.
- 147 casos documentales cubren al menos un ejemplo de cada una de las 41 funciones nombradas, además de operadores y constantes. Su `esperado_documentado` no es un oráculo: incluye erratas, comas decimales, precisiones dispares y contradicciones. No deben convertirse en expectativas de tests sin el contraste.
- Una fila «documental» puede ser falsa en 6.07 por errata o cambio de versión. Probar no es opcional.

## Estado del entorno de prueba

- Windows Sandbox no está instalado. Docker Desktop solo tiene motor Linux y no sirve como oráculo nativo.
- El usuario autorizó y se creó la cuenta local estándar temporal `rhex_oracle`, la copia aislada del original en su perfil y la regla de firewall saliente limitada a esa copia. El detalle y los controles están en [../oraculo/resultados.md](../oraculo/resultados.md).
- El original se está ejecutando **solo como esa cuenta y desde la copia aislada**. El perfil real `%APPDATA%\HEXelon` conserva el mismo SHA-256 y la instalación de `Legacy_app` permanece intacta.
- La cuenta, la regla y la copia temporales ya fueron eliminadas y su ausencia verificada. `docs/g0/entrega-fase0.md` resume lo verificado y los huecos antes de G0.

## Estado al 19-12-2026

La Fase 0 quedó consolidada y **G0 fue aprobado** por el usuario el 19-12-2026 con los huecos residuales. Chart 2D quedó excluido (D-008). Se verificaron unidades, historial/persistencia, prompter, columna de números, ajustes, teclados, funciones/variables de usuario, memoria, portapapeles y botones Undo/Redo; los límites residuales (redondeo fino, semántica completa de Undo/Redo, validaciones de nombres, etc.) están declarados en [../g0/entrega-fase0.md](../g0/entrega-fase0.md). El banco de expresiones tiene 658 filas únicas observadas (657 expresiones y una acción de botón); no confundirlo con los 147 documentales. La **Fase 1 está ejecutada** como motor puro en `crates/rhex-core`, sin interfaz, y validada contra ese banco; ver [../fase1/motor-expresiones.md](../fase1/motor-expresiones.md). No hay aislamiento temporal activo.
