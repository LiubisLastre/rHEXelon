# Fase 5 — ajustes locales: general y casillas de «recordar»

**Fecha:** 19‑12‑2026. **Estado:** primer incremento de Fase 5 ejecutado. La pantalla «Program settings» ya expone y guarda las cuatro casillas de «recordar», se eliminó el carácter provisional de D‑013 y los valores por omisión son los observados en el original: **desmarcados**. Las demás pestañas y las opciones de sistema no verificadas quedan pendientes y se muestran como tales.

> **Nota de estado (22‑12‑2026, D‑061):** Configuración es ahora una ventana nativa independiente de 448×360 de cliente, con marco del sistema, título localizado, icono y ayuda dentro de ella. Se eliminó la cabecera interior duplicada; las tres pestañas comparten tamaño. Cerrar con la X descarta el borrador. Detalle en [ventanas secundarias](ventanas-secundarias.md).

## 1. Evidencia aplicada

Se usó [ajustes-resultados.md](../oraculo/ajustes-resultados.md) y los criterios A7 de [criterios-aceptacion.md](../g0/criterios-aceptacion.md).

- Estado observado en el original: `remember angle`, `remember numeral system`, `remember formula` y `remember value of memory` desmarcadas.
- **Guardar** persiste las casillas sin cerrar el diálogo. **Aceptar** aplica y cierra. **Cancelar** no aplica cambios pendientes.
- Con las casillas activas, el original recuperó entre ejecuciones: modo angular `rad`; sistema `hex` y memoria `3`; expresión `4+5` con resultado `hex: 09` cuando se había confirmado con Enter. El historial persistió con independencia de esas casillas.
- **GAP‑S1:** en el original, `1+2` sin Enter no quedó guardado en el primer intento. Nuestro almacén propio guarda la sesión tras cada interacción; no se imita esa anomalía de escritura del original.
- **GAP‑S2/S3/S4:** `show hints` no ocultó las líneas informativas; snap, inicio con Windows, bandeja, separador de miles y otras pestañas no se verificaron funcionalmente. No se les atribuye un efecto ficticio.

## 2. Archivo propio de ajustes

Formato `rhex-ajustes=1` en **`%APPDATA%\rhex-app\ajustes.txt`**:

```text
rhex-ajustes=1
remember_angle=0
remember_numeral=0
remember_expression=0
remember_memory=0
```

- Lectura estricta: cabecera, cuatro claves obligatorias, valores `0`/`1`, sin claves desconocidas ni repetidas.
- Escritura por archivo temporal `.tmp` y reemplazo. Nunca se toca `%APPDATA%\HEXelon`.
- `LocalSettings { remember: RememberOptions }` y `RememberOptions::default()` tienen las cuatro casillas en `false`.
- `rhex-app::run` carga primero los usuarios, después los ajustes y por último la sesión; la restauración usa las casillas actuales de ajustes. `PersistedSession` conserva el campo `remember` por compatibilidad con el formato de sesión anterior, pero **ya no es la fuente de verdad ni sobrescribe los ajustes**.
- Consecuencia de la migración: una sesión antigua con `remember_*=1` escritos por la versión provisional no activa por sí sola el recuerdo. El usuario debe marcar las casillas en la pantalla de ajustes.

## 3. Pantalla y flujo

- **Acceso:** opción superior **Opciones** (menú desplegable con «Configuración general…»).
- Capa centrada «Program settings» de 448×318 dentro de la ventana principal, con pestañas General, Idioma, Publicación, Teclado y Conexión. Solo General está activa; las demás se muestran deshabilitadas y no simulan funciones.
- Grupo **«Al cerrar el programa»** con cuatro casillas propias dibujadas como `[ ]` / `[x]`:
  - Recordar ángulo;
  - Recordar sistema numérico;
  - Recordar fórmula;
  - Recordar valor de memoria.
- Botones **Aceptar**, **Guardar** y **Cancelar**, más cierre × equivalente a Cancelar.
  - **Guardar:** aplica el borrador a los ajustes actuales, escribe el archivo propio si hay ruta configurada y deja la pantalla abierta con el aviso «Cambios guardados.». El guardado de sesión de la interacción mantiene la instantánea coherente.
  - **Aceptar:** aplica el borrador, guarda y cierra.
  - **Cancelar:** cierra y descarta lo cambiado desde el último Guardar.
  - Al abrir la pantalla se copian las casillas actuales a un borrador; alternar una casilla no cambia la restauración hasta Guardar o Aceptar.
