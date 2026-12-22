# Escape sale de las ventanas — D‑062

**Fecha:** 22‑12‑2026. **Estado:** implementado, cubierto por pruebas automáticas y comprobado en la aplicación real con entrada `CUA` (ventanas de Configuración, Unidades, Funciones, Historial y ayuda de atajos). La corrección **D‑063** (§6) añade que una misma pulsación de Escape, aunque Windows repita el keydown mientras se mantiene, ejecuta una sola salida. Queda la comprobación manual humana de las rutas no ejercitadas en esa pasada.

## 1. Petición y alcance

El usuario pidió: «Habilita que la tecla Escape sale de las ventanas.» Tras D‑060 y D‑061, Esc en la ventana principal seguía minimizando (comportamiento documentado por la ayuda original), pero en las ventanas secundarias no hacía nada y, en la principal, las capas superpuestas distintas de prompter y menús bloqueaban la tecla. Este incremento decide que **Escape sale de la capa o ventana activa**:

- **Ventana principal sin capa:** Esc **sigue minimizando**; no se cambia a cerrar. Es el comportamiento anterior y documentado.
- **Ventana principal con prompter o menú:** Esc los cierra; ya funcionaba y no cambia.
- **Ventana principal con ayuda de atajos, Acerca de o un aviso/confirmación (`Modal`):** Esc cierra esa capa sin minimizar. Antes la tecla quedaba bloqueada.
- **Ventanas secundarias:** Esc sale de la capa superior y, si no hay ninguna, cierra la ventana:

| Ventana | Primera pulsación si hay capa | Si no hay capa |
|---|---|---|
| Conversor de unidades | cierra su ayuda contextual | `UnitsClose`: cierra y descarta el estado del conversor |
| Columna de números | cierra su ayuda contextual | `ColumnClose`: recuerda/guarda las filas confirmadas, el operador y el ángulo, y cierra; la fila a medio editar no se guarda |
| Historial de expresiones | `ModalCancel`: cancela la confirmación de recuperación y conserva la ventana | `CloseHistory`: cierra el historial |
| Configuración | cierra su ayuda contextual | `SettingsCancel`: descarta el borrador y cierra |
| Funciones y constantes / Variables de usuario | cierra su ayuda; después cancela el formulario abierto (vuelve a la lista sin cerrar) | `ManagerClose`: cierra el gestor |

La ayuda contextual solo se cierra si pertenece a la ventana que recibe la tecla: si la ayuda de Unidades está abierta y se pulsa Esc en Configuración, se cierra Configuración y la ayuda de Unidades sigue abierta.

Todas las salidas reutilizan los mensajes que ya usaban los botones Cerrar/Cancelar y la X nativa, así que comparten su limpieza, su persistencia y sus reglas (por ejemplo, Insertar o Aceptar siguen cerrando la ventana tras aplicar la acción, y el borrador de Configuración se descarta).

### Decisiones propias

- La correspondencia «Esc = cerrar la ventana secundaria» es decisión del usuario (D‑062). El comportamiento exacto de Escape en cada ventana del original 6.07 no se ha reobservado; la ayuda original solo documenta que Esc minimiza la aplicación. La ficha de unidades ya anotaba que la versión 6.05 cambió Escape en el conversor sin caracterizarlo.
- Que Esc cierre primero la ayuda, la confirmación o el formulario es una adaptación propia coherente con el botón Cancelar de esa capa.
- Cerrar capas de la ventana principal con Esc (ayuda de atajos, Acerca de, avisos) es una adaptación propia; sin capas se conserva el minimizado.
- No se distingue por modificadores: Ctrl/Alt/Shift+Esc siguen el mismo camino que Esc. En D‑062 las repeticiones de una tecla mantenida podían encadenar otra salida (ayuda → ventana); **D‑063** lo corrige: ahora una pulsación ejecuta una sola salida y las repeticiones se ignoran hasta la suelta.

## 2. Implementación

- `App::escape_message(window)` en `crates/rhex-app/src/app.rs` decide, para cada ventana secundaria, si Escape cierra la ayuda, cancela la confirmación del historial, cancela el formulario del gestor o cierra la ventana. `Message::WindowKeyPressed` la consulta antes del enrutado F8/F2 de cada herramienta.
- `App::shortcut_message` atiende Escape en la ventana principal después de prompter y menús: si hay `Modal`, `about_open` o una `help_topic` que no pertenece a una ventana secundaria devuelve `ModalCancel`, `CloseAbout` o `CloseHelp`; si no, la tecla sigue hasta `global_shortcut`, que devuelve `MinimizeWindow`.
- `window_key_event` en `crates/rhex-app/src/lib.rs` es el filtro de la suscripción de teclado. Sigue publicando como `Message::WindowKeyPressed` las pulsaciones `Ignored` y **además acepta Escape cuando el evento llega como `Captured`**. En iced 0.13 un `text_input` enfocado captura Escape para quitarse el foco; sin esto, Esc en la magnitud del conversor, en una fila de la columna, en el filtro o en los formularios de los gestores solo quitaría el foco y no saldría de la ventana. El resto de teclas capturadas no se publica: la entrada de la ventana principal sigue llegando solo como `Ignored` y no se duplican los atajos del editor.
- Se actualizan los textos propios de la ayuda (Atajos, Unidades, Columna, Configuración, Funciones y Variables) en español e inglés para explicar el comportamiento de Escape. No hay controles, tamaños, archivos de datos ni dependencias nuevas; el núcleo no cambia.

