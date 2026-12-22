# Fase 5 — icono de bandeja y minimizado a bandeja

> **Nota de estado (21-12-2026):** D‑041 añadió menú contextual Mostrar/Salir y cierre a bandeja con salida explícita. **El usuario confirmó manualmente su funcionamiento el 21-12-2026.** El estado vigente está en [continuación de los puntos 1 y 2](continuacion-puntos-1-2.md).

> **Nota (22‑12‑2026):** el icono genérico `IDI_APPLICATION` descrito en esta ficha histórica queda sustituido por el icono propio de la aplicación desde **D‑059**: recurso `ICON` 1 multi‑tamaño, carga al tamaño pequeño del DPI, propiedad del `HICON` y refresco con `NIM_MODIFY` en `WM_DPICHANGED`. El resto del comportamiento de bandeja no cambia. Detalle en [icono de aplicación y bandeja](icono-app.md).

**Fecha:** 19‑12‑2026. **Estado:** decimoséptimo incremento de Fase 5. Se añaden las casillas «Icono del programa en la bandeja» y «Minimizar a la bandeja», su persistencia y una implementación Win32 en `rhex-platform`. En el escritorio de pruebas no hay Explorer, por lo que el icono no pudo registrarse ni comprobarse visualmente; sí se verificó que la sincronización llega con el HWND y que la subclase se instala.

## 1. Evidencia aplicada

- DFM de `TFrmSetup`: casillas `CheckBoxTrayActive` y `CheckBoxMinimizeToTray` en General; la ayuda/etiquetas inglesas hablan del icono del programa en la bandeja y de minimizar a la bandeja.
- La configuración real observada tenía `TrayActive=1` y `MinimizeToTray=1`. Se toman como valores por omisión y los archivos anteriores sin las claves también quedan en `true`.
- No se observó el comportamiento exacto del original al pulsar el icono, ni el menú contextual, ni si el cierre por X va a la bandeja. Por tanto se implementa solo lo mínimo defendible:
  - icono registrado con tooltip propio `rHEXelon` e icono genérico del sistema como marcador provisional;
  - un clic izquierdo (o doble clic) en el icono restaura y activa la ventana;
  - **no hay menú contextual**;
  - **no se intercepta el cierre por X**; sigue cerrando la aplicación.

## 2. Plataforma Win32 (`rhex-platform::tray`)

- `sync_tray_icon(hwnd, active, minimize_to_tray) -> bool`:
  - guarda la preferencia `minimize_to_tray` en un atómico;
  - si `active` es falso, elimina el icono previamente registrado con `NIM_DELETE`;
  - si es verdadero, instala una **subclase** en el HWND principal con `SetWindowLongPtrW(GWLP_WNDPROC, …)` y guarda el WndProc original de winit;
  - llama a `Shell_NotifyIconW(NIM_ADD, …)` con `NIF_MESSAGE | NIF_ICON | NIF_TIP`, `uID=1`, callback `WM_APP+1`, `LoadIconW(NULL, IDI_APPLICATION)` y tooltip `rHEXelon`;
  - marca `ICON_ADDED` solo si la llamada devuelve verdadero.
- `tray_window_proc` (subclase):
  - reenvía todos los mensajes al WndProc original con `CallWindowProcW` y devuelve su resultado;
  - ante el mensaje propio del icono, si el evento es `WM_LBUTTONUP` o `WM_LBUTTONDBLCLK`, ejecuta `ShowWindow(SW_RESTORE)`, `ShowWindow(SW_SHOW)` y `SetForegroundWindow`;
  - tras reenviar `WM_SIZE` con `wparam == SIZE_MINIMIZED`, si el icono está registrado y `minimize_to_tray` está activo, llama a `ShowWindow(SW_HIDE)`.
- **Respaldo:** si `Shell_NotifyIconW` falla (p. ej. no hay Explorer en la sesión), `ICON_ADDED` queda falso y la ventana **no se oculta** al minimizar: se comporta como una minimización normal. Nunca se esconde una ventana sin icono de retorno.
- Todo el `unsafe` de bandeja queda en `rhex-platform`; `rhex-app` sigue con `forbid(unsafe_code)`.

## 3. Aplicación

- `LocalSettings.tray_active` y `LocalSettings.minimize_to_tray`:
  - ambos `true` por omisión y si faltan en un archivo anterior;
  - se escriben `tray_active=0/1` y `minimize_to_tray=0/1` en `rhex-ajustes=1`; clave repetida o bit inválido se rechazan.
