# Ventanas independientes de las herramientas — D‑060

**Fecha:** 22‑12‑2026. **Estado:** implementado para las dos herramientas del menú Herramientas: el conversor de unidades y la columna de números. Ajustes, historial, gestores de usuario, ayuda y diálogos siguen siendo capas de la ventana principal.

> **Ampliación D‑061 (22‑12‑2026):** el usuario señaló que faltaban ventanas por convertir. Configuración, Historial y los gestores de Funciones y Variables se convierten también en ventanas independientes; esta ficha describe D‑060 (Unidades y Columna). La ampliación está en [ventanas secundarias](ventanas-secundarias.md). Las frases de esta ficha sobre Ajustes, Historial y gestores como capas describen el estado previo a D‑061.

> **Actualización D‑066 (22‑12‑2026):** las seis ventanas independientes se rediseñaron. Unidades y Columna usan ya la barra de título propia (`decorations: false`) y nuevos tamaños totales (520×480 y 430×450); se sustituyen los marcos nativos, tamaños cliente y estilos descritos en esta ficha. La arquitectura de daemon, foco, ayuda, cierre nativo y persistencia sigue vigente. Detalle en [rediseño de las ventanas secundarias](rediseno-ventanas-secundarias.md).

## 1. Petición y alcance

El usuario pidió «Implementa conversión de las herramientas en ventanas independientes». La ficha de pendientes distinguía expresamente **Unidades y Columna** como las herramientas que aún eran capas y que el original muestra como ventanas independientes. Este incremento convierte esas dos herramientas en ventanas nativas de nivel superior del mismo proceso. No cambia el resto de capas de la ventana principal, ni añade funciones nuevas a las herramientas.

## 2. Arquitectura

- `rhex-app` pasa de `iced::application` a `iced::daemon`: la ventana principal se abre explícitamente con `window::open` y la crea `run_with_app`. El daemon no termina al cerrarse la última ventana; la salida se pide con `iced::exit()`.
- `App` conserva los identificadores `main_window`, `units_window` y `column_window`. Los dos últimos se asignan de forma síncrona con el `Id` que devuelve `window::open` y se liberan al cerrar. Las ventanas de herramienta son únicas: volver a pulsar F8 o Herramientas → Columna restaura, enfoca y reutiliza la existente sin reiniciar su estado.
- `view(app, window::Id)` despacha por identificador: vista principal, conversor o columna. Un identificador ya cerrado recibe una vista vacía durante el último redibujado, nunca la calculadora por error.
- Las herramientas ya no se apilan en `view` ni cuentan para `blocks_main_input`: pueden convivir entre sí y con la ventana principal, que sigue aceptando escritura y atajos. Los gestores y ajustes de la ventana principal tampoco cierran ya las herramientas.
- Las ventanas de herramienta usan decoración nativa (título, mover, minimizar y X del sistema), icono propio, tamaño fijo no redimensionable y título localizado: «Conversor de unidades» / «Columna de números». El tamaño cliente es **448×358** para Unidades y **360×362** para Columna. Se retiran las cabeceras y la «×» internas que duplicaban el marco; las listas del conversor y la tabla de la columna ocupan el alto disponible.
- Las ventanas se abren centradas y heredan el nivel `AlwaysOnTop` si la principal lo tiene activado; al alternar «Siempre encima» se actualizan la principal y las herramientas abiertas. Las tareas de arrastre, minimizar, cerrar, redimensionar, bandeja, icono, ajuste a bordes, centrado y escucha de instancia única reciben ahora el identificador de la ventana principal en vez de usar `get_latest()`, que con varias ventanas podía actuar sobre una herramienta.
- La ayuda contextual de cada herramienta se dibuja dentro de su propia ventana. El panel de ayuda de la columna se estrecha a 340 px para caber en sus 360 px de cliente; el de unidades conserva 428×344 y cabe en 448×358. Cerrar la ayuda no cierra la herramienta.
- El teclado llega con el identificador de ventana (`Message::WindowKeyPressed`): F8 en la ventana del conversor la cierra (como anuncia su pie), F2 en la ventana de la columna edita la fila seleccionada y el resto de teclas de una herramienta no ejecutan atajos de la calculadora. F2 en la ventana principal vuelve a abrir Funciones. Los clics de botones ya no dependen del foco de ventana.
- El cierre con la X nativa llega como `window::close_events() -> Message::WindowClosed(id)`. Para la columna se recuerda su instantánea y se persiste como antes; para las unidades se descarta su estado; para la principal se termina el daemon. Los botones Cerrar/× existentes limpian el estado y piden `window::close(id)`. La bandeja, `WM_CLOSE` y la instancia única de la ventana principal no cambian.