- La pantalla indica explícitamente que ajustar a bordes, inicio con Windows, pistas, bandeja y separador de miles **no están disponibles porque su efecto no se verificó**. No se muestran controles engañosos que no hagan nada.
- No se implementan las pestañas Idioma, Publicación, Teclado ni Conexión de la configuración; el cambio de idioma, publicación/descarga online y proxy siguen fuera de alcance o pendientes. La personalización de teclados por arrastre todavía no se ofrece en esta pantalla.

Capturas propias:

- [Program settings, General con las casillas desmarcadas](../fase2/capturas/ventana-ajustes-general.png)
- [Menú Opciones con Configuración general](../fase2/capturas/ventana-menu-opciones.png)

Las capturas se obtuvieron con el binario real y una utilidad temporal que sembraba los mensajes; la utilidad se eliminó y el binario principal se restauró.

## 4. Efecto real de la restauración

`App::restore_persisted` aplica ahora las casillas actuales:

| Casilla | Restaurado si está marcada | Si está desmarcada |
|---|---|---|
| Recordar ángulo | modo angular de cada calculadora | `deg` en las tres |
| Recordar sistema numérico | base de salida de cada calculadora | `dec` en las tres |
| Recordar fórmula | expresión de cada calculadora | vacía en las tres |
| Recordar valor de memoria | memoria guardada en bits x87 | `0` |

- Las tres calculadoras se procesan con el mismo criterio por campo; la memoria es compartida.
- El historial se restaura siempre.
- La calculadora activa se sigue restaurando siempre, como en la implementación anterior; el oráculo no midió el caso con casillas desmarcadas.
- Las expresiones restauradas se reevalúan con los usuarios cargados y la configuración angular/base resultante.

## 5. Pruebas y validación

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
cargo test --workspace --release --offline
cargo build -p rhex-app --offline
```

- **68 pruebas verdes** en debug y release: 28 del núcleo y 40 de la aplicación.
- Nuevas en [`tests/settings.rs`](../../crates/rhex-app/tests/settings.rs):
  - defaults desmarcados, apertura por Opciones, borrador que no se aplica hasta Guardar, Cancelar que descarta y Guardar que no cierra;
  - archivo de ajustes: ausencia inicial, escritura de Guardar, escritura de Aceptar, recarga y deserialización;
  - restauración real: con todo desmarcado solo sobrevive el historial; con todo marcado vuelven expresión `4+5`, resultado `hex: 09`, memoria `9`, ángulo radianes y base hexadecimal; con casillas selectivas solo vuelve lo permitido y se recalcula.
- Nueva unitaria en `storage.rs` para defaults, ida y vuelta, casillas faltantes, inválidas o repetidas.
- Las pruebas de persistencia existentes ahora activan explícitamente las casillas cuando quieren comprobar la restauración, reflejando que los defaults reales son desmarcados.
- Capturas revisadas: la pantalla y el menú Opciones caben en la ventana de 457×399 sin recortes.

## 6. Pendientes

- Prueba manual real de interacción con ratón/teclado; la entrada sintética de CUA sigue sin llegar a winit.
- Pestañas Idioma, Teclado y las opciones de sistema no verificadas; no se promete su efecto.
- Restan opciones de sistema no verificadas y prueba manual. Idioma quedó como pestaña informativa (P‑002 pendiente) y la ayuda pasó a ser contextual en los incrementos 7–8 de Fase 5.
- **Actualización:** el separador de miles se implementó en el duodécimo incremento con las diez opciones observadas (ver [separador-miles.md](separador-miles.md)); la nota histórica de que estaba no disponible ya no aplica. El resto de opciones de sistema sigue sin efecto.
- **Actualización:** «Iniciar con Windows» se implementó en el decimotercer incremento mediante una preferencia persistente y el valor de registro propio (ver [inicio-windows.md](inicio-windows.md)); no incluye icono/minimizar a bandeja.
- La ayuda contextual y las pantallas nativas originales más grandes siguen adaptadas a capas propias dentro de la ventana principal.
