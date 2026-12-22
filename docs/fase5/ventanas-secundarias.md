# Ventanas secundarias restantes — D‑061

**Fecha:** 22‑12‑2026. **Estado:** completada la conversión de las ventanas que el usuario echó en falta tras D‑060: Configuración, Historial de expresiones, gestor de Funciones y constantes y gestor de Variables de usuario. Las cinco ventanas secundarias (con Unidades y Columna de D‑060) comparten la misma arquitectura de daemon y pueden convivir con la ventana principal.

> **Actualización D‑066 (22‑12‑2026):** estas ventanas se rediseñaron a petición del usuario. Ya no usan `decorations: true` ni los tamaños cliente de 448×360 / 320×240 / 448×366 / 448×360: usan la barra de título propia de la calculadora, la paleta común y nuevos tamaños totales (Configuración 520×480, Historial 390×340, Funciones 500×480 y Variables 500×460). La arquitectura de daemon, foco, limpieza y atajos descrita aquí sigue vigente. Detalles y capturas en [rediseño de las ventanas secundarias](rediseno-ventanas-secundarias.md).

## 1. Antecedente y alcance

D‑060 convirtió Unidades y Columna, pero dejó como capas de la ventana principal la configuración, el historial y los dos gestores. El usuario señaló el 22‑12‑2026 que faltaban ventanas por convertir. La revisión de la auditoría del 22‑12‑2026 identificaba exactamente **Unidades, Columna, Ajustes, Historial y gestores** como las capas que el original muestra como ventanas independientes. Este incremento cierra esa lista. El prompter sigue siendo una capa de edición de la ventana principal —la captura original lo muestra como un listado emergente sin marco propio— y la ayuda de atajos, Acerca de y los avisos generales permanecen en la principal. La ayuda contextual de Configuración, Funciones y Variables se muestra ahora dentro de la ventana de su dueño, igual que ya ocurría con Unidades y Columna.

## 2. Implementación

- **Identificadores y vista:** `App` añade `history_window`, `settings_window` y `manager_window` con sus consultas públicas `history_window_id`, `settings_window_id` y `manager_window_id`. `view(app, window::Id)` despacha también estas ventanas; un identificador desconocido o recién cerrado no cae en la vista principal. `window_title` devuelve los títulos localizados.
- **Ventanas nativas:** las cuatro nuevas ventanas usan `window::open` con decoración nativa, icono propio, posición centrada, tamaño fijo no redimensionable, nivel heredado de «Siempre encima» y marco del sistema. Tamaños cliente:
  - Configuración: **448×360** (General, Teclado e Idioma; ya no cambia de alto entre pestañas).
  - Historial de expresiones: **320×240**.
  - Funciones y constantes: **448×366**.
  - Variables de usuario: **448×360** (se ensancha desde la capa anterior para alojar su ayuda cómodamente).
- **Sin cabeceras duplicadas:** se retiran las filas interiores de título y la «×» de las antiguas capas. Los botones existentes (Aceptar, Guardar, Cancelar, Cerrar, Insertar, etc.) y las teclas nativas siguen gestionando el cierre. En los gestores queda una fila superior con el botón Ayuda; Configuración conserva Ayuda en su pie.
- **Vistas:** la ventana principal ya no apila Historial, Configuración ni gestores. `history_overlay`, `settings_overlay` y `manager_overlay` devuelven ahora el contenido de su ventana; sus paneles ocupan el alto disponible. La lista de variables absorbe el espacio extra al ensancharse. Los paneles de ayuda de 428×344 caben en las ventanas de 448 px de ancho; el de Columna ya usaba 340 px para su ventana de 360.
- **Apertura y foco:** `OpenHistory` (Ctrl+H) abre la ventana o la cierra si ya está abierta, conservando el comportamiento de alternancia; `OpenSettings` y los dos gestores enfocan y restauran su ventana existente sin reiniciar el borrador. Los gestores de Funciones y Variables comparten un único estado/ventana: reabrir el mismo tipo lo enfoca y abre el otro tipo sustituye la ventana anterior (decisión propia; no hay evidencia de que el original permita ambos a la vez).
- **Ciclo de vida:** `WindowClosed` cierra y limpia el estado correspondiente. La X nativa de Configuración descarta el borrador como Cancelar; la de un gestor descarta el formulario sin insertar; la del historial cancela la confirmación pendiente. Aceptar en Configuración solo cierra la ventana si la aplicación del borrador tuvo éxito (un fallo del Registro la mantiene abierta, como antes). Insertar o renombrar en un gestor sigue cerrando su ventana tras aplicar la acción, igual que en la capa anterior. `ManagerClose`, `SettingsCancel` y `CloseHistory` piden `window::close`.
- **Ayuda y foco:** solo los atajos (`HelpTopic::Shortcuts`) siguen perteneciendo a la ventana principal. `belongs_to_secondary_window` identifica Unidades, Columna, Configuración, Funciones y Variables. Cada ventana secundaria pinta su propio tema de ayuda. La confirmación de recuperar una entrada del historial (`Modal::ConfirmHistory`) se muestra dentro de la ventana del historial; los avisos generales y `Modal::Message` siguen en la principal.
- **Entrada:** las ventanas de Configuración, Historial y gestores no bloquean la calculadora (`blocks_main_input` solo considera prompter, menús, ayuda de atajos, Acerca de, avisos y diálogos de la principal). El teclado recibido en esas ventanas no ejecuta atajos de la principal; sus campos y botones siguen recibiendo la entrada del widget correspondiente. `ToggleAlwaysOnTop` actualiza las seis ventanas.

