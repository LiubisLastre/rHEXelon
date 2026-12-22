# Fase 5 — ajuste de la ventana a los bordes del monitor

> **Nota de estado (21-12-2026):** esta ficha conserva el diseño inicial del decimosexto incremento. La integración basada en `pointer_released`/`SnapWindow` fue sustituida por una subclase Win32 nativa en D‑040 (§6); la bandeja y el resto de ajustes también se ampliaron después. El estado vigente está en [`AGENTS.md`](../../AGENTS.md) y [`docs/pendientes.md`](../pendientes.md).

**Fecha:** 19‑12‑2026. **Estado:** decimosexto incremento de Fase 5. Se añade la casilla «Ajustar la ventana a los bordes», persistencia `snap_to_borders` y un ajuste Win32 al soltar el botón izquierdo del ratón. La lógica de umbral está probada; el arrastre real de la ventana no se pudo verificar con CUA.

## 1. Evidencia aplicada

- DFM de `TFrmSetup`: `TCheckBox CheckBoxWindowSnap` en General, junto a las opciones de sistema. La ayuda describe la opción como ajuste de la ventana a los bordes de la pantalla. La configuración real observada tenía `WinSnap=1`.
- El umbral, el mecanismo nativo y el momento exacto de ajuste del original no se observaron. Se documentan como decisiones propias:
  - monitor **actual** (el más cercano a la ventana), no solo el primario;
  - área de trabajo `rcWork` (excluye la barra de tareas);
  - tolerancia **12 píxeles lógicos**;
  - el ajuste se comprueba **al soltar el botón izquierdo del ratón**, no durante el arrastre, para no competir con el movimiento nativo;
  - activado por omisión (la configuración real tenía `WinSnap=1`).

## 2. Plataforma Win32 aislada

Nuevo crate `rhex-platform` (miembro del workspace), sin dependencias de iced:

- `winapi 0.3.9` con `winuser`, `windef`, `winerror` y `minwindef` (ya cacheado por `winreg`).
- `snap_to_borders(hwnd, tolerance)`:
  1. `GetWindowRect` obtiene el rectángulo exterior real de la ventana;
  2. `MonitorFromWindow(..., MONITOR_DEFAULTTONEAREST)` y `GetMonitorInfoW` dan el monitor actual y su `rcWork`;
  3. `GetDpiForWindow` convierte la tolerancia lógica a píxeles físicos;
  4. `snapped_origin` calcula un destino solo si un borde horizontal y/o vertical está dentro del umbral;
  5. devuelve la nueva posición exterior en píxeles lógicos para `iced::window::move_to`.
- El código `unsafe` se limita a las llamadas Win32 anteriores dentro de este crate; `rhex-app` mantiene su `forbid(unsafe_code)`.
- `PhysicalBounds` y `snapped_origin` son funciones puras sin Win32. `window::get_raw_id` devuelve en Windows el HWND real (verificado en `winit 0.30`: `WindowId(HWND)`), que se pasa a la plataforma.

## 3. Integración en la aplicación

- `LocalSettings.snap_to_borders: bool`:
  - por omisión **true**; un archivo anterior sin la clave también queda en true;
  - se persiste `snap_to_borders=0/1` en `rhex-ajustes=1`; bit inválido o clave repetida se rechazan.
- `App.snap_to_borders` y `SettingsState.snap_to_borders`; `run` restaura la preferencia; `set_snap_to_borders` permite fijarla.
- **General:** casilla `[x]/[ ] Ajustar la ventana a los bordes`, debajo de «Mostrar pistas», con borrador: Cancelar descarta; Guardar/Aceptar aplica y persiste. Al desactivarla no se mueve la ventana; al activarla tampoco hasta la próxima liberación del ratón.
- **Suscripción:** `subscription(app)` compone ahora el listener de teclado de la columna (si está abierta) y `iced::event::listen_with(pointer_released)` cuando el ajuste está activo. `pointer_released` devuelve `Message::SnapWindow` al soltar el botón izquierdo.
- **Mensaje `SnapWindow`:** obtiene la ventana más reciente, su HWND con `window::get_raw_id`, llama a `rhex_platform::snap_to_borders(hwnd, 12.0)` y, solo si hay destino distinto, ejecuta `window::move_to`.
- Se retiró de General la nota «Aún no disponibles…» (solo quedaba la bandeja) porque con la séptima casilla el pie se recortaba. La limitación de bandeja sigue documentada en las fichas; la ventana de 448×360 vuelve a verse completa.

Captura actualizada: [General con Ajustar la ventana a los bordes y el resto de casillas](../fase2/capturas/ventana-ajustes-general.png).

## 4. Pruebas y validación

- **106 pruebas verdes**: 34 del núcleo, 2 del nuevo `rhex-platform` y 70 de la aplicación.
- Nuevas pruebas del crate de plataforma:
  - `ajusta_cada_borde_y_ignora_lejanos`: izquierda, derecha, arriba, abajo y ventana lejos;
  - `ya_ajustada_no_genera_movimiento`: una ventana ya en el borde no devuelve destino.
