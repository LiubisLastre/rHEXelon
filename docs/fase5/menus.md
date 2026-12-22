# Fase 5 — menús Archivo, Edición y Opciones

> **Nota de estado (22-12-2026):** D‑043 añadió navegación por teclado y D‑044 pistas a los elementos de menú; ambas se conservan como antecedente. **D‑064 sustituye la presentación y la interacción descritas en esta ficha:** barra superior siempre disponible, paneles sin relieve por fila, Edición en dos columnas, sin «Cerrar menú», resaltado compartido entre puntero y teclado, flechas horizontales entre menús, Alt+letra con selección inicial y sin globos de ayuda dentro de las filas. El estado vigente está en [rediseño de los menús](menus-rediseno.md).

> **Iconos (D‑065, 22-12-2026):** cada acción y cada rótulo de sección tiene un icono vectorial propio; las casillas de estado quedan a la derecha y usan un check vectorial. Véase [iconos de los menús](menus-iconos.md).

**Fecha:** 19‑12‑2026. **Estado:** quinto incremento de Fase 5 ejecutado. La barra superior ya despliega **Archivo**, **Edición**, **Herramientas**, **Opciones** y **Ayuda** (esta última abre la ayuda propia desde el incremento anterior). No se ejecutó el oráculo; las entradas se tomaron de las cadenas de menú del archivo de idioma inglés original.

## 1. Evidencia aplicada

Comentarios de menú en `english.lng` (cadenas 830–962):

- **File:** `Close`/`Exit` (y un ítem de envío de mensaje de error por correo, fuera de alcance).
- **Edit:** `Undo`, `Redo`, `Functions`, `Variables`, `Numeral system` (Binary/Octal/Decimal/Hexadecimal), `Measure of angle` (Degree/Radian/Grad), `Prompter`, `Carry result to math expression`, `Erase math expression`, `Add the math expression into history`, `Take a math expression from history`, `Improve the math expression`.
- **Options:** `Program settings`, `Always on top`.
- **Help:** `Index`, `Shortcuts`, `About HEXelon`; también correo al autor, comprobar versión y patrocinador, que quedan fuera de alcance o sin implementar.

No hay capturas de estos menús desplegados en el original; el orden, atajos, textos propios y presentación compacta son adaptación de esas entradas y de la ayuda de atajos ya verificada.

## 2. Implementación

- **Archivo:** `Salir` ejecuta `ExitApplication`, que pide a iced cerrar la ventana más reciente (`window::close`). `Cerrar menú` cierra el desplegable. No se incluye el ítem de envío de error por correo (online, D‑004).
- **Edición:** desplegable de 242 px con las acciones, todas conectadas a mensajes existentes:
  - Deshacer (Ctrl+Z), Rehacer (Ctrl+Y);
  - Funciones (F2), Variables (F3);
  - Prompter (Espacio);
  - Llevar resultado (Ctrl+Enter), Borrar expresión (Ctrl+Del);
  - Añadir al historial (Ctrl+Insert), Tomar del historial (Ctrl+H);
  - Mejorar expresión (Ctrl+I).
  - Los submenús originales de sistema numérico y medida angular se presentan como dos filas compactas de botones `bin oct dec hex` y `deg rad grad`, con la opción activa en amarillo. Al pulsar cualquiera se actualiza la calculadora activa y se cierra el menú.
- **Opciones:** se sustituyeron los textos provisionales por las entradas reales: `Configuración general…` (abre Program settings) y `Siempre encima  [ ]/[x]` (alterna Ctrl+T). El estado mostrado refleja el booleano `always_on_top` de la sesión. `Cerrar menú` cierra.
- **Herramientas** conserva `Conversor de unidades`, `Conversor de divisas (fuera de alcance)` y `Columna de números`.
- **Ayuda** abre/cierra la ayuda propia de atajos (F1), no un submenú con About/Index. Es una limitación documentada.
- **Exclusión y cierre automático:** abrir un menú cierra los otros. Cualquier mensaje que no sea uno de los cuatro toggles de menú cierra todos los menús al comienzo de `App::update`; así una acción elegida (base, ángulo, deshacer, etc.) no deja el desplegable abierto.
- Los botones de base y ángulo se centraron con un contenedor centrado; la primera captura mostró que las etiquetas se recortaban a la izquierda y se corrigió antes de cerrar el incremento.

Capturas propias:

- [Menú Archivo](../fase2/capturas/ventana-menu-archivo.png)
- [Menú Edición corregido](../fase2/capturas/ventana-menu-edicion.png)
- [Menú Opciones actualizado con Siempre encima marcado](../fase2/capturas/ventana-menu-opciones.png)

## 3. Pruebas y validación

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
cargo test --workspace --release --offline
cargo build -p rhex-app --offline
```

- **89 pruebas verdes**: 32 del núcleo y 57 de la aplicación.
- Nuevas en [`tests/menus.rs`](../../crates/rhex-app/tests/menus.rs):
  - apertura/exclusión entre File/Edit/Tools/Options y cierre de Edit al ejecutar base, ángulo, Clear o al pulsar Opciones → Siempre encima;
  - Editar → Prompter conserva la expresión al cancelar; Editar → Añadir al historial abre la confirmación y añade tras aceptar; Editar → Tomar del historial abre el historial; Archivo → Salir cierra el menú y despacha la tarea sin ejecutarla en prueba headless;
  - Mejorar expresión desde el menú modifica `sin(30)+pi` a `Sin(30)+Pi`, y Deshacer desde el menú la revierte.
- Regresiones intactas: 657/657 expresiones, 310/310 cadenas de unidades, casos de columna, ajustes y formato/atajos.

## 4. Límites y pendientes

- Los menús no tienen navegación por teclado (flechas, Alt+letra, Esc para cerrar); solo clic y los atajos directos ya enlazados. La prueba manual real del clic sigue pendiente porque la entrada sintética de CUA no llega a winit.
- Edición muestra los submenús de base/ángulo como filas; no son submenús anidados como en el original. File solo contiene Salir/Cerrar menú; no se implementan el correo ni los ítems online del menú Ayuda (About/Index/versión/patrocinador).
- Los textos visibles son propios en español, no los literales ingleses del original.
- Ayuda se convirtió después en menú desplegable con Índice de atajos y About propio (`docs/fase5/acerca-y-persistencia.md`); la pestaña Teclado se añadió en `docs/fase5/teclados.md`.
- Restan pestaña Idioma, opciones de sistema no verificadas y prueba manual general.