## 3. Archivos implicados

- `crates/rhex-app/src/app.rs`: nuevos identificadores, tamaños, configuraciones de ventana, apertura/enfoque/cierre, rutas de `WindowClosed`, pruebas unitarias de bloqueo.
- `crates/rhex-app/src/view.rs`: despacho por ventana, vistas sin marco interior duplicado, ayuda contextual y modal de historial dentro de su ventana, eliminación de las capas de la principal.
- `crates/rhex-app/tests/secondary_windows.rs`: convivencia de las cinco ventanas con la principal, reutilización, sustitución entre gestores, cierre nativo, cierre tras Aceptar/Insertar y aislamiento de atajos.
- `crates/rhex-app/tests/menus.rs`: actualización de la expectativa F1 con la ayuda de Configuración abierta.

## 4. Validación

- **203 pruebas verdes en debug y release** (41 `rhex-core` incluyendo 1 doctest, 20 `rhex-platform` y 142 `rhex-app`), 657/657 expresiones y 310/310 unidades. Nuevas: 5 integraciones en `tests/secondary_windows.rs`. Se actualizan las expectativas de exclusión/bloqueo que trataban estas ventanas como capas.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --offline -- -D warnings`, builds debug/release y `cargo test --workspace` en debug y release limpios.
- Comprobación con la aplicación real y CUA: se abrió Configuración con Opciones, se abrió Historial con Ctrl+H, Funciones con F2 y Variables con F3; se capturaron las cuatro ventanas. Se verificó que las ventanas coexisten con la principal, que F3 sustituye la ventana de Funciones por la de Variables, que los botones nativos Cerrar (UIA `Invoke`) cierran Historial y Variables dejando vivas las demás, y que Archivo → Salir con varias ventanas termina el proceso. Capturas:
  - [Configuración independiente](capturas/ventana-independiente-configuracion.png)
  - [Historial de expresiones independiente](capturas/ventana-independiente-historial.png)
  - [Funciones y constantes independiente](capturas/ventana-independiente-funciones.png)
  - [Variables de usuario independiente](capturas/ventana-independiente-variables.png)
- Intentar cambiar de pestaña en Configuración con un clic sintético de CUA no produjo efecto (limitación ya conocida de la entrada de ventana sobre iced/winit). No se recapturaron las pestañas Teclado/Idioma ni las ayudas superpuestas de estas ventanas; sus estados, tamaños y rutas están cubiertos por pruebas automáticas y por la geometría calculada, pero falta la comprobación visual/manual real de esas variantes.

## 5. Límites y pendientes

- Los dos gestores no pueden estar abiertos simultáneamente: comparten estado y ventana. El original no se ha contrastado en ese punto; si se requiere coexistencia, habrá que separar estado y enrutado de mensajes por gestor.
- Los tamaños son fijos y las ventanas nuevas se abren centradas; no se ha contrastado con el original su posición exacta, el foco al reabrir ni el comportamiento con la bandeja.
- Configuración, Historial y gestores ya no bloquean la calculadora principal. La confirmación del historial vive en su ventana, pero los avisos generales de guardado siguen apareciendo en la principal.
- El prompter, la ayuda de atajos, Acerca de y los avisos generales no se convierten; permanecen en la ventana principal.
