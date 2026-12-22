# Fase 5 — ayuda contextual y pestaña Idioma informativa

**Fecha:** 19‑12‑2026. **Estado:** octavo incremento de Fase 5 ejecutado. Ayuda pasa a tener temas propios (Atajos, Unidades, Columna, Ajustes), los botones **Ayuda** de las herramientas abren su tema sin cerrar la herramienta de fondo, y la pestaña **Idioma** ya está activa como información del estado provisional P‑002. No se añadió cambio de idioma ni se copiaron archivos `.lng`. No se ejecutó el oráculo.

> **Nota de estado (21-12-2026, D‑047):** se añadieron los temas y botones **Ayuda** de los gestores de funciones y variables (`HelpTopic::Functions`, `HelpTopic::Variables`), también sin cerrar el gestor. La ayuda de atajos se actualizó para reflejar que los atajos son globales y añade el filtrado del prompter. Detalle en [auditoría §7](../auditoria/estado-y-pendientes-2026-12-21.md).

> **Nota de estado (22-12-2026, D‑060):** los temas Unidades y Columna ahora se muestran dentro de la ventana independiente de su herramienta; el panel de Columna se estrecha a 340 px para caber en 360 px de cliente. Los demás temas siguen siendo capas de la ventana principal. Detalle en [ventanas de herramientas](ventanas-herramientas.md).

> **Nota de estado (22-12-2026, D‑061):** Configuración, Funciones y Variables también muestran su ayuda dentro de su ventana nativa independiente. Solo `HelpTopic::Shortcuts` sigue perteneciendo a la ventana principal. Detalle en [ventanas secundarias](ventanas-secundarias.md).

## 1. Evidencia aplicada

- [ajustes-resultados.md](../oraculo/ajustes-resultados.md): Language mostraba English, archivo de idioma externo y aviso de reinicio; el cambio English→Polski se aplicó tras reiniciar y algunos acentos se dañaban. La elección de idiomas del primer release sigue pendiente (P‑002). El producto tiene textos propios en español provisional, sin archivo de idioma externo.
- La ayuda propia de atajos y el diálogo About ya existían del incremento anterior. La pista/el Help del original en Units converter, Column of numbers y Program settings es parte de la interfaz observada; nuestros textos son propios y no copian párrafos del CHM.
- No se determinó el efecto de pistas, bandeja, inicio con Windows, ajuste a bordes ni separador de miles; siguen mostrándose como no disponibles en General.

## 2. Ayuda contextual

`App.help_topic: Option<HelpTopic>` sustituye al booleano anterior. `HelpTopic { Shortcuts, Units, Column, Settings }` es público y consultable con `help_topic()`; `help_open()` sigue siendo `is_some()`.

- **F1 / menú Ayuda → Índice de atajos:** abre/cierra `HelpTopic::Shortcuts` y, al abrirse desde F1, cierra las demás capas como antes.
- **Ayuda desde Units converter:** botón en el pie → `OpenHelp(HelpTopic::Units)`. Explica categoría, magnitud válida, selección roja/verde, recálculo, formato `...`, catálogo y límites de persistencia. Al cerrar la ayuda, la ventana del conversor sigue abierta con su estado.
- **Ayuda desde Column of numbers:** botón al pie de la ventana → `OpenHelp(HelpTopic::Column)`. Explica filas, operador por omisión, F2/Editar, `+ Fila`/`- Fila`/Limpiar, Opciones, `;`, errores y límites de persistencia.
- **Ayuda desde Program settings:** botón en los pies de General, Teclado e Idioma → `OpenHelp(HelpTopic::Settings)`. Explica recordar, configuración de teclados, siempre encima, rutas locales, opciones sin efecto e idioma.
- La capa de ayuda tiene título y textos por tema, 428×324, lista/scroll de 248 px y botón × que envía `CloseHelp` (cierra solo la ayuda). **ToggleHelp** con una ayuda contextual abierta la cierra; **OpenAbout** cierra la ayuda y viceversa.
- Las capturas: [pestaña Idioma](../fase2/capturas/ventana-ajustes-idioma.png) y [ayuda contextual de unidades](../fase2/capturas/ventana-ayuda-contextual.png).

## 3. Pestaña Idioma informativa

- `SettingsTab::Language` es una tercera pestaña activa (General, Idioma, Teclado); Publicación y Conexión siguen deshabilitadas.
- Capa de 448×318 con el mismo estilo y botones Aceptar/Guardar/Cancelar/Ayuda. Muestra:
  - «Idioma de la interfaz: Español (provisional)»;
  - explicación de que los textos son propios y la elección de idiomas del primer release sigue pendiente (P‑002);
  - idiomas observados en el original: English, Polski, Čeština;
  - que el original cargaba un archivo de idioma externo y avisaba de reinicio, mientras esta versión no incorpora archivos `.lng` ni cambio de idioma;
  - que no hay archivo de idioma externo: los textos propios se compilan con la aplicación.
- No hay botones ficticios de selección de idioma; Guardar/Aceptar siguen guardando las casillas/teclados si hubiera cambios en el borrador. Estado visible: «No hay cambios de idioma disponibles.» (o «Cambios guardados.» si se pulsó Guardar).
- No se traduce la interfaz ni se copian los `.lng` originales.

## 4. Pruebas y validación

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
cargo test --workspace --release --offline
cargo build -p rhex-app --offline
```

- **96 pruebas verdes**: 32 del núcleo y 64 de la aplicación.
- Nueva en [`tests/menus.rs`](../../crates/rhex-app/tests/menus.rs): `ayuda_contextual_conserva_la_herramienta_de_fondo` comprueba Units → ayuda conserva units, Column → ayuda conserva column, Ajustes → pestaña Idioma → ayuda conserva settings, y ToggleHelp cierra la ayuda contextual sin cerrar la herramienta.
- Se conservan las pruebas previas de menú Ayuda/About, siempre encima persistente, teclados, ajustes, formato, columna, unidades y expresiones.
- Capturas reales revisadas; los textos largos se ajustan dentro de la capa y el pie con Ayuda cabe en las herramientas.
- La utilidad temporal de captura se eliminó y el binario principal se reconstruyó.

## 5. Límites y pendientes

- El tema Shortcuts se probó con la ayuda existente; los temas Units/Column/Settings son textos propios basados en nuestra implementación, no la ayuda original.
- ~~Idioma queda informativo hasta que se decida P‑002~~ → **superado por D‑057 (22‑12‑2026):** la pestaña es ahora un selector real español/inglés, persistente y con cambio aplicado al guardar; ver [idiomas del primer release](../fase6/idiomas.md). Esta ficha conserva la evidencia histórica del incremento anterior.
- Opciones de sistema no verificadas siguen sin efecto y sin controles ficticios en General.
- Prueba manual real de clics y teclado sigue pendiente por la limitación conocida de entrada sintética de CUA.
