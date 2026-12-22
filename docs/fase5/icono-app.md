# Fase 5 — icono propio de aplicación y bandeja (D‑059)

**Fecha:** 22‑12‑2026. **Estado:** implementado y validado automáticamente; la comprobación visual de la bandeja con Explorer real queda pendiente. Sustituye el icono genérico `IDI_APPLICATION` de D‑034/D‑041 por un recurso propio, sin tocar ninguno del original (D‑002).

## 1. Petición y alcance

El usuario pidió «Implementa icono de aplicación/bandeja». Hasta este incremento:

- la bandeja usaba `LoadIconW(NULL, IDI_APPLICATION)`, el icono genérico del sistema (D‑034);
- el ejecutable no llevaba icono propio ni datos de versión (Explorer, barra de tareas y Administrador de tareas mostraban el icono genérico);
- iced no recibía ningún icono de ventana y `WindowReady` no instalaba ninguno.

El icono nuevo es un **diseño original propio** para los dos usos: icono de la aplicación (recurso del `.exe`, ventana, barra de tareas y Alt+Tab) e icono de la bandeja. No se ha extraído, copiado ni reutilizado el icono del original.

## 2. Diseño

La placa es azul petróleo con la paleta de la interfaz ([`theme.rs`](../../crates/rhex-app/src/theme.rs)); dentro lleva una pantalla azul clara con la marca vectorial «rH» (los mismos dos caracteres de la insignia de la barra de título) y cuatro teclas: `+`, `−`, `×` y la tecla amarilla `=` que representa el resultado.

- [`assets/app-icon.svg`](../../assets/app-icon.svg): diseño principal, 256×256, para 32 px o más.
- [`assets/app-icon-small.svg`](../../assets/app-icon-small.svg): variante compacta para 16, 20 y 24 px. Omite la marca y los símbolos `−`/`×`; deja la silueta de calculadora, la pantalla clara, dos teclas blancas, la tecla amarilla y el `+`/`=`.
- [`assets/app-icon.ico`](../../assets/app-icon.ico): ICO multi‑tamaño con marcos de **16, 20, 24, 32, 40, 48, 64, 96, 128 y 256 px**. Los marcos de 16 a 128 px se guardan como DIB (máxima compatibilidad con `rc.exe` y Explorer); el de 256 px va como PNG. Los marcos pequeños usan la variante compacta; desde 32 px, la principal.
- [`assets/app-icon-32.rgba`](../../assets/app-icon-32.rgba): píxeles RGBA de 32×32 para el icono inicial de iced. Es el marco de 32 px del ICO.
- [`assets/app-icon-256.png`](../../assets/app-icon-256.png): copia de vista previa del marco de 256 px.

![Tamaños del icono sobre fondo claro y oscuro](capturas/icono-tamanos.png)

La lámina anterior se genera desde los marcos del propio ICO; no es una captura del escritorio. Colores, formas y simbolismo son una decisión propia, no observada en el original.

## 3. Implementación

### 3.1 Recurso incrustado

- `crates/rhex-app/build.rs` y `crates/rhex-platform/build.rs` usan `winresource 0.1.34` (con `default-features = false`, ya en la caché; añadido como dependencia de compilación en ambos `Cargo.toml`). Incrustan `assets/app-icon.ico` como recurso `ICON` con id **1**.
- El `build.rs` de `rhex-app` añade además los datos de versión: `FileDescription=rHEXelon`, `ProductName=rHEXelon`, `InternalName=rhex-app`, `OriginalFilename=rhex-app.exe` y la versión del crate (0.1.0). Verificado con `(Get-Item target\debug\rhex-app.exe).VersionInfo` y `ExtractAssociatedIcon` (32×32, el icono propio).
- El `build.rs` de `rhex-platform` existe para que los binarios de prueba de la plataforma lleven el mismo recurso y puedan cargarlo; no propaga el recurso al ejecutable final, que usa el suyo de `rhex-app`.
- `Cargo.lock` registra `winresource 0.1.34` y su dependencia `version_check`. No hay dependencias nuevas de ejecución.

