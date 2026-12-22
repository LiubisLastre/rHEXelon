# Fase 5 — correcciones de interacción, persistencia y ayuda

**Fecha:** 21‑12‑2026. **Estado:** decimonoveno incremento de Fase 5 (`D‑036`). Corrige los defectos encontrados en la auditoría previa: las capas superpuestas dejaban pasar clics y teclas al fondo, los errores de persistencia eran silenciosos, los límites de guardado no coincidían con los del lector, quedaba un botón `▼` de marcador y la ayuda de ajustes describía como inactivas opciones ya implementadas.

## 1. Capas superpuestas

- Cada capa de `view()` —prompter, historial, gestores, menús, herramientas, ajustes, columna, ayuda, About y modal— se envuelve con `iced::widget::opaque`. Este widget consume las pulsaciones dentro de sus límites; `stack` ya no continúa hacia la calculadora base cuando la capa superior no tiene un botón justo debajo del puntero.
- `App::blocks_main_input()` detecta cualquier capa abierta. `editor_key_binding` recibe ahora `prompter_open` e `input_blocked`: con una capa abierta no interpreta atajos ni deja que el editor aplique las teclas por defecto. El prompter conserva su navegación propia.
- `App::column_shortcut_active()` mantiene F2 mientras la columna está abierta, pero lo desactiva si hay una ayuda o un modal encima. La suscripción de ajuste a bordes también se pausa mientras hay una capa abierta.
- **Verificación manual (21‑12‑2026):** confirmada por el usuario con ratón y teclado reales. Pulsar fuera de la tarjeta de ajustes, unidades, historial o un menú no activa botones del fondo; con una capa abierta, escribir o usar atajos no modifica la expresión de fondo; el modal de desbordamiento bloquea teclado y ratón hasta pulsar «Aceptar».

## 2. Persistencia

- `run()` ya no ignora los errores de carga: reúne los de usuarios, ajustes, teclados y sesión, y los muestra en un modal al arrancar.
- Antes de continuar con un archivo ilegible, `storage::backup_unreadable` lo aparta a `<nombre>.bak`, `<nombre>.bak1`, … sin sobrescribir copias anteriores. El aviso indica dónde quedó. Así el primer guardado nuevo no destruye el contenido que no se pudo interpretar.
- `App::update` reúne los errores de los cuatro guardados y muestra «No se pudieron guardar los datos». El mismo fallo no reabre el modal tras aceptarlo; si se supera y vuelve a fallar, vuelve a avisar.
- **Límites coherentes:** el historial se recorta a las 10 000 entradas más recientes; el lector ya rechazaba más. Las funciones y variables de usuario tienen un máximo de 1000 de cada tipo, comprobado tanto en `UserData::validate` como en los formularios antes de añadir. Ya no se puede guardar un estado que el lector vaya a rechazar.

## 3. Interfaz y ayuda

- Se retiró el botón `▼` de la fila de conjuntos y el mensaje `ShowPending`, que solo abría un aviso de «próxima fase». Los botones 1–5 y Ctrl+1…5 siguen seleccionando los conjuntos. El comportamiento del desplegable original no se ha caracterizado; no se sustituye por una invención y queda como pendiente de contraste.
- La ayuda de Program settings ya no dice que bordes, inicio con Windows, pistas, bandeja y separador «no tienen efecto»: se aplican al guardar.
- La nota de atajos aclara que se atienden con el editor enfocado y sin capas abiertas.
- Las capturas propias de `docs/fase2/capturas/` son anteriores a este incremento y conservan el botón retirado; no se recapturaron en esta pasada.

## 4. Pruebas y validación

