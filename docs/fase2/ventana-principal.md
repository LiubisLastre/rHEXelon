# Fase 2 — ventana principal y calculadora

> **Nota de estado (21-12-2026):** esta ficha conserva el estado histórico de sus incrementos iniciales. Varias frases sobre el prompter, menús, persistencia y pruebas manuales ya están superadas; el estado vigente está en [`AGENTS.md`](../../AGENTS.md) y [`docs/pendientes.md`](../pendientes.md).

**Fecha:** 19‑12‑2026. **Estado:** tres incrementos de Fase 2 ejecutados: ventana principal sobre iced, persistencia local propia y conjuntos de teclado 1–5. La ventana propia está capturada y revisada. La entrada sintética de Computer Use no llega a winit, así que la interacción manual con ratón/teclado sigue pendiente de que la pruebe el usuario.

## 1. Punto de partida

El motor de Fase 1 estaba validado con 657/657 expresiones del oráculo. El usuario pidió continuar; conforme al plan se inició la Fase 2 sin trasladar lógica matemática a la interfaz.

## 2. Entregable

[`rhex-app`](../../crates/rhex-app/Cargo.toml), con biblioteca y binario:

- **`app.rs`:** estado y transiciones de la ventana; se prueba sin bucle gráfico.
- **`view.rs`:** widgets iced y capas superpuestas.
- **`theme.rs`:** paleta, bordes, sombras y estilos propios; no hay recursos gráficos del original.
- **`catalog.rs`:** 49 entradas del prompter construidas desde el catálogo de `rhex-core`.
- **`keyboard.rs`:** cinco conjuntos de teclado de 24 posiciones configurables.
- **`storage.rs`:** persistencia local propia en texto versionado.
- **`main.rs`:** entrada mínima; delega en `rhex_app::run`.

La dependencia gráfica es **iced 0.13.1** con `wgpu` y `tiny-skia`. iced 0.14.0 estaba incompleto en la caché offline (faltaban crates hermanos como `iced_debug`) y no se descargó nada de la red. `rhex-core` no depende de iced.

## 3. Ventana y disposición

La captura de referencia mide 455×399. La ventana propia mide **457×399** en el escritorio de captura: 2 px de más en ancho por los bordes del sistema y la misma altura exterior. El área cliente es 455×367, no redimensionable. La primera prueba tenía 457×411 y abría una consola; se corrigió con `#![windows_subsystem = "windows"]` y reduciendo la altura cliente.

**Actualización D‑049 (21‑12‑2026):** esta medida corresponde al estado histórico con marco nativo. Desde D‑049 la ventana no tiene decoración del sistema: mide 455×406 con una línea visible del editor, incluye una barra de título propia de 30 px y puede crecer hasta 455×649 para mostrar hasta diez líneas. El detalle y las capturas vigentes están en [barra de título y editor](../fase5/barra-titulo-y-editor.md).

**Actualización D‑069 (22‑12‑2026):** la ventana vigente mantiene la barra de título propia de 30 px y el ancho de 455 px, añade una barra de menús de 24 px y estrena la paleta de tarjetas claras. Con una fila mide **455×448** y con siete **455×610**; el editor conserva 29 px + 27 px por fila. El detalle y las capturas actuales están en [rediseño de la ventana principal](../fase5/rediseno-ventana-principal.md).

### Centrado inicial (21-12-2026)

La ventana se abre centrada en el monitor actual, a petición del usuario. `run_with_app` declara `window::Position::Centered`; como iced 0.13.1 centra el tamaño cliente de 455×367 y deja el marco del sistema desplazado respecto al centro, el primer `Message::WindowReady` lanza una única corrección con `rhex_platform::center_window_on_screen`. Esta consulta `GetWindowRect`, el monitor actual (`MonitorFromWindow`/`rcMonitor`) y el DPI, y mueve la ventana al origen centrado con `window::move_to`. Usa la pantalla completa (no el área de trabajo) y no vuelve a ejecutarse al arrastrar.

Verificación real en un monitor de 1920×1080 a 96 DPI: rectángulo exterior Win32 `(724,337) 471×406`, centro a −0,5 px en X y 0 px en Y respecto al centro de la pantalla; marco visible DWM `(731,337) 457×399` (el rectángulo de Win32 incluye bordes invisibles). La posición final ya estaba aplicada cuando apareció el título de la ventana. Nuevas unitarias `centra_el_exterior_en_el_monitor_actual` y `centra_en_un_monitor_secundario_desplazado` en `rhex-platform`; **109 pruebas verdes** (34 núcleo, 4 plataforma, 71 app). Sin ejecución del oráculo; no se probó en otro DPI ni con varios monitores físicos.