### 3.2 Ventana y aplicación (`rhex-platform::app_icon`)

- `apply_app_icon(hwnd) -> bool` instala una subclase mínima en el HWND principal y carga el recurso con `LoadImageW` a los tamaños que da `GetSystemMetricsForDpi` para el DPI de la ventana: `SM_CXICON`/`SM_CYICON` da 32×32 a 96 DPI y `SM_CXSMICON`/`SM_CYSMICON` da 16×16 a 96 DPI (20 a 120, 24 a 144, 32 a 192…). Envía ambos con `SendMessageW(WM_SETICON, ICON_BIG / ICON_SMALL)` y conserva los `HICON` propios en estáticos hasta sustituirlos o liberarlos.
- La subclase observa `WM_DPICHANGED`: vuelve a cargar los iconos al DPI nuevo (la palabra baja de `wParam`) y libera los anteriores. Después reenvía siempre el mensaje al WndProc anterior de la cadena, como las demás subclases del proyecto.
- Si no hay HWND o el binario no lleva el recurso, devuelve `false` sin tocar la ventana. Si falla una de las dos cargas, libera la otra y no aplica nada.
- `rhex-app/src/app.rs::app_icon_task()` ejecuta `apply_app_icon` con el HWND real al recibir `Message::WindowReady`, en el mismo lote que la bandeja, el ajuste a bordes y la instancia única.
- `rhex-app/src/lib.rs::window_icon()` construye `window::Icon` a partir de los 4096 bytes `app-icon-32.rgba` y se pasa en `window::Settings.icon`. Así la ventana ya tiene un icono propio desde su creación (winit lo aplica como `ICON_SMALL`); cuando llega `WindowReady`, la plataforma fija el grande y sustituye el pequeño por el tamaño exacto del DPI.

### 3.3 Bandeja (`rhex-platform::tray`)

- `notify_data(hwnd, icon)` recibe ahora el `HICON`; ya no llama a `LoadIconW(IDI_APPLICATION)`.
- `tray_icon_for_dpi(dpi)` carga el recurso propio con el tamaño pequeño del sistema. Solo si el recurso falta usa el genérico compartido del sistema. El HICON propio se marca como «owned» y se destruye con `DestroyIcon` al quitar el icono o al sustituirlo.
- `WM_DPICHANGED` en la subclase de bandeja actualiza el icono registrado con `Shell_NotifyIconW(NIM_MODIFY, NIF_ICON)` al tamaño nuevo y libera el anterior. Si la modificación falla, libera el nuevo y conserva el anterior.
- No cambia nada del resto de la bandeja: tooltip `rHEXelon`, clic izquierdo/doble para restaurar, clic derecho y menú contextual bilingüe Mostrar/Salir, cierre a bandeja con `WM_CLOSE`, `request_tray_exit` ni `WM_QUERYENDSESSION` (D‑041, D‑057).

## 4. Pruebas y validación

**Suite:** **193 pruebas verdes en debug y release** (41 núcleo incluyendo 1 doctest, 20 `rhex-platform` y 132 app), 657/657 expresiones, 310/310 cadenas de unidades, `cargo clippy --workspace --all-targets --offline -- -D warnings` limpio, `cargo fmt --all -- --check` limpio y build de `rhex-app` en debug y release.

Pruebas nuevas:

- `crates/rhex-platform/src/app_icon.rs::tests::los_tamanos_del_icono_siguen_el_dpi`: `icon_metrics` devuelve 16/20/24/32 px pequeños para 96/120/144/192 DPI, 32 px grandes a 96 y trata 0 como 96.
- `crates/rhex-platform/src/tray.rs::tests::la_bandeja_usa_el_icono_propio_y_no_el_generico`: a 96 y 144 DPI `tray_icon_for_dpi` devuelve un `HICON` no nulo y propio (no el genérico); `notify_data` lo coloca en `hIcon` con `NIF_ICON`.
- `crates/rhex-platform/tests/app_icon_native.rs`: sobre una ventana oculta real, `apply_app_icon` instala iconos grande y pequeño no nulos y distintos, y repetir la llamada funciona.
- `crates/rhex-app/tests/app_icon.rs`: el ICONDIR tiene exactamente los diez tamaños esperados, cada entrada cabe en el archivo, los marcos pequeños son DIB con cabecera de 40 bytes y el de 256 es PNG; los 4096 bytes RGBA tienen esquinas transparentes y centro opaco.
- `rhex-app` (prueba unitaria de `lib.rs`): `window_icon()` construye un `iced::window::Icon` válido.