- `App`/`SettingsState` guardan ambos valores; `run` los restaura con `set_tray_active` / `set_minimize_to_tray`.
- General añade las casillas **«Icono del programa en la bandeja»** y **«Minimizar a la bandeja»**, con borrador. **Cancelar** no cambia el estado activo; **Guardar/Aceptar** aplica, persiste y programa la sincronización del icono.
- **Causa corregida en el arranque:** la tarea inicial con `window::get_latest()` se ejecutaba antes de existir la ventana. Se añadió `Message::WindowReady` alimentado por `window::events()`; en el primer evento de ventana se aplica `always_on_top` (si está activo) y se llama a `tray_sync_task` una sola vez (bandera `window_ready`). El diagnóstico confirmó que la tarea antigua no llegaba a llamar a la plataforma y que `WindowReady` sí llega y pasa el HWND correcto.
- `tray_sync_task` obtiene `window::get_raw_id::<Message>` y llama a `rhex_platform::sync_tray_icon(hwnd, tray_active, minimize_to_tray)`.
- Para que las nueve casillas quepan en General sin desplazar el pie, se retiró el rótulo «Al cerrar el programa» y las casillas se compactaron a 18 px de alto; siguen en una sola columna. Captura actualizada: [General con bandeja, pistas, bordes y separador](../fase2/capturas/ventana-ajustes-general.png).

## 4. Pruebas y validación

- **107 pruebas verdes**: 34 del núcleo, 2 de `rhex-platform` y 71 de la aplicación.
- Nueva integración en [`tests/settings.rs`](../../crates/rhex-app/tests/settings.rs): `bandeja_borrador_y_persistencia`:
  - ambos valores por omisión activos; alternar en el borrador no cambia `App`;
  - Cancelar conserva activo;
  - Guardar con el icono desmarcado persiste `tray_active=false` y mantiene `minimize_to_tray=true`;
  - Guardar con minimizado desmarcado persiste ambos en false;
  - `set_tray_active` y `set_minimize_to_tray` restauran las preferencias.
- Unitaria de `LocalSettings` ampliada: `tray_active=0/1`, `minimize_to_tray=0/1` y ausencia de ambas claves = true.
- La integración de settings construye la tarea de sincronización, pero **no la ejecuta** en las pruebas unitarias; no se toca Explorer ni el escritorio del usuario.
- Regresiones intactas: 657/657 expresiones, 310/310 cadenas de unidades, columna, teclados, decimales, separador, inicio con Windows, pistas, bordes y menús.
- `cargo fmt --all -- --check`, Clippy `-D warnings`, pruebas debug/release y `cargo build -p rhex-app --offline` pasan.

## 5. Verificación Win32 realizada y límites

- Con una instancia temporal de `demo_tray` se comprobó mediante registro de diagnóstico (ya eliminado):
  - `subscription` se ejecuta y `WindowReady` recibe eventos repetidos; la bandera evita repetir la tarea;
  - se llama a `sync_tray_icon` con el HWND real (`11076968`, el mismo de la ventana capturada);
  - la subclase se instala correctamente (`SetWindowLongPtrW` devuelve un WndProc anterior distinto de cero);
  - `Shell_NotifyIconW(NIM_ADD)` devuelve **false** en el escritorio de pruebas.
- `Get-Process explorer` no devuelve ningún proceso en este entorno: no hay área de notificación donde registrar el icono. Por eso **no se pudo verificar visualmente el icono, la restauración por clic ni la ocultación**; tampoco se afirma que funcionen en este escritorio. En un Windows normal con Explorer debería registrarse; después el usuario confirmó manualmente el icono, la restauración y la ocultación el 21-12-2026 (ver nota de estado).
- El icono es el genérico del sistema (`IDI_APPLICATION`), no un recurso de marca propio definitivo. El tooltip es `rHEXelon`.
- No se implementan menú contextual, clic derecho, inicio minimizado, ni cierre a bandeja. Minimizar con Esc también pasa por `WM_SIZE/SIZE_MINIMIZED` y, si hay icono, se oculta con el mismo mecanismo.
- La bandeja depende de `minimize_to_tray` **y** de que el icono esté registrado. Si solo está activo el minimizado pero el icono está apagado, se minimiza normalmente.