La disposición reproduce la jerarquía de la referencia con recursos propios:

1. fila superior con pestañas 1–3 de calculadora y rótulos de menú;
2. panel azul con estado, línea `info`, resultado grande a la derecha, error en línea y editor;
3. fila de historial, `abc→Abc` y ángulos `deg`/`rad`/`grad`;
4. barra de deshacer/rehacer, botones de conjunto 1–5 y desplegable;
5. botonera izquierda de funciones/operadores y derecha de dígitos;
6. barra inferior con Funciones, Variables, M+, M−, MR, MC y memoria;
7. asa inferior decorativa.

Paleta medida de la referencia y aplicada en código: panel `#a6d6ff`, texto `#12446c`, estado `#4f88a7`, barra `#3b657c`, selección `#ffd74d` y grises de controles. Los textos visibles son propios; el español de la interfaz es provisional (P‑002).

### Capturas propias

- [Ventana inicial](capturas/ventana-inicial.png)
- [Sesión poblada, resultado `hex: 09` y memoria 3](capturas/ventana-sesion-poblada.png)
- [Historial superpuesto](capturas/ventana-historial.png)
- [Prompter con `2+Si` autocompletado a `Sign`](capturas/ventana-prompter.png)
- [Conjunto de teclado 2 en nuestra ventana](capturas/ventana-teclado-2.png)
- [Conjunto de teclado 3 en nuestra ventana](capturas/ventana-teclado-3.png)

Estas capturas son evidencia de verificación, no recursos de la aplicación. Se generaron con el binario real y una utilidad temporal que arrancaba la misma vista con un estado poblado mediante `run_with_app`; la utilidad no quedó en el repositorio. La utilidad no escribía en `%APPDATA%`.

## 4. Funcionalidad implementada

### Tres calculadoras y edición

Cada calculadora conserva expresión, cursor, resultado, error, ángulo, base y pila de deshacer/rehacer. Los botones 1–3 y Ctrl+Tab cambian de calculadora. Memoria e historial son compartidos.

El editor iced admite inserción, borrado, movimiento, selección, copiar/cortar/pegar y Ctrl+A. La evaluación se delega siempre en `rhex-core`. Los errores se muestran en español propio; la entrada vacía dice «Falta una fórmula.» y el desbordamiento de `Exp` abre el modal correspondiente.

Cada tecla de función inserta el nombre con `(` para completar la llamada; las de operadores insertan su forma matemática (`^`, `%`, `!`, comparaciones, etc.). «Llevar res.» sustituye la expresión completa por el resultado decimal automático, como un paso de deshacer, sin concatenarlo en el cursor. Ctrl+Enter ejecuta la misma acción y Ctrl+Del borra la expresión.

### Ángulos y bases

Cada calculadora tiene su modo `deg`/`rad`/`grad` y base `bin`/`oct`/`dec`/`hex`. Cambiar cualquiera recalcula la expresión activa y no altera las demás. Las salidas en base no decimal usan el error en línea cuando el resultado no es convertible.

### Memoria

- M+ y M− usan el último resultado válido de la calculadora activa.
- Ante error en línea no modifican la memoria.
- El desbordamiento abre un modal y conserva memoria, expresión y resultado anteriores.
- MR inserta el literal de memoria en el cursor aunque la expresión esté en error.
- MC pone la memoria a cero sin tocar la expresión ni el resultado.

### Deshacer y rehacer

Botones de flecha y Ctrl+Z/Ctrl+Shift+Z/Ctrl+Y usan una pila propia por calculadora. Solo las acciones que cambian el texto apilan; mover el cursor o seleccionar no lo hace. Entradas sucesivas de un carácter producen pasos individuales; una inserción o pegado en bloque se agrupa como una edición (GAP‑U1).

### Historial

`hist +` y Ctrl+Insert añaden la expresión con resultado, con confirmación modal; solo se admite un resultado válido. `hist` y Ctrl+H abren o cierran la ventana, con lo más reciente arriba. Cada entrada tiene expresión, `= resultado` y botón rojo de borrado. Un primer clic resalta; el segundo clic consecutivo pide confirmación y sustituye la expresión activa. Cancelar no cambia la expresión.