- Nueva integración en [`tests/settings.rs`](../../crates/rhex-app/tests/settings.rs): `ajuste_a_bordes_borrador_y_persistencia`: por omisión activo, borrador no aplica, Cancelar conserva, Guardar desactiva y persiste, `set_snap_to_borders` restaura.
- Unitaria de `LocalSettings` ampliada: `snap_to_borders=0/1` y ausencia de la clave = true.
- Regresiones intactas: 657/657 expresiones, 310/310 cadenas de unidades, columna, teclados, decimales, separador, inicio con Windows, pistas y menús.
- `cargo fmt --all -- --check`, Clippy `-D warnings`, pruebas debug/release y `cargo build -p rhex-app --offline` pasan.

## 5. Límites

- **En el primer diseño no se verificó manualmente el ajuste real al arrastrar/soltar la ventana:** la entrada sintética de CUA no mueve el puntero del sistema ni completa arrastres nativos. El diseño fue sustituido por D‑040 (§6) y el usuario confirmó el arrastre real el 21-12-2026.
- La tolerancia de 12 px lógicos y el uso de `rcWork` son propios; no se compararon con el umbral original ni se comprobó que el original evite la barra de tareas.
- Solo se ajusta al borde más cercano del monitor actual; no se pega a bordes interiores entre monitores ni cambia el tamaño. Si la ventana excede el área de trabajo, el destino puede quedar fuera de esa área.
- Se actúa en la liberación del botón izquierdo; otros botones o métodos de movimiento (teclado, API) no disparan el ajuste.
- En el primer diseño, la bandeja del sistema, el minimizado a bandeja, el resto de tooltips y la prueba manual general seguían pendientes. Todos esos puntos se implementaron y el usuario los confirmó manualmente el 21-12-2026; el estado vigente está en [`docs/pendientes.md`](../pendientes.md).

## 6. Actualización 21‑12‑2026 — ajuste nativo al terminar el arrastre (D‑040)

El usuario probó el ajuste y comunicó que no funcionaba bien. El diseño anterior dependía de que iced recibiera un `ButtonReleased` con estado `Ignored`; al arrastrar la ventana por la barra de título, Windows gestiona el movimiento en su propio bucle de ventana y ese evento de ratón no llega de forma fiable a iced. Además, el mensaje `SnapWindow` competía con el cierre de menús.

**Nuevo mecanismo (`rhex-platform::snap`):**

- `sync_window_snap(hwnd, enabled, tolerance)` instala una subclase Win32 la primera vez que el ajuste se activa. `WM_ENTERSIZEMOVE` guarda el rectángulo inicial y `WM_EXITSIZEMOVE` comprueba si la posición cambió realmente.
- Si la ventana se movió y algún borde del **marco visible** está a ≤12 px lógicos del área de trabajo del monitor actual, se llama directamente a `SetWindowPos` con el nuevo origen físico. El marco visible se obtiene con `DwmGetWindowAttribute(DWMWA_EXTENDED_FRAME_BOUNDS)` y se compensa la inserción de los bordes invisibles de Win32; si DWM no está disponible se usa el rectángulo exterior. No se cambia tamaño, foco ni orden Z. No se ajusta una ventana que solo recibió un clic en la barra de título sin moverse.
- `snapped_origin`, `GetMonitorInfoW`/`rcWork` y la conversión por DPI se conservan. El error de redondeo de `iced::window::move_to` deja de intervenir.
- En `WindowReady`, `SettingsSave` y `SettingsOk` se actualiza el estado de la subclase con `snap_sync_task`. Se eliminaron `Message::SnapWindow`, `pointer_released` y su suscripción de iced. La subclase de bandeja y la de bordes se encadenan mediante `CallWindowProcW`.

**Pruebas:** **121 pruebas verdes** (34 núcleo, 6 `rhex-platform`, 81 app). Se retiró la unitaria de `pointer_released`; se añadieron `solo_cuenta_un_cambio_real_de_posicion` y la integración nativa `el_arrastre_nativo_ajusta_a_los_cuatro_bordes_y_respeta_la_casilla` en `crates/rhex-platform/tests/snap_native.rs`. Esta última crea una ventana Win32 oculta, instala la subclase real y envía la secuencia nativa `WM_ENTERSIZEMOVE` → `SetWindowPos` → `WM_EXITSIZEMOVE`; comprueba el marco visible DWM en los cuatro bordes, el umbral, la no-actuación sin movimiento y la casilla desactivada.

**Comprobación sobre la ventana real de `rhex-app` (21‑12‑2026):** la primera sonda comprobó `GetWindowRect` (exterior) y por eso no detectó que quedaban ~7 px de marco invisible hasta el borde visible. Se corrigió usando `DWMWA_EXTENDED_FRAME_BOUNDS`. Con el binario actual abierto por CUA y una sonda temporal ya eliminada que envió la secuencia nativa al HWND real (`19466894`), los límites visibles observados por **Computer Use** fueron en el área `(0,0)..(1920,1040)`: izquierda `(x=0,y=120,457×399)`, derecha `x=1463` → `1463+457=1920`, arriba `y=0`, abajo `y=641` → `641+399=1040`. La sonda también confirmó que un clic sin movimiento no ajusta y que soltar lejos no ajusta. La ventana se restauró a `(731,337)` visible (`(724,337)` exterior). CUA no puede arrastrar la barra de título por sí mismo, por lo que el gesto físico quedó pendiente de confirmación manual en ese momento; la secuencia nativa y los límites visibles quedaron verificados.

**Confirmación manual del usuario (21-12-2026):** el arrastre real con ratón y el ajuste a los bordes funcionan. Queda cerrada la última comprobación manual pendiente de D‑040.