### Límite conocido

El filtro acepta Escape capturado, pero no amplía el resto de atajos capturados por un campo de texto enfocado: F8 o F2 dentro de una ventana secundaria siguen dependiendo de que el evento llegue `Ignored` (por ejemplo, con el foco fuera de un `text_input`). Es el comportamiento anterior de D‑060 y queda fuera de esta petición.

## 3. Archivos implicados

- `crates/rhex-app/src/app.rs`: `escape_message`, rama de `WindowKeyPressed`, cierre de capas de la principal en `shortcut_message`, prueba unitaria `escape_cierra_las_capas_de_la_principal_y_sin_ellas_minimiza`.
- `crates/rhex-app/src/lib.rs`: `window_key_event` y la prueba unitaria `escape_se_atiende_aunque_un_campo_de_texto_lo_capture`.
- `crates/rhex-app/tests/escape_windows.rs` (nuevo): 9 pruebas de integración.
- `crates/rhex-app/src/view.rs` y `crates/rhex-app/src/i18n.rs`: ayuda bilingüe de Escape.

## 4. Validación

- **214 pruebas verdes en debug y release** (41 `rhex-core` incluyendo 1 doctest, 20 `rhex-platform` y 153 `rhex-app`: 35 unitarias y 118 de integración). Nuevas: 2 unitarias y 9 de integración en `tests/escape_windows.rs`.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --offline -- -D warnings` y `cargo test --workspace --offline` / `--release --offline` limpios.
- Las 9 integraciones cubren:
  - `escape_cierra_solo_la_ventana_que_lo_recibe`: con las cinco clases de ventana secundaria abiertas a la vez, Esc cierra solo la suya, no altera la expresión principal, la columna guarda y reabre con la fila confirmada y los `WindowClosed` tardíos no tocan las demás;
  - `escape_cierra_primero_la_ayuda_contextual_de_cada_ventana`: Unidades, Columna, Configuración, Funciones y Variables;
  - `la_ayuda_de_otra_ventana_no_intercepta_el_escape`;
  - `escape_cancela_la_confirmacion_del_historial_antes_de_cerrarlo`;
  - `escape_cancela_los_formularios_de_los_gestores_antes_de_cerrarlos` (comprueba además que el formulario ya cancelado no se guarda);
  - `escape_descarta_el_borrador_de_configuracion_como_cancelar` (idioma en borrador no aplicado);
  - `escape_cierra_las_capas_de_la_ventana_principal_antes_de_minimizarla` (prompter, menú, ayuda, Acerca de, aviso);
  - `escape_en_la_principal_no_cierra_las_ventanas_secundarias`;
  - `un_gestor_sin_formulario_ni_ayuda_se_cierra_con_escape_aunque_haya_seleccion`.
- Las pruebas unitarias cubren el filtro de eventos (Escape `Captured`/`Ignored` sí; letras y F8 capturadas no) y que en la principal, tras cerrar las capas, `shortcut_message` vuelve a devolver `MinimizeWindow`.
- **Pendiente:** la comprobación manual humana de las rutas no ejercitadas con CUA (Esc en Columna, en Variable de usuario, en las ayudas contextuales de las ventanas secundarias, en la confirmación de recuperación del historial y con un borrador de Configuración modificado). No se ejecutó el oráculo ni se tocaron datos del usuario.

## 5. Comprobación en la aplicación real con CUA

Sobre el binario de depuración real, con `APPDATA` redirigido a `target/cua-escape-data` (la app confinada usó el respaldo `target/debug/rhex-app-data`, también dentro de `target`; se comprobó que `%APPDATA%\rhex-app` del usuario conservó sus cuatro archivos con la fecha del 21‑12‑2026) y ventanas dirigidas por CUA:

- **Configuración:** `Alt+O`, flecha abajo, `Enter` abrió la ventana nativa «Configuración»; una pulsación de `Escape` en esa ventana la cerró y dejó viva la principal. Captura previa: [escape-configuracion-antes.png](capturas/escape-configuracion-antes.png).
- **Unidades con un campo de texto enfocado:** `F8` abrió «Conversor de unidades»; un clic en el campo de magnitud y la tecla `2` lo enfocaron y cambiaron su contenido de `1` a `12` (captura [escape-unidades-campo-enfocado.png](capturas/escape-unidades-campo-enfocado.png)). Una sola pulsación de `Escape` cerró la ventana: confirma en la app real que la tecla se atiende aunque el `text_input` la capture para quitarse el foco.
- **Funciones y constantes:** `F2` abrió el gestor; el clic en «Nueva» mostró el formulario «Nueva función» (captura [escape-funciones-formulario.png](capturas/escape-funciones-formulario.png)). El primer `Escape` volvió a la lista sin cerrar la ventana; el segundo cerró el gestor.
- **Historial:** `Ctrl+H` abrió «Historial de expresiones» (vacío) y `Escape` lo cerró.
- **Ayuda de atajos:** `F1` abrió la ayuda superpuesta, con el texto nuevo visible (captura [escape-ayuda-atajos.png](capturas/escape-ayuda-atajos.png)), y `Escape` la cerró sin minimizar ni cerrar la calculadora.
- La instancia temporal se terminó al acabar (`rhex-app` ausente), se eliminó la carpeta aislada `target/cua-escape-data` y no se tocó `%APPDATA%\Hexelon`.

No se pudieron ejercitar con CUA en esa pasada el resto de rutas enumeradas como pendientes en §4; están cubiertas por las pruebas automáticas.

## 6. Corrección D‑063: una pulsación de Escape ejecuta una sola salida

**Fecha:** 22‑12‑2026. **Motivo:** el usuario informó de que Escape cerraba la ventana activa y minimizaba la principal a la vez. La causa es la **repetición automática** de la tecla mantenida: el primer keydown de Escape cierra la ventana secundaria (o la capa de la principal); Windows devuelve el foco a la principal y la siguiente repetición del keydown ya llega a ella con `window = principal`, donde `shortcut_message` la convierte en `MinimizeWindow`. Pasa lo mismo al cerrar una ayuda, Acerca de o un aviso de la principal: la repetición siguiente minimiza. El cambio de D‑062 a `window_key_event` para aceptar Escape `Captured` no es la causa; el problema está en tratar cada repetición como una pulsación nueva.

- **Estado nuevo:** `App::escape_press_used`. Cuando un keydown de Escape cierra una capa o una ventana se marca; los keydown de Escape posteriores se ignoran hasta recibir la suelta. `window_key_event` publica además `Message::EscapeReleased` al recibir `KeyReleased` de Escape en cualquier ventana; esa suelta rearma la tecla. No se publica la suelta de otras teclas.
- **Minimizar sin capa no arma el bloqueo:** en la principal, Escape sin capas sigue yendo directo a `MinimizeWindow`; una repetición mientras ya está minimizada es inofensiva y no se retiene la tecla, de modo que si la suelta no llegase (la ventana minimizada pierde el foco) la próxima pulsación tras restaurar sigue funcionando.
- **Capa de la principal:** `App::main_escape_layer_message()` centraliza si Escape cerraría prompter, menú, `Modal`, Acerca de o ayuda de atajos. `shortcut_message` lo usa y `WindowKeyPressed` lo consulta para marcar `escape_press_used` solo cuando de verdad se cerró una capa (no cuando se minimiza). `escape_message(window)` sigue siendo el de D‑062 para ventanas secundarias.
- **Pruebas nuevas:** 1 unitaria `una_repeticion_de_escape_tras_cerrar_otra_ventana_no_minimiza_la_principal` (tras cerrar Unidades con Escape, una repetición dirigida a la principal no cierra Acerca de, que haría de testigo visible de que la principal recibió la tecla; tras la suelta, una pulsación nueva sí cierra Acerca de y la siguiente vuelve a devolver `MinimizeWindow`) y 2 integraciones en `tests/escape_windows.rs`: `una_pulsacion_mantenida_no_encadena_dos_salidas` (ayuda de Unidades → la repetición no cierra la ventana; tras la suelta, la siguiente pulsación sí) y `la_repeticion_de_escape_no_cierra_otra_ventana_secundaria` (tras cerrar Unidades, la repetición que llega a la Columna no la cierra). El ayudante `escape` de las pruebas de integración envía ahora la suelta entre pulsaciones; las pruebas unitarias del filtro comprueban `KeyReleased` de Escape → `EscapeReleased` y de otra tecla → `None`.
- **Validación:** **217 pruebas verdes en debug y release** (41 `rhex-core` incluyendo 1 doctest, 20 `rhex-platform` y 156 `rhex-app`: 36 unitarias y 120 de integración), 657/657 expresiones, 310/310 unidades, Clippy `-D warnings`, formato y builds limpios.
- **App real con CUA:** con el binario corregido e instancia aislada, `F8` abrió Unidades; se envió un keydown de Escape a esa ventana (se cerró, como antes) y, sin enviar la suelta, se envió el keydown repetido a la ventana principal. `GetWindowPlacement` de la principal devolvió `showCmd=1` (normal): la repetición ya no la minimiza. Tras enviar la suelta, una pulsación nueva de Escape sí minimizó la principal (`bounds` en −32000,−32000 e `isOnScreen=false`), lo que confirma que la tecla se rearma. La instancia se terminó y la carpeta temporal se eliminó al acabar.
