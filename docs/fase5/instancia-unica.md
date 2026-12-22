# Fase 5 — instancia única (D‑045)

**Fecha:** 21‑12‑2026. **Estado:** implementada, probada en `rhex-platform` y en el arranque real, y **confirmada manualmente por el usuario el 21-12-2026**. **138 pruebas verdes** (38 núcleo, 11 plataforma, 90 aplicación).

## 1. Evidencia y decisión

La ayuda y el inventario mencionan «instancia única» entre las integraciones de Windows, pero no se midió el comportamiento del original. Se adopta una decisión propia estándar de escritorio (D‑045):

- si no hay otra instancia, se abre la ventana normal;
- si ya hay una, el segundo proceso **no crea otra ventana**: pide a la instancia existente que se restaure y pase al frente y termina con éxito;
- si el mutex no se puede crear, la aplicación continúa sin protección (fallo abierto), para no impedir el arranque por un error ajeno al usuario.

## 2. Implementación Win32

- `rhex_platform::claim_single_instance()` crea el mutex `Local\rHEXelon.SingleInstance` con `CreateMutexW`. `Local\` lo limita a la sesión de Windows. `ERROR_ALREADY_EXISTS` identifica a la segunda instancia.
- `SingleInstanceGuard` conserva el `HANDLE` y lo cierra en `Drop`. `run()` guarda la guarda hasta que termina el bucle de la aplicación. `SingleInstance::Unavailable` permite seguir sin guarda.
- `run()` reclama la instancia **antes** de construir `App` o tocar archivos. Si recibe `AlreadyRunning`, devuelve `Ok(())` sin cargar ni guardar datos. `run_with_app` no reclama el mutex, para no impedir las utilidades de verificación con estado sembrado; el binario real entra siempre por `run`.
- Al detectar otra instancia se registra el mensaje `rHEXelon.ShowExistingInstance`, se busca la ventana de nivel superior titulada `rHEXelon` con `FindWindowW` y se envía el mensaje con `PostMessageW`. Si la ventana aún no existe (carrera de arranque), el segundo proceso termina sin abrir nada.
- En el primer `WindowReady`, `instance_listener_task` instala una subclase adicional en el HWND principal. La subclase reenvía todos los mensajes al WndProc anterior y, al recibir el mensaje registrado, ejecuta `ShowWindow(SW_RESTORE)`, `ShowWindow(SW_SHOW)` y `SetForegroundWindow`. La subclase convive con las de bandeja y ajuste a bordes mediante la misma cadena de reenvío.
- **Límite:** la búsqueda usa el título fijo `rHEXelon` (`MAIN_WINDOW_TITLE`). Si el título cambia en el futuro, debe actualizarse esa constante.

## 3. Pruebas

- Unitaria `el_mutex_impide_una_segunda_instancia_y_se_libera_al_soltarlo`: un nombre local único obtiene guarda la primera vez, la segunda reclamación detecta la existente y, tras `drop` de la guarda, una tercera vuelve a obtenerla.
- Unitaria nativa `el_mensaje_de_activacion_restaura_la_ventana_existente`: crea una ventana oculta fuera de pantalla, instala la subclase, envía el mensaje registrado y comprueba que `IsWindowVisible` pasa a verdadero; después la oculta y destruye.
- Comprobación de proceso real con `%APPDATA%`/`%LOCALAPPDATA%` aislados: la primera instancia abrió `rHEXelon`, respondió y conservó su HWND; al lanzar un segundo proceso con el mismo entorno, el segundo terminó y la primera siguió viva y respondiendo, sin errores por stderr. Los artefactos temporales se eliminaron.

## 4. Comprobación manual realizada por el usuario · 21-12-2026

El usuario confirmó que el flujo completo funciona, incluida la restauración y puesta al frente de una instancia oculta en la bandeja. Los pasos se conservan como referencia de lo comprobado.

1. Abrir una instancia con `cargo run -p rhex-app --offline`; minimizarla a la bandeja (Esc con el icono activo) o minimizarla normalmente.
2. Lanzar un segundo `rhex-app.exe`; no debe aparecer una segunda ventana ni un segundo icono, y la primera debe restaurarse y quedar al frente.
3. Con la primera visible y detrás de otra ventana, lanzar la segunda: debe pasar al frente.
4. Cerrar la primera con «Salir» (no solo minimizar a bandeja) y comprobar que ya se puede abrir una nueva instancia; si el proceso terminó de forma anormal, Windows libera el mutex y también debe poder abrirse.
5. Opcional en otra sesión de Windows: puede haber una instancia por sesión.

La comprobación manual quedó confirmada sin fallos el 21-12-2026; el segundo proceso sigue impedido de abrir otra ventana por el mutex.
