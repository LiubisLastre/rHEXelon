# Fase 5 — continuación de los puntos 1 y 2

**Fecha:** 21‑12‑2026. **Estado:** bloque de continuación de los puntos 1 y 2 (D‑041 a D‑046) completado y verificado. Incluye bandeja completa, teclados v2 con conjunto activo persistido y arrastre, atajos globales, navegación de menús por teclado, pistas completas e instancia única. **138 pruebas verdes** (38 núcleo, 11 plataforma, 90 aplicación), Clippy y formato limpios. **El usuario confirmó manualmente el 21-12-2026 todas las interacciones nativas** descritas en §6. Detalle de la instancia en [instancia única](instancia-unica.md).

## 1. Bandeja completa (D‑041)

No se observó en el original el menú contextual ni el efecto de la X. Se adoptó una decisión propia documentada:

- `WM_RBUTTONUP` o `WM_CONTEXTMENU` abre un menú Win32 con **Mostrar** y **Salir**. Mostrar restaura y activa la ventana; Salir pide el cierre real.
- Con el icono **realmente registrado**, `WM_CLOSE` (X o Alt+F4) oculta la ventana en la bandeja en vez de cerrar. Sin icono registrado, el cierre sigue el camino normal: nunca se esconde una ventana sin forma de recuperarla.
- `Archivo → Salir` llama a `rhex_platform::request_tray_exit()` antes de `window::close`; la siguiente orden de cierre atraviesa la subclase y sale de verdad. El mismo mecanismo usa el menú contextual.
- `WM_QUERYENDSESSION` marca una salida solicitada para que el cierre por fin de sesión no quede oculto.
- El clic izquierdo o doble clic sigue restaurando. El icono continúa siendo el genérico del sistema hasta que exista un recurso de marca propio (P‑001).

Pruebas unitarias nuevas en `crates/rhex-platform/src/tray.rs`: distinción clic izquierdo/derecho, reconocimiento de Mostrar/Salir y regla de ocultar solo con icono registrado y sin salida explícita. La parte Win32 con Explorer real se verifica manualmente.

## 2. Teclados: conjunto activo y arrastre (D‑042)

- El archivo propio pasa a `rhex-teclados=2` e incluye `active=N` (0–4). La lectura sigue aceptando `rhex-teclados=1` sin esa línea, que se interpreta como conjunto activo 1. Se rechazan archivos v2 sin activo, activo duplicado o fuera de rango.
- `KeyboardConfig { sets, active }`, `encode_keyboards_with_active`, `decode_keyboards_with_active`, `load_keyboards_with_active` y `save_keyboards_with_active` son la API nueva. Las funciones anteriores conservan su firma y delegan con activo 0.
- `App::persist_keyboards` guarda conjuntos y activo; `run` restaura ambos con `restore_keyboard_config`. Cambiar de conjunto en la botonera ya se persiste.
- En Program settings → Teclado, el inventario y las 24 posiciones usan `mouse_area`: pulsar un elemento inicia el arrastre, soltarlo en una posición lo asigna y soltarlo de nuevo en el inventario cancela. Las posiciones se tiñen suavemente mientras hay un arrastre. El flujo anterior (elegir y pulsar) sigue funcionando. El editor conserva las teclas C fija y los huecos.
- No se añaden funciones/variables de usuario al inventario: su presencia en el original no está observada (GAP‑S4).

Pruebas: ida y vuelta de `KeyboardConfig`, compatibilidad v1, rechazo de v2 inválido, arrastre/cancelación y persistencia del conjunto activo con restauración efectiva de la botonera.

## 3. Atajos globales y navegación de menús (D‑043)

- `subscription` registra `iced::keyboard::on_key_press` para toda la ventana y publica `Message::KeyPressed { key, modifiers }`. `App::shortcut_message` decide el significado según el estado.
- El editor ya no captura los atajos globales: los deja sin enlazar para que no actúen dos veces y para que no se aplique además el atajo estándar de iced (por ejemplo Ctrl+Z). Espacio sigue abriendo el prompter solo con el editor enfocado.
- Los atajos funcionan con el foco en cualquier control de la ventana principal mientras no haya una capa que los bloquee. Prompter consume flechas, Enter y Escape; la columna consume F2 si no hay otra capa encima; con ajustes, unidades, gestores, historial, ayuda o menús abiertos no se edita el fondo.
- **Alt+F/E/T/O/H** abre Archivo, Edición, Herramientas, Opciones o Ayuda. Con un menú abierto, las flechas recorren sus elementos accionables (saltando el ítem deshabilitado de divisas y con vuelta circular), **Enter** ejecuta y **Escape** cierra sin actuar. El foco se muestra en amarillo. El menú de decimales también se recorre así.
- Se corrigió la exclusividad: abrir Herramientas, Opciones, Archivo o Edición ahora cierra también Ayuda y el menú de decimales. Antes podían quedar abiertos a la vez.