- **116 pruebas verdes** (34 núcleo, 4 `rhex-platform`, 78 app; 7 nuevas): bloqueo de teclas y detección de capas; F2 de columna bajo ayuda; recorte del historial; aviso de guardado único y recuperación; respaldo de archivo ilegible; límite de 1000 usuarios y formulario.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --offline -- -D warnings`, pruebas debug/release y `cargo build -p rhex-app --offline` pasan.
- Al abrir el binario en el entorno restringido de la auditoría, donde `%APPDATA%` no admite escritura, apareció el nuevo modal de error de guardado con las rutas afectadas. La instancia se cerró y no se creó `%APPDATA%\rhex-app`.

## 5. Pendientes inmediatos

- ~~Probar con ratón/teclado reales el bloqueo de cada capa, incluido el modal de desbordamiento.~~ **Confirmado por el usuario el 21‑12‑2026.**
- Decidir e implementar el desplegable original de conjuntos si se consigue evidencia; mientras tanto no mostrar un control ficticio.
- El resto de la cola sigue en [pendientes](../pendientes.md).

## 6. Ampliación 21‑12‑2026 — carpeta de datos en entorno confinado (D‑037)

Al iniciar el binario desde el entorno restringido de CUA apareció el nuevo modal «No se pudieron guardar los datos»: la carpeta `%APPDATA%\rhex-app` no podía crearse (error 5), aunque sus permisos para el usuario son correctos. El proceso de pruebas solo puede escribir dentro del proyecto. Antes de esta ampliación el fallo habría sido silencioso; el modal lo hizo visible.

- `storage::resolve_data_directory()` prueba a crear y escribir una carpeta en este orden: `%APPDATA%\rhex-app`, `%LOCALAPPDATA%\rhex-app` y `rhex-app-data` junto al ejecutable. Usa la primera escribible para sesión, usuarios, ajustes y teclados. Si ninguna lo es, devuelve la preferida para que los errores de guardado sigan siendo visibles.
- En un escritorio normal se sigue usando `%APPDATA%\rhex-app`. El respaldo junto al ejecutable solo se activa cuando las ubicaciones de AppData no son escribibles (por ejemplo, un entorno confinado que solo permite escribir en el proyecto).
- `WindowReady` y `SnapWindow` ya no intentan guardar: no cambian datos persistibles. Así un evento de ventana al arrancar no provoca un modal de error.
- **Verificación:** se abrió de nuevo el binario con CUA en el entorno restringido; la ventana principal apareció sin modal y se creó `target/debug/rhex-app-data`. La instancia se cerró; `%APPDATA%\rhex-app` siguió sin crearse. **117 pruebas verdes** (34 núcleo, 4 plataforma, 79 app), con una unitaria nueva de selección de carpeta y la comprobación de que `WindowReady` no guarda.

## 7. Corrección 21‑12‑2026 — los menús se cerraban en el mismo clic (D‑038)

El usuario informó de que, al pulsar un menú, el desplegable aparecía un instante y desaparecía. CUA no pudo reproducir el clic real en iced/winit en este escritorio, pero el fallo se explicó y cubrió con una prueba de la secuencia de mensajes:

1. Al soltar el botón izquierdo sobre «Archivo», «Edición», «Herramientas», «Opciones» o «Ayuda», el botón publicaba `Toggle…Menu` y abría el menú.
2. La suscripción global de ajuste a bordes escuchaba todas las liberaciones del botón izquierdo, incluso las ya consumidas por un botón. En el mismo clic publicaba `SnapWindow`.
3. `update` cerraba todos los menús al principio de cualquier mensaje que no fuera un `Toggle…Menu`. El `SnapWindow` posterior al `Toggle…Menu` cerraba el menú recién abierto. `WindowReady` (por ejemplo, tras un evento de foco o movimiento de la ventana) tenía el mismo efecto.

**Corrección:**

- `pointer_released` solo devuelve `SnapWindow` si el evento tiene estado `Ignored`. Si un botón, el editor u otro widget ya consumió el clic, no se publica el ajuste a bordes.
- `WindowReady` y `SnapWindow` se tratan como eventos de sistema: no cierran los menús ni el menú de decimales y no disparan un guardado.
- **Pruebas nuevas:** `el_ajuste_a_bordes_solo_atiende_clics_no_capturados` (clic consumido, clic libre y movimiento) y `eventos_de_ventana_y_ajuste_no_cierran_los_menus` (los cinco menús y el de decimales sobreviven a ambos eventos). **119 pruebas verdes** (34 núcleo, 4 plataforma, 81 app).
- **Verificación manual:** el usuario confirmó el 21‑12‑2026 las pruebas de capas, incluida abrir un menú y pulsar fuera de él; los menús permanecen abiertos y ya no parpadean.

## 8. Corrección 21‑12‑2026 — Aceptar tocaba el Registro aunque el autoarranque estuviera desmarcado (D‑039)

El usuario abrió Program settings con «Iniciar con Windows» desmarcado y, al pulsar Aceptar, apareció «no se pudo abrir el registro de inicio: Acceso denegado (os error 5)»; el diálogo no se cerraba. CUA no puede reproducir clics en iced/winit, pero la causa estaba en el código:

- `apply_settings_draft` llamaba a `sync_auto_start(false)` en cada Aceptar/Guardar si el efecto de registro estaba habilitado, aun cuando la casilla siguiera desmarcada.
- `sync_auto_start(false)` abría `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` con `create_subkey`, que pide permisos de escritura, antes de comprobar si existía el valor `rHEXelon`. En un proceso confinado esa apertura devuelve acceso denegado aunque no haya nada que borrar.

**Corrección:**

- `apply_settings_draft` solo sincroniza el Registro si el autoarranque estaba o queda activado (`current || desired`). Aceptar/Guardar con la casilla desmarcada y sin valor previo no toca el Registro.
- Al desactivar, `sync_auto_start(false)` abre la clave en lectura, consulta el valor y termina sin escribir si la clave o el valor no existen. Solo si `rHEXelon` existe abre permisos de escritura y lo elimina. Si existe y no se puede borrar, el error sigue mostrándose, que es el comportamiento correcto.
- **Prueba nueva:** `aceptar_sin_cambiar_el_inicio_automatico_no_intenta_escribir_el_registro` habilita el efecto de registro con la casilla desmarcada y comprueba que Aceptar cierra sin tocarlo. **120 pruebas verdes** (34 núcleo, 4 plataforma, 82 app).

## 9. Corrección 21‑12‑2026 — ajuste a bordes nativo al terminar el arrastre (D‑040)

El usuario comunicó que «Ajustar la ventana a los bordes» no funcionaba bien. El mecanismo anterior dependía de que iced recibiera la liberación del ratón con estado `Ignored`; al arrastrar por la barra de título, Windows gestiona el movimiento en su propio bucle nativo y ese evento no llega de forma fiable a iced. Por eso podía no ajustar o hacerlo en momentos inesperados.

**Solución:** se sustituyó la integración de iced por una subclase Win32 (`rhex-platform::snap`, detalle en [ajuste-bordes.md](ajuste-bordes.md) §6):

- `WM_ENTERSIZEMOVE` guarda el rectángulo exterior inicial; `WM_EXITSIZEMOVE` solo actúa si el origen cambió realmente. Un clic en la barra de título sin arrastrar no ajusta nada.
- Tras el movimiento nativo, si un borde exterior está a ≤12 px lógicos del área de trabajo del monitor actual, `SetWindowPos` mueve la ventana al borde sin cambiar tamaño, foco ni orden Z. Se conservan `rcWork`, DPI y `snapped_origin`.
- `WindowReady`, `Guardar` y `Aceptar` actualizan la subclase instalada mediante `snap_sync_task`. Se eliminaron `Message::SnapWindow`, `pointer_released` y la suscripción de ratón de iced. La subclase de bordes se encadena con la de bandeja.
- **Pruebas:** **121 verdes** (34 núcleo, 6 `rhex-platform`, 81 app); se retiró la unitaria de `pointer_released` y se añadieron `solo_cuenta_un_cambio_real_de_posicion` y la integración nativa `el_arrastre_nativo_ajusta_a_los_cuatro_bordes_y_respeta_la_casilla`. La primera sonda usó el rectángulo exterior de Win32 y dejaba ~7 px de marco invisible hasta el borde; se corrigió calculando sobre `DWMWA_EXTENDED_FRAME_BOUNDS`. Con la app real abierta por CUA y una sonda temporal ya eliminada, **Computer Use** observó los límites visibles: izquierda `(x=0,y=120,457×399)`, derecha `x=1463` con `1463+457=1920`, arriba `y=0`, abajo `y=641` con `641+399=1040`; la ventana se restauró a `(731,337)` visible. La sonda también confirmó que un clic sin movimiento y soltar lejos no ajustan. CUA no puede arrastrar la barra de título por sí mismo; falta únicamente el gesto físico final del usuario.

## 10. Verificación manual ampliada del usuario · 21‑12‑2026

Además de las capas, el usuario confirmó que funcionan correctamente:

- el icono de bandeja, minimizar a bandeja y restaurar desde ella;
- «Iniciar con Windows» (activar y desactivar);
- las pistas propias al pasar el ratón;
- la interacción general con teclado y ratón.

Estas comprobaciones retiran las dudas manuales sobre esas funciones. Siguen pendientes de contraste el arrastre literal de teclados, tooltips en menús/capas/secundarios, la configuración de instancia única, marca/licencia/idioma y los GAP funcionales ya documentados.
