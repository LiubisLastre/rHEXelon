# Fase 3 — funciones y variables de usuario

**Fecha:** 19‑12‑2026. **Estado:** primer incremento implementado, probado y revisado con capturas de la ventana real. Los gestores locales de funciones/constantes y variables ya viven dentro de `rhex-app`; la matemática sigue en `rhex-core`. La interacción manual con teclado/ratón sigue pendiente porque la entrada sintética de CUA no llega a winit.

> **Nota de estado (22‑12‑2026, D‑061):** los gestores de Funciones y Variables son ahora ventanas nativas independientes de 448×366 y 448×360 de cliente, con marco del sistema, icono, título localizado y ayuda dentro de su ventana. Comparten un único estado/ventana: reabrir el mismo tipo lo enfoca y abrir el otro sustituye la ventana actual. Insertar cierra el gestor tras insertar. Detalle en [ventanas secundarias](../fase5/ventanas-secundarias.md).

## 1. Evidencia de partida

Se usó [gestion-usuario-resultados.md](../oraculo/gestion-usuario-resultados.md) y los criterios A4 de [criterios-aceptacion.md](../g0/criterios-aceptacion.md). Comportamiento observado que se reproduce:

- F2 abre «Functions and constants»; F3 abre «Variables of user»; también se abre desde los botones Funciones y Variables.
- Funciones: lista con filtro y vistas Integradas/Usuario/Todas; New abre formulario con nombre, variables, fórmula, autor (`unknown` por omisión) y descripción; Edit conserva el nombre fijo y permite cambiar el resto; Save devuelve a la lista y reevalúa las expresiones existentes; Delete elimina sin confirmación; Insert escribe solo el nombre sin paréntesis.
- Variables: lista nombre/valor; New y Edit habilitan los campos y Save; Edit puede renombrar y cambia la clave; Insert escribe el nombre y evalúa; Delete elimina sin confirmación.
- Guardar `ZzTest123(x)=x+1` y usarla con 41 da 42; cambiar la fórmula a `x+2` cambia la expresión existente a 43; borrar la función deja error de nombre desconocido. La variable `zz_var_prueba=2.5` renombrada a `zz_var_editada=7.25` evalúa 7.25 y su nombre es insensible a mayúsculas.
- Import/Export online quedan fuera de alcance. No se añadieron botones ni clientes de publicación/descarga.

## 2. Interfaz

- **Funciones y constantes:** capa centrada de 448×366 dentro de la ventana principal. Filtro de texto, Limpiar filtro, pestañas Todas/Integradas/Usuario, lista desplazable, detalles de la selección, Nueva/Editar/Eliminar/Insertar/Cerrar y conmutador «Limpiar expresión».
- **Formulario de función:** Nueva función o Editar función; campos Nombre de la función (solo editable al crear), Variables de la función, Fórmula, Autor y Descripción; Guardar/Cancelar y mensaje de error en rojo. En edición el nombre queda fijo, como en el original.
- **Variables de usuario:** capa de 390×304; lista Nombre/Valor, formulario inferior Nombre = Valor con Guardar/Cancelar, y botones Nueva/Editar/Eliminar/Insertar/Cerrar. Sin formulario activo los campos están deshabilitados.
- Los gestores son capas propias de la ventana principal, no ventanas nativas separadas. Se cierran con ×, Cerrar o al insertar.
- F2/F3 se enrutan desde el editor mediante el mismo mecanismo de teclado que Espacio y Ctrl+Z. Los botones Funciones y Variables de la barra inferior abren los gestores.

Capturas propias:

- [Gestor de funciones filtrado con una función seleccionada](../fase2/capturas/ventana-funciones-usuario.png)
- [Formulario de edición de función](../fase2/capturas/ventana-funcion-editar.png)
- [Gestor de variables](../fase2/capturas/ventana-variables-usuario.png)

Las capturas se obtuvieron con una utilidad temporal que arrancaba la vista real con estado sembrado; la utilidad no quedó en el repositorio.

## 3. Evaluación

`App` conserva ahora las definiciones de usuario y, en cada evaluación, construye una `rhex_core::Session` con la configuración angular/base de esa calculadora, registra todas las variables y funciones de usuario y evalúa la expresión mediante `Session::evaluate`. Después formatea el valor con `rhex_core::format_value`. No hay fórmulas en la interfaz.

