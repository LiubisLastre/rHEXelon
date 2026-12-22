# Fase 5 — «Iniciar con Windows» (preferencia y arranque por registro)

**Fecha:** 19‑12‑2026. **Estado:** decimotercer incremento de Fase 5. El DFM original contiene `CheckBoxAutoStart` en Program settings y la ayuda inglesa dice: «start program with Windows — run program together with Windows and inserts icon into Tray». Esta implementación añade la casilla, persiste la preferencia y crea/elimina un valor de arranque propio en el registro del usuario actual; **no añade todavía icono a la bandeja**.

## 1. Evidencia aplicada

- DFM del formulario `TFrmSetup`: `TCheckBox CheckBoxAutoStart` en General, junto a las casillas de sistema; la inspección del original registró `AutoStart=1` en su `hexelon.ini`. El texto de ayuda del tema General describe el inicio conjunto con Windows y el icono en bandeja.
- El mecanismo concreto del original para registrarse no se observó. Se usa el mecanismo estándar de Windows para el usuario actual, con nombre propio, y se documenta como decisión propia:
  - clave `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`;
  - valor `rHEXelon`, tipo REG_SZ, con la ruta del ejecutable entrecomillada.
- Se añadió la dependencia **`winreg = "0.10.1"`** (ya estaba en la caché local; su dependencia `winapi 0.3.9` también). La API es segura y no requiere `unsafe` en el código del proyecto.

## 2. Comportamiento

- **UI General:** nueva casilla `[ ]/[x] Iniciar con Windows` debajo de las cuatro casillas de «recordar». El panel mantiene 448×360 y también conserva el selector de separador; la nota de opciones no disponibles ya solo menciona ajustar a bordes, pistas y bandeja.
- **Borrador:** abrir Program settings copia la preferencia activa. Pulsar la casilla actualiza solo el borrador. **Cancelar** no escribe ni el archivo ni el registro. **Guardar** aplica sin cerrar; **Aceptar** aplica y cierra.
- **Guardar/Aceptar:** al aplicar la casilla se actualiza `App.auto_start`, se persiste `auto_start=0/1` en `rhex-ajustes=1` y, si la app se inició por `run` (no en pruebas ni en `App::new`), se escribe o borra el valor `rHEXelon`:
  - activar → `set_value` con `"\"<ruta actual de rhex-app.exe>\""`;
  - desactivar → `delete_value`; si el valor ya no existe, se considera éxito.
- **Error de registro:** si la escritura/borrado falla al pulsar Guardar, el borrador sigue abierto, `saved=false` y General muestra el error en rojo en la línea de estado. Con Aceptar, un fallo de registro tampoco cierra el diálogo.
- **Arranque:** `run` carga `auto_start` del archivo; si es verdadero, sincroniza el valor con la ruta actual del ejecutable (así se corrige si la app se movió). Los archivos anteriores sin `auto_start` se leen como falso.
- **Pruebas:** `App::new` deja `auto_start_registry = false`; por eso las pruebas de integración de borrador/persistencia no escriben en el registro real. Se comprobó con `reg query` que `rHEXelon` no existe tras ejecutarlas.
- **Comando:** `startup_command` entrecomilla la ruta completa del ejecutable; incluye espacios si la instalación está en `Program Files`.

## 3. Pruebas y validación

- **102 pruebas verdes**: 34 del núcleo y 68 de la aplicación.
- Nueva unitaria en `app.rs`: `comando_de_inicio_entrecomilla_la_ruta` con una ruta con espacios.
- Nueva integración en [`tests/settings.rs`](../../crates/rhex-app/tests/settings.rs): `inicio_con_windows_borrador_persistencia_sin_tocar_registro_en_pruebas`:
  - por omisión desactivado; pulsar la casilla no aplica hasta Guardar; Cancelar descarta;
  - Guardar activa, persiste `auto_start=1` y carga el archivo;
  - Aceptar desactiva, cierra y persiste `auto_start=0`.
- Unitarias de `LocalSettings` ampliadas: `auto_start=1` ida y vuelta y ausencia de la clave = falso.
- Captura actualizada: [Program settings → General con Iniciar con Windows](../fase2/capturas/ventana-ajustes-general.png).
- Regresiones intactas: 657/657 expresiones, 310/310 cadenas de unidades, columna, teclados, decimales, separador y ayuda.
- `cargo fmt --all -- --check`, Clippy `-D warnings`, pruebas debug/release y `cargo build -p rhex-app --offline` pasan.

## 4. Límites

- **No se probó una escritura real en la clave Run desde la interfaz**; sería un efecto sobre el arranque del usuario. Sí se probó la lógica de borrador, persistencia y construcción del comando; el camino `winreg` compila. El valor no existía tras las pruebas.
- No se añade icono a la bandeja ni la opción «minimizado a bandeja»; siguen pendientes junto con ajuste a bordes y pistas.
- El nombre del valor (`rHEXelon`) y la ruta actual del ejecutable son propios. No se usa `AutoStart` del `.ini` original ni se lee/escribe su registro.
- Al ser una preferencia por usuario, solo afecta al usuario de Windows actual. Si la ruta del ejecutable cambia con la casilla activa, el siguiente arranque de `rhex-app` la corrige.
- La prueba manual real de clic y teclado sigue pendiente por la limitación conocida de CUA.