## 3. Archivos implicados

- `crates/rhex-app/src/lib.rs`: daemon, apertura inicial, títulos, suscripciones de teclado por ventana y cierre de ventanas.
- `crates/rhex-app/src/app.rs`: identificadores de ventana, `WindowKeyPressed`, `WindowClosed`, apertura/enfoque/cierre de herramientas, tareas dirigidas a la ventana principal y exclusión de las herramientas del bloqueo de entrada.
- `crates/rhex-app/src/view.rs`: despacho por ventana, vistas independientes sin marco interno duplicado, ayuda dentro de la herramienta y panel de ayuda estrecho para Columna.
- `crates/rhex-app/tests/tool_windows.rs`: convivencia, reutilización, cierre, foco de teclado y ayuda contextual.
- `crates/rhex-app/tests/column_persistence.rs`: cierre nativo de la columna con persistencia.

## 4. Validación

- **198 pruebas verdes en debug y release** (41 `rhex-core` incluyendo 1 doctest, 20 `rhex-platform` y 137 `rhex-app`), 657/657 expresiones y 310/310 unidades. Nuevas: 4 integraciones en `tests/tool_windows.rs` y 1 en `tests/column_persistence.rs`. Se actualizan dos expectativas antiguas que suponían que Herramientas y gestores se cerraran mutuamente.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --offline -- -D warnings`, build debug/release y `cargo test --workspace --offline` / `--release` limpios.
- Comprobación con la aplicación real: se abrió el binario de debug con una carpeta de datos aislada; F8 abrió una ventana decorada «Conversor de unidades» de 450×390 exteriores (448×358 cliente + marco) y, con la ventana principal enfocada, Alt+T, flecha abajo, flecha abajo, Enter abrió «Columna de números» de 362×394 exteriores (360×362 cliente). Las tres ventanas permanecieron abiertas a la vez y la calculadora principal mantuvo su tamaño 455×410. Capturas reales:
  - [Conversor de unidades independiente](capturas/ventana-independiente-unidades.png)
  - [Columna de números independiente](capturas/ventana-independiente-columna.png)
  - [Ventana principal con ambas herramientas abiertas](capturas/ventana-principal-con-herramientas.png)
- En la misma instancia real se comprobó que un segundo F8 en la principal **reutiliza la misma ventana** del conversor (no aparece otra), que el botón **Cerrar nativo** de Unidades y de Columna (invocado con el patrón `Invoke` de UI Automation) cierra solo esa ventana y deja viva la principal, y que **Archivo → Salir** con el conversor abierto termina el proceso. Esas rutas confirman `window::open`, el enfoque sin duplicar, `window::close_events`/`WindowClosed` y `iced::exit()` en ejecución real.
- La sesión de CUA quedó marcada como `USER_ACTIVE` al intentar escribir en la columna, por lo que **no se completó** la prueba sintética de escritura/edición, F2/F8 dentro de cada herramienta, foco visible tras reabrir ni la relación con la bandeja. Esas rutas están cubiertas por pruebas de estado y mensajes; la comprobación manual con ratón y teclado reales queda pendiente.

## 5. Límites y pendientes

- Las dos herramientas son no modales y no se redimensionan; sus tamaños son fijos. El texto visible de la ayuda de la columna se ajusta al ancho de su panel, pero el resto de ayudas y capas sigue en la ventana principal.
- No se ha contrastado con el original la posición exacta de las ventanas, el comportamiento de F8/F2 dentro de ellas, el cierre de la principal con herramientas abiertas, ni su relación con la bandeja. La decisión de convertirlas en ventanas independientes es del usuario (D‑060); los detalles de foco y ciclo de vida son decisiones propias documentadas aquí.
- Ajustes, historial, gestores de funciones/variables y diálogos **no** se convierten en este incremento: la petición se aplicó a las dos herramientas del menú Herramientas.