Durante la verificación visual se encontró y corrigió un pánico de iced: el contenido del historial usaba un espaciador de altura `Fill` dentro de `scrollable` («scrollable content must not fill its vertical scrolling axis»). La captura [ventana-historial.png](capturas/ventana-historial.png) corresponde ya a la versión corregida.

### Prompter

- Espacio con el foco en el editor abre el catálogo de 41 funciones y 8 constantes ordenado alfabéticamente.
- El token alfanumérico final se autocompleta con la primera coincidencia; Escape restaura exactamente lo tecleado.
- Flechas mueven la selección; Enter confirma; un clic solo selecciona y un segundo clic consecutivo confirma.
- La confirmación sustituye el token parcial por el nombre canónico **sin añadir paréntesis** y deja una única entrada de deshacer con el texto originalmente tecleado.
- La línea `info` muestra la firma breve de la selección. Funciones en negro; constantes en verde con `Nombre = valor`.
- No se implementan filtrado al teclear dentro de la lista ni variables/funciones de usuario en ella (GAP‑P1).

### Persistencia local

Formato propio `rhex-sesion=1` en **`%APPDATA%\rhex-app\sesion.txt`**, nunca en `%APPDATA%\HEXelon`.

- Guarda calculadora activa, tres expresiones, ángulos, bases, memoria como 80 bits x87 exactos e historial. Las cadenas van en hexadecimal UTF‑8.
- Escritura con archivo temporal y reemplazo; lectura estricta ante cabecera, valores, memoria no finita, historial incompleto o excesivo y Unicode inválido.
- `App::new()` no toca disco; las pruebas inyectan rutas temporales. `run()` carga la ruta por defecto, restaura si existe y activa el guardado tras cada interacción.
- `RememberOptions` controla la restauración de ángulo, sistema numérico, expresión y memoria. El historial se restaura siempre.
- **Casillas de «recordar» (actualizado 19‑12‑2026):** las cuatro están **desmarcadas** por omisión y se editan en la pantalla de ajustes; se guardan en `%APPDATA%\rhex-app\ajustes.txt` (`rhex-ajustes=1`). La provisionalidad D‑013 quedó superada por D‑017. El campo `remember` de la instantánea de sesión ya no es la fuente de verdad al restaurar.

## 5. Conjuntos de teclado 1–5

La evidencia anterior no identificaba los diseños 2–5. Con la nueva autorización del usuario se recreó brevemente el oráculo aislado: cuenta estándar `rhex_oracle`, copia de `hexelon.exe` con SHA‑256 `78F15B6C…ED3F3`, regla de firewall saliente limitada a la copia y perfil desechable. El perfil real no se utilizó.

Para leer cada conjunto sin interactuar con diálogos, se colocó el `ButtonDefN` de `keyboard.ini` como `ButtonDef1` en el perfil desechable y se capturó la ventana del original. Los códigos se asignaron a las 24 posiciones de la botonera izquierda en orden de filas, omitiendo la tecla C fija. La asignación se contrastó con los códigos compartidos entre conjuntos.

### Conjunto 1 (por omisión)

| Fila | Botones (sin C) |
|---|---|
| 1 | + · − · * · / |
| 2 | Sin · Cos · Tan · ( · ) |
| 3 | ASin · ACos · ATan · N^x · √x |
| 4 | Pi · Exp · LogN · ! · % |
| 5 | Bin · Oct · Hex · Div · Mod |

### Conjunto 2

| Fila | Botones (sin C) |
|---|---|
| 1 | BitAnd · BitOr · BitNot · BitXor |
| 2 | Sin · Cos · Tan · BitLeft · BitRight |
| 3 | ASin · ACos · ATan · == · <> |
| 4 | SinH · CosH · TanH · < · > |
| 5 | And · Or · Not · <= · >= |

### Conjunto 3

| Fila | Botones (sin C) |
|---|---|
| 1 | Ln · Log2 · Log10 · LogN |
| 2 | Int · Abs · Mod · Div · Exp |
| 3 | Sign · AverageA · N^x · √x · Bin |
| 4 | Combinations · Permutations · Variations · Pi · Oct |
| 5 | CombinationsA · PermutationsA · VariationsA · Euler · Hex |

En nuestra botonera los nombres largos se recortan como en la captura original: `Combi...`, `Permut...`, `Variati...`.

### Conjuntos 4 y 5

Las 24 posiciones están sin asignar (`?0`) en el archivo original. Al mostrarlos como `ButtonDef1`, el original dibuja las 24 teclas **vacías y deshabilitadas**, conservando C activa. Se capturaron ambos y se implementan como huecos vacíos.