- Las variables se guardan como Extended exacto; el texto del campo Valor se conserva para reeditarlo.
- Las funciones se registran con sus parámetros formales y su fórmula; el núcleo comprueba la sintaxis y la aridad.
- Cualquier alta, edición o borrado recalcula **las tres calculadoras**. Así una expresión existente pasa de 42 a 43 al cambiar la fórmula, o a error de nombre desconocido al borrar la definición, sin esperar a cerrar el gestor.
- Insert escribe el nombre en el cursor. Si «Limpiar expresión» está activo, borra antes la expresión de la calculadora activa. El texto se inserta sin paréntesis; el usuario completa la llamada.
- Nombres de funciones y variables son insensibles a mayúsculas. Una variable y una función no pueden compartir nombre; tampoco pueden colisionar con funciones o constantes integradas. Estas reglas se validan con `Session` y con una comprobación propia de duplicados.

## 4. Persistencia propia

Formato `rhex-usuarios=1` en **`%APPDATA%\rhex-app\usuarios.txt`**. Nunca se lee ni escribe `%APPDATA%\HEXelon`.

- `variables.count` y `functions.count`.
- Por variable: `name`, `value` (80 bits x87 en 32 dígitos hexadecimales) y `text` (texto del campo Valor). Los textos se guardan en hexadecimal UTF‑8.
- Por función: `name`, `parameters` (separados por coma), `formula`, `author` y `description`, todos en hexadecimal UTF‑8.
- Lectura estricta: cabecera, recuentos máximos (1000), campos completos, memoria finita, hexadecimal válido y validación posterior con `Session`. Un archivo corrupto o con colisiones no se carga.
- Escritura mediante temporal `.tmp` y reemplazo. `App::new` no toca disco; `run` carga la ruta propia, restaura los usuarios antes que las expresiones de la sesión y activa el guardado tras cada interacción.
- El formato no copia el `.fun` cifrado ni el `.var` del original; es un formato propio documentado.

## 5. Reglas y límites no contrastados (GAP‑V1)

La evidencia no cerraba las validaciones finas; estas decisiones quedan documentadas y son propias:

- Se aceptan parámetros separados por coma, punto y coma o espacios; se muestran unidos por coma. Una lista vacía crea una función sin parámetros.
- Autor vacío se guarda como `unknown`; la descripción se limita a 255 caracteres. El campo Descripción es de una línea en esta versión, no un área multilínea como el original.
- Fórmula vacía, nombre inválido, parámetro duplicado o colisión integrada se rechazan manteniendo el formulario abierto con un mensaje en español. No se observó el texto exacto del original para estos casos.
- El conmutador «Limpiar expresión» se implementó como borrar la expresión activa antes de Insert. Su efecto exacto en el original no estaba verificado.
- No se probó la importación/exportación local porque el original no la ofrece por estos botones; Publish/Download online quedan fuera (D‑004).
- El prompter inicialmente no incluía variables ni funciones de usuario; se añadieron en el tercer incremento de Fase 5 (`docs/fase5/atajos-y-prompter.md`).
- No se edita el nombre de una función; para renombrarla habría que crear otra. Las variables sí se renombran y el nombre antiguo desaparece.

## 6. Pruebas y validación

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
cargo test --workspace --release --offline
cargo build -p rhex-app --offline
```

- **55 pruebas verdes**: 22 del núcleo y 33 de la aplicación (8 unitarias, 13 de estado, 6 de persistencia de sesión y 6 específicas de usuarios).
- Las pruebas de [`tests/users.rs`](../../crates/rhex-app/tests/users.rs) cubren alta/inserción/edición/borrado de función, reevaluación inmediata, variables con renombrado y valor con coma, validaciones que conservan el formulario, Insert con y sin limpieza, selección de integrados, persistencia en archivo temporal y archivo corrupto.
- La validación unitaria de `UserData` comprueba ida y vuelta, duplicados, colisión con integrados y fórmulas inválidas.
- La regresión del núcleo sigue en **657/657 expresiones**.
- Se verificó visualmente la ventana real con estado sembrado y se corrigieron dos defectos de layout detectados en las capturas: pestañas del gestor de funciones cortadas y formulario de variable desbordado; también se eliminó un estirado vertical del formulario de función causado por separadores con altura `Fill`.
- **Límite de interacción:** la entrada sintética de CUA sigue sin llegar a iced/winit. Los flujos se probaron por mensajes de estado y capturas con estado sembrado; falta la prueba manual real del usuario.

## 7. Después

Quedan pendientes: resto de menús, pestañas de idioma/teclado y opciones de sistema no verificadas de ajustes y prueba manual de interacción. El conversor de unidades, las casillas generales de «recordar», la columna de números, los atajos documentados básicos y el prompter con usuarios ya se implementaron en Fases 4–5.
