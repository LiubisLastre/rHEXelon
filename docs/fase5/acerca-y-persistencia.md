# Fase 5 — menú Ayuda, Acerca de rHEXelon y persistencia de «Siempre encima»

**Fecha:** 19‑12‑2026. **Estado:** séptimo incremento de Fase 5 ejecutado. **Ayuda** pasa a ser un menú desplegable con **Índice de atajos (F1)** y **Acerca de rHEXelon**; el estado **Siempre encima** se guarda en el archivo de ajustes y se aplica al arrancar. No se ejecutó el oráculo; los textos de Acerca de son propios.

## 1. Evidencia aplicada

- Comentarios de menú de `english.lng`: **Help → Index**, **Help → Shortcuts**, **Help → About HEXelon**; también correo al autor, comprobar versión y patrocinador, que siguen fuera de alcance o sin implementar.
- Configuración observada del original: `AlwaysOnTop=0` en `hexelon.ini`; el menú Options ofrece `Always on top`. Su persistencia funcional entre reinicios no se había probado (GAP‑S2), por lo que aquí se implementa como decisión propia coherente con el nombre y el control existente.
- No se observó el contenido del diálogo About del original. El nuestro es texto propio, breve y en español, no una copia.

## 2. Menú Ayuda

- El botón **Ayuda** de la barra superior ya no abre directamente la ayuda: despliega un menú de 242 px con:
  - **Índice de atajos (F1)** → abre/cierra la ayuda propia existente de 21 atajos;
  - **Acerca de rHEXelon** → abre el diálogo informativo;
  - **Cerrar menú**.
- El menú se excluye con los demás (Archivo, Edición, Herramientas, Opciones): abrir uno cierra los otros y cualquier acción distinta de un toggle los cierra al inicio de `update`.
- **F1** sigue abriendo/cerrando directamente la ayuda de atajos.
- **Acerca de rHEXelon** es una capa centrada de 400×232 con versión `env!("CARGO_PKG_VERSION")` (0.1.0), descripción propia de reimplementación en Rust + iced, aviso de no afiliación con HEXelon MAX, nota de marca/licencia pendiente, ruta local `%APPDATA%\rhex-app`, aviso de funcionamiento sin red y botón Cerrar/×. Al abrirlo se cierran otras capas; F1 o el menú pueden reabrirlo después.

Capturas propias:

- [Menú Ayuda desplegado](../fase2/capturas/ventana-menu-ayuda.png)
- [Acerca de rHEXelon](../fase2/capturas/ventana-acerca-de.png)

## 3. Persistencia de «Siempre encima»

- `LocalSettings` incorpora `always_on_top: bool` y el formato `rhex-ajustes=1` escribe `always_on_top=0/1`.
- Compatibilidad: un archivo de ajustes anterior sin la clave se acepta con `always_on_top = false`; la clave repetida o inválida se rechaza.
- Ctrl+T y **Opciones → Siempre encima [ ]/[x]** cambian `App.always_on_top`, y el guardado de ajustes al final de `update` escribe el archivo propio (si hay ruta configurada). También se escribe al pulsar Guardar/Aceptar en Program settings.
- `run` carga los ajustes y fija `always_on_top`; `run_with_app` prepara una tarea inicial `window::change_level(AlwaysOnTop)` si está activo. El efecto real de nivel de ventana no se verificó con interacción manual (la limitación de CUA continúa); sí la persistencia y la tarea despachada.
- Abrir/cerrar el diálogo About no altera por sí mismo el estado de siempre encima.

## 4. Pruebas y validación

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
cargo test --workspace --release --offline
cargo build -p rhex-app --offline
```

- **95 pruebas verdes**: 32 del núcleo y 63 de la aplicación.
- Nueva en [`tests/menus.rs`](../../crates/rhex-app/tests/menus.rs): menú Ayuda → Índice abre/cierra la ayuda, Ayuda → About abre/cierra el diálogo y cierra el menú; no cambia siempre encima.
- Nueva en [`tests/settings.rs`](../../crates/rhex-app/tests/settings.rs): alternar siempre encima y persistir `always_on_top=1`, recargar y aplicar el estado; alternar de nuevo.
- Ampliada la unitaria de `LocalSettings`: `always_on_top=1` se escribe y lee; un archivo anterior sin la clave queda en falso.
- Regresiones intactas: 657/657 expresiones, 310/310 cadenas de unidades, columna, ajustes, teclados y menús.

## 5. Límites y pendientes

- El contenido de **About** e **Index** del original no está medido; nuestro About es propio y el Índice es la lista de atajos propia ya existente, no el CHM original.
- **Idioma** sigue pendiente de decisión P‑002; no se añade selección de idiomas ni se copian archivos `.lng`.
- Opciones de sistema no verificadas (snap a bordes, inicio con Windows, pistas, icono/minimizar a bandeja, separador de miles) siguen sin efecto y así se muestra en Program settings.
- El efecto visual/OS de «Siempre encima» y la aplicación inicial de la tarea no se probaron manualmente; solo la persistencia y el envío de la tarea.
- Sigue pendiente la prueba manual real de interacción con la ventana; la entrada sintética de CUA no llega a winit.