Pruebas: atajos reconocidos sin depender del foco del editor, el editor no los duplica, capas bloquean, prompter consume sus teclas, Alt+letra, flechas con vuelta, Enter, Escape y recorrido hasta una base del menú Edición.

## 4. Más pistas y caso de pegado (D‑044 y D‑046)

- `show_hints` ahora envuelve también **todos** los elementos de los menús Archivo, Edición, Herramientas, Opciones, Ayuda y decimales, con textos propios; los elementos deshabilitados conservan su pista explicativa.
- Capas: pestañas y pie de Program settings; cerrar y controles de la columna; ayuda/cerrar del conversor. Los textos nuevos son propios y no copian el `.lng` original.
- **D‑046:** se añadieron pistas propias a los gestores de funciones y variables (cierre, pestañas, filtro, acciones, Guardar/Cancelar y limpiar expresión), al historial (cierre, borrar y cuerpo de cada entrada), a los botones de los modales, a la ayuda contextual y a Acerca de. Las filas del prompter ya muestran su ayuda en la línea `info` y el menú contextual Win32 de bandeja no usa widgets de iced. El hover real de las pistas nuevas queda pendiente de prueba manual; no se copia el sistema original (GAP‑S5).
- Se añadió la integración `abrir_un_menu_cierra_ayuda_y_decimales`: abrir Herramientas, Opciones, Archivo o Edición cierra Ayuda y el menú de decimales, y abrir decimales cierra los menús principales.
- Se añadió una prueba de estado para pegado y reemplazo de selección: ambos son un solo paso de deshacer, un pegado incompleto deja error en línea sin modal y pegar vacío sin selección no crea otro paso. Esto cubre el caso automatizable de GAP‑U1; la observación contra el original sigue pendiente.
- Se añadió una prueba de integración de la columna para eliminar la primera y la última fila, mantener una selección válida, vaciar la tabla y dejar un error de sintaxis como fila en rojo sin modal (GAP‑K1).
- Se añadió una unitaria del núcleo para comprobar que índices de categoría/unidad fuera de rango y magnitudes como `1e4933`, `-1e4933` o `1e9999` devuelven `...` sin pánico ni desbordamiento en el conversor (GAP‑U2).
- Se añadió `crates/rhex-core/tests/robustness.rs`: 3000 cadenas seudoaleatorias y entradas truncadas para el evaluador, y 2000 magnitudes/categorías para el conversor, sin pánicos ni resultados vacíos. Es una garantía local de robustez, no una comparación de valores con el original.

## 5. Verificación

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
cargo test --workspace --release --offline
cargo build -p rhex-app --offline
cargo build -p rhex-app --release --offline
```

Resultado vigente: **138 pruebas verdes** (38 núcleo, 11 `rhex-platform`, 90 app) en debug y release. Las regresiones de 657 expresiones y 310 cadenas de unidades siguen intactas. No se ejecutó el oráculo ni se tocaron datos reales de `%APPDATA%\HEXelon`.

## 6. Comprobación manual realizada por el usuario · 21-12-2026

El usuario confirmó que todas las pruebas manuales siguientes funcionan. La lista se conserva como referencia de lo comprobado.

1. Con Explorer real y la casilla de bandeja activa: clic derecho en el icono → Mostrar/Salir; cerrar con X y Alt+F4 y comprobar que la ventana queda en la bandeja; Archivo → Salir y Salir del menú contextual deben terminar el proceso.
2. Desactivar el icono de bandeja, Guardar y comprobar que X cierra la app y no queda ningún icono.
3. Abrir Program settings → Teclado, arrastrar un elemento del inventario a una tecla, soltar y Guardar; comprobar que la etiqueta cambia, que se puede usar y que Cancelar descarta. Elegir un conjunto distinto en la botonera, reiniciar y verificar que sigue activo.
4. Con foco en un botón (no en el editor) probar F9, Ctrl+Q y Ctrl+W; abrir Opciones con Alt+O, moverse con flechas, activar «Siempre encima» con Enter y cerrar con Escape.
5. Con «Mostrar pistas» activo, pasar el ratón por elementos de cada menú, por las pestañas/pie de ajustes, por los botones de la columna y por el conversor; desactivar la casilla y comprobar que desaparecen.
6. Pasar el ratón por las pistas nuevas de D‑046 (gestores, historial, modales, ayuda y Acerca de) y comprobar que aparecen y desaparecen.
7. Con la primera instancia oculta en la bandeja, lanzar un segundo proceso: no debe aparecer otra ventana ni icono y la primera debe restaurarse y pasar al frente.
8. Arrastrar la ventana por la barra de título hasta los bordes con la casilla de ajuste activa y comprobar que se pega al marco visible sin tapar la barra de tareas.

Resultado: confirmación manual completa del usuario el 21-12-2026. No quedan comprobaciones manuales pendientes de D‑040 a D‑046.