Capturas del oráculo aislado: [conjunto 2](capturas-oraculo/teclado-conjunto-2.png), [conjunto 3](capturas-oraculo/teclado-conjunto-3.png), [conjunto 4 vacío](capturas-oraculo/teclado-conjunto-4-sin-asignar.png), [conjunto 5 vacío](capturas-oraculo/teclado-conjunto-5-sin-asignar.png).

### Atajos y corrección de una atribución anterior

- Ctrl+1…5 seleccionan el conjunto (documentado en la ayuda y comprobado en el mapeo de códigos); Ctrl+Tab cambia de calculadora; Ctrl+Del borra; Ctrl+Enter reemplaza la expresión por el resultado (D‑058). Ctrl+Q (sistema numérico), Ctrl+W (ángulo) y los atajos de memoria, corrección de grafía y calculadora anterior se enlazaron en el tercer incremento de Fase 5.
- **Corrección:** la inferencia anterior «B16 cambió de `a48` a `a39`, probablemente Abs» no se sostiene. La evidencia nueva muestra `a48=Exp`, **`a39=ACos`**, `a47=Abs`. El `keyboard.ini` real actual tiene `a39` en B11 y B16, es decir, ACos también en la cuarta fila; no se deduce de ahí que el nombre visible de B16 sea Abs. Se corrige la atribución y no se usa ese archivo personalizado como diseño por omisión.

### Limpieza del oráculo

Se cerraron todas las instancias y se eliminaron la cuenta `rhex_oracle`, la regla de firewall, los perfiles temporales, la copia y la credencial cifrada; ausencia verificada. Los hashes de la configuración real quedaron intactos: `hexelon.ini` `35008BD10BC684B13560A38995C7834EE3B62925555BFBA2A42318A3466C2A44` y `keyboard.ini` `6904D12A9C9149F94110AD648938D2640B611DDA67003C66FB1AC11BE409671F`. No quedó proceso `hexelon`. El análisis de ayuda se hizo sobre una extracción temporal en `target/`, ya eliminada.

## 6. Pruebas y verificación

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
cargo test --workspace --release --offline
cargo build -p rhex-app --offline
```

- **48 pruebas verdes** en debug y release: 22 del núcleo y 26 de la aplicación (7 unitarias de catálogo/teclados/persistencia, 13 de estado y 6 de persistencia en archivos temporales).
- La regresión del núcleo mantiene **657/657 expresiones** y la distinción entre función conocida sin paréntesis (`IncompleteExpression`) y nombre desconocido.
- Las pruebas de estado cubren, además de lo anterior, conjuntos 1–5 y sus huecos, huecos en blanco y Ctrl+Tab.
- **Verificación visual real:** se abrió `rhex-app.exe` con CUA, se capturó la ventana y se corrigieron consola, tamaño, glifos ausentes (`↶/↷/▾` → `←/→/▼`), placeholder, altura y el pánico del historial. Se generaron capturas de sesión poblada, historial, prompter y teclados 2–3 con la vista real.
- **Límite de interacción:** `cua.getApp` y las capturas funcionaron, pero `typeText`, `pressKey` y los clics dirigidos a la ventana no produjeron cambios en el editor ni en los botones iced/winit; la activación en primer plano fue `foregroundChanged: false`. La UI se validó con estado sembrado y pruebas de estado, no con teclado/ratón real. El usuario debe probar la interacción manual; no se afirma verificada.
- No hay persistencia de la selección de conjunto de teclado: al reabrir se vuelve al conjunto 1. Tampoco hay persistencia de la pila de deshacer.

## 7. Pendientes y próximo incremento

1. Probar manualmente la interacción real con ratón/teclado en la ventana (la entrada sintética CUA no llega a winit).
2. Implementar menús desplegables, `abc→Abc` y la pantalla de ajustes con las casillas de «recordar»; alinear los valores por omisión con el original (D‑013).
3. Implementar los gestores locales de funciones/variables de usuario (Fase 3) y después herramientas y ajustes (Fases 4–5).
4. Enlazar los atajos documentados restantes (Ctrl+Q, Ctrl+W y los de memoria con Shift+Ctrl).

No se ha añadido red, bandeja ni efectos de sistema no verificados. Los gestores de usuario, el conversor de unidades y los ajustes generales se añadieron en las fases 3–5; la columna de números y las demás pestañas de ajustes siguen pendientes. `Legacy_app/` y `reference/` siguen excluidos por `.gitignore`.