Sondas locales (script temporal en `target/tools/icon_probe.py`, fuera de la suite y del producto; no se guarda como prueba):

- Se lanzó `target/debug/rhex-app.exe` con `APPDATA`/`LOCALAPPDATA` redirigidos a `target/tools/icon-probe-appdata` para no tocar datos del usuario. La ventana `rHEXelon` apareció a 96 DPI. Justo al crearse, `WM_GETICON(ICON_SMALL)` daba el icono de 32×32 de iced; 0,4 s después, ya procesado `WindowReady`, `ICON_BIG` era un `HICON` de 32×32 y `ICON_SMALL` uno de 16×16. El proceso cerró con código 0 tras `WM_CLOSE`.
- `ExtractAssociatedIcon(target\debug\rhex-app.exe)` devuelve un icono de 32×32; los campos de versión son los indicados en §3.1.

## 5. Límites y pendientes

- En este escritorio no hay proceso `explorer.exe`, así que `Shell_NotifyIconW(NIM_ADD)` no puede registrar el icono y **no se ha podido ver la bandeja real con el icono nuevo**. La ruta de carga y el `HICON` que se entrega a `NOTIFYICONDATAW` están cubiertos por pruebas; el registro y la restauración por clic ya se habían verificado manualmente con el icono genérico (D‑034/D‑041). **Falta la comprobación manual con Explorer real** del aspecto del icono en la bandeja y de su refresco al cambiar de DPI.
- El refresco de `WM_DPICHANGED` (ventana y bandeja) compila y las métricas por DPI están probadas, pero no se ha observado un cambio real de DPI en una sesión con varios monitores.
- El diseño es propio y no se contrastó con ningún icono del original (no procede: D‑002). No cambian la marca textual de la barra de título (`rH`/`rHEXelon`), la licencia (P‑001) ni el nombre del producto.
- La bandeja sigue usando el tooltip `rHEXelon` y el mismo menú contextual; no se añaden notificaciones, globos ni otros iconos de estado.

## 6. Archivos

| Archivo | Papel |
|---|---|
| `assets/app-icon.svg`, `assets/app-icon-small.svg` | Fuentes vectoriales propias del diseño |
| `assets/app-icon.ico` | Recurso `ICON` 1 multi‑tamaño incrustado en el `.exe` |
| `assets/app-icon-32.rgba`, `assets/app-icon-256.png` | Icono inicial de iced y vista previa |
| `crates/rhex-app/build.rs`, `crates/rhex-platform/build.rs` | Incrustación con `winresource` y datos de versión |
| `crates/rhex-platform/src/app_icon.rs` | Carga por DPI, `WM_SETICON` y subclase `WM_DPICHANGED` |
| `crates/rhex-platform/src/tray.rs` | Icono propio de bandeja, propiedad del `HICON` y refresco por DPI |
| `crates/rhex-platform/src/lib.rs` | Reexporta `apply_app_icon` |
| `crates/rhex-app/src/lib.rs` | `window_icon()` y `window::Settings.icon` |
| `crates/rhex-app/src/app.rs` | `app_icon_task()` dentro de `WindowReady` |
| `crates/rhex-platform/tests/app_icon_native.rs`, `crates/rhex-app/tests/app_icon.rs` | Pruebas nativas y de recursos |
| `docs/fase5/capturas/icono-tamanos.png` | Lámina de tamaños sobre fondo claro y oscuro |
