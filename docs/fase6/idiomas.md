# Idiomas del primer release — español e inglés (D‑057)

**Fecha:** 22‑12‑2026. **Estado:** implementado y verificado de forma automatizada y con capturas de estados sembrados. El usuario fijó que el primer release se distribuya en **español e inglés**; la arquitectura queda preparada para incorporar más idiomas sin cambiar el estado ni los formatos de archivo.

## 1. Decisión y comportamiento visible

- **Español** es el idioma inicial y de respaldo; **English** es el segundo idioma publicado. Ambos se muestran con su nombre nativo en el selector.
- La pantalla **Configuración → Idioma** (antes informativa) permite elegir entre los dos. La selección es un **borrador**: se aplica al pulsar **Guardar** —sin cerrar— o **Aceptar** —aplica y cierra—. **Cancelar** descarta el cambio y conserva el idioma activo.
- El cambio es inmediato al guardar: no hay que reiniciar. Al aplicarlo se reevalúan las tres calculadoras para que los errores visibles pasen al idioma nuevo.
- La preferencia se guarda en `%APPDATA%\rhex-app\ajustes.txt` como `language=es` o `language=en`, dentro del formato propio `rhex-ajustes=1`. Un archivo anterior sin la clave `language` se interpreta como español, de modo que no se pierde ninguna configuración existente. Un código desconocido o repetido se rechaza como archivo corrupto.
- Cambiar de idioma **no modifica** expresiones, resultados, memoria, historial, variables, funciones, teclas, columna ni el resto de ajustes. Los formatos de sesión, usuarios, teclados y columna no cambian.
- Los **nombres e identificadores matemáticos** (`Sin`, `Root`, `Pi`, `M+`, `bin`, `hex`, `dec`, `deg`…) no se traducen: las expresiones y los archivos guardados funcionan igual en cualquier idioma. Sí se traducen las ayudas, los botones de texto, los menús, los diálogos, las pistas y los mensajes de error.
- La aplicación **no carga archivos `.lng`** ni ningún recurso del original (D‑002). El catálogo es propio, estático y embebido en el binario: no hay archivos externos que falten al distribuir.

![Selector de idioma en español](capturas/ajustes-idioma-es.png)

![Selector de idioma en inglés](capturas/ajustes-idioma-en.png)

## 2. Arquitectura del catálogo

| Pieza | Responsabilidad |
|---|---|
| `crates/rhex-app/src/i18n.rs` | `Language { Spanish, English }` (`ALL`, `code`, `from_code`, `native_name`), catálogo inglés, `tr`, `tf`, `localize_runtime`, nombres de categorías y despacho de etiquetas de unidades. |
| `crates/rhex-app/src/i18n_units.rs` | Nombres españoles propios de las **169 unidades**. Conserva los símbolos entre corchetes y deja en inglés canónico cualquier etiqueta no traducida. |
| `App::language` y `Language` | Estado del idioma activo. `App::set_language` lo aplica, limpia el aviso de guardado anterior y recalcula. `App::settings_language_draft` expone el borrador. |
| `Message::SettingsSelectLanguage` y `SettingsState::language` | Selección dentro de la pantalla de ajustes, sin efecto hasta Guardar/Aceptar. |
| `view.rs` | Recibe el idioma activo en cada capa y construye todos los textos visibles con `tr`/`tf`. |
| `LocalSettings::language` | Campo persistido y compatible con archivos anteriores. |
| `rhex_core::format_conversion_lines_with` | Variante de `format_conversion_lines` que permite sustituir solo las etiquetas visibles; la conversión y el formato numérico son los mismos. La función histórica conserva su salida en inglés canónico para las regresiones del oráculo. |
| `rhex_platform::sync_tray_icon` | Recibe las etiquetas traducidas de **Mostrar/Salir** y las guarda como UTF‑16 terminadas en cero para el menú contextual Win32. |

### Claves y plantillas

Los textos españoles son a la vez las claves estables y el idioma de respaldo. Cada llamada `tr(lang, "…")` devuelve el español tal cual o la entrada inglesa correspondiente. Para mensajes con datos se usa `tf(lang, plantilla, &[…])`, que sustituye en orden las marcas `{}` sin cambiar su número. Forman parte del catálogo los errores de evaluación, los avisos de historial y desbordamiento, las validaciones de funciones y variables, los errores de arranque automático, los detalles de los formatos propios y los errores de carga de teclados. `localize_runtime` traduce además mensajes con datos variables (rutas, número de línea, nombre de usuario) y conserva el detalle original si no reconoce una frase.

La prueba `i18n::tests::cada_clave_usada_en_la_aplicacion_tiene_traduccion_inglesa` recorre el código de `app.rs`, `view.rs` y `lib.rs`, extrae las claves de todas las llamadas `tr`/`tf` y exige una entrada inglesa para cada una. Otra prueba recorre el catálogo de `rhex-core` y exige las 169 etiquetas españolas. Así, añadir una cadena visible sin traducirla hace fallar la suite.

### Unidades, categorías y nombres repetidos

- Las **14 categorías** se muestran en español (`ángulo`, `área`, `energía`, `información`, `longitud`, `masa`, `potencia`, `prefijo`, `presión`, `cantidad`, `velocidad`, `temperatura`, `tiempo`, `volumen`) y en inglés canónico (`angle`, `area`, …).
- `minute` y `second` existen como unidad de ángulo y como unidad de tiempo. `unit_label(lang, categoria, etiqueta)` recibe la categoría para mostrar `minuto de arco`/`segundo de arco` en ángulo y `minuto`/`segundo` en tiempo.
- El núcleo y sus factores **no cambian**. Las pruebas del oráculo siguen usando las etiquetas inglesas canónicas (310/310 cadenas); la interfaz llama a `App::units_lines`, que aplica las etiquetas del idioma activo mediante `format_conversion_lines_with`.
- Se acortaron algunas traducciones españolas largas («cuarto (EE. UU.)», «galón (EE. UU.)», «kg por centímetro^2»…) y se ensanchó la zona de listas reduciendo la columna de categorías de 102 a 88 px. Las etiquetas inglesas largas ya existentes también caben ahora. Se comprobó con capturas reales de volumen.

## 3. Cómo añadir otro idioma

1. Añadir la variante a `Language` y al array `Language::ALL`; darle un código estable nuevo en `code`/`from_code` (por ejemplo `pt`), un nombre nativo en `native_name` y una rama en `LocalSettings::decode` a través de `from_code`.
2. Crear una tabla `fn <idioma>(key: &str) -> Option<&'static str>` con las traducciones. En `tr`, `localize_runtime`, `category_name` y `unit_label` añadir la rama del idioma; si falta una entrada, el respaldo actual es el español en textos generales y la etiqueta inglesa canónica en unidades. Para unidades, crear un módulo hermano de `i18n_units.rs` y una prueba que recorra `rhex_core::categories()`.
3. Traducir las claves nuevas y las existentes. La prueba de cobertura del catálogo detecta las llamadas `tr`/`tf` sin entrada en inglés; al añadir otro idioma conviene generalizar esa comprobación a la nueva tabla. Las plantillas deben conservar el mismo número de `{}`; las pruebas de plantillas comprueban las más representativas.
4. Añadir pruebas de código (`<código>` ↔ `Language`), ida y vuelta de `ajustes.txt`, textos de error y de unidades; comprobar visualmente las pantallas principales, Configuración (General, Idioma y Teclado), Ayuda y el conversor a 455 px de ancho.
5. No hace falta tocar el motor ni los formatos de sesión/usuarios/teclados/columna. El código del idioma se persiste en `ajustes.txt`; no se crean archivos por idioma ni se leen `.lng` ajenos.

El catálogo actual no incorpora un motor de plurales ni de género: las pocas variantes se resuelven con claves explícitas (`1 línea` / `{} líneas`). Para idiomas con más formas gramaticales habrá que añadir una función de pluralización propia; el resto de la arquitectura no cambia.

## 4. Integración con la vista y los errores

- **Ventana principal:** títulos, botones, pistas, línea `info`, conjuntos, memoria, historial, prompter, menús y modales usan el idioma activo. El botón derecho de la botonera fija muestra `Llevar res.` en español y `Carry res.` en inglés; la pista correspondiente también cambia.
- **Ajustes:** las tres pestañas activas (General, Idioma y Teclado) y sus diálogos, estados de guardado y errores usan el idioma. Las pestañas de Publicación y Conexión siguen deshabilitadas por estar fuera de alcance.
- **Herramientas y ayuda:** las secciones de ayuda propias (atajos, unidades, columna, configuración, funciones y variables), Acerca de, gestores, unidades y columna se traducen. Las líneas largas de ayuda se parten en un ancho fijo de 400 px dentro de una zona desplazable; el panel de ayuda crece de 324 a 344 px y la nota inferior se ajusta en varias líneas. Así se evita el recorte que apareció al revisar las capturas inglesas.
- **Errores y avisos:** `UiError::from_eval` usa el idioma activo. Los errores de guardado y carga pasan por `StorageError::localized` y `localize_runtime`; los avisos de historial, desbordamiento y validación se crean con el idioma vigente. Los textos ya guardados en archivos no contienen mensajes de interfaz.
- **Bandeja:** el menú contextual nativo recibe `tr(lang, "Mostrar")` y `tr(lang, "Salir")`; en inglés muestra `Show`/`Exit`. El tooltip del icono sigue siendo `rHEXelon`, nombre de trabajo.

## 5. Pruebas y evidencia

Comandos ejecutados (todas las dependencias en caché, sin red):

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
cargo test --workspace --release --offline
cargo build -p rhex-app --offline
```

**186 pruebas verdes** (32 unitarias de app, 96 de integración de app, 41 de núcleo incluyendo 1 doctest y 17 de plataforma), 657/657 expresiones y 310/310 cadenas de unidades. Clippy estricto y formato limpios. Las pruebas nuevas de esta ficha son:

- **5 unitarias de catálogo** en `i18n.rs` (cobertura de claves usadas, códigos/nombres nativos, plantillas, categorías, prefijos dinámicos) y 1 en `i18n_units.rs` (169 etiquetas).
- **1 unitaria de plataforma** para las etiquetas UTF‑16 del menú de bandeja.
- **6 integraciones** en `crates/rhex-app/tests/localization.rs`: idioma por omisión y formato anterior, borrador/Guardar/Cancelar/OK y persistencia, errores y avisos, errores de archivo traducidos, invariancia de cálculos e instantánea, y unidades/ temperatura/ minuto de arco en ambos idiomas.
- **1 unitaria de núcleo** para `format_conversion_lines_with` (conversión intacta y etiquetas propias).

Las pruebas existentes del conversor se actualizaron porque `App::units_lines` refleja ahora el idioma visible: en español muestra `1 radián`, `100 Celsius [C]`, etc. Las regresiones del núcleo contra el oráculo no cambiaron y siguen usando las etiquetas canónicas inglesas.

### Capturas revisadas

Las capturas se tomaron con una utilidad temporal de estados sembrados, retirada al terminar; no se dejó ningún ejecutable ni ejemplo de demostración. La entrada sintética de CUA no llega a winit, por lo que las capturas prueban el dibujo y la disposición, no el clic físico del selector. El cambio de estado se cubre con `App::update` en las integraciones.

| Español | English |
|---|---|
| ![Ventana principal en español](capturas/ventana-principal-es.png) | ![Main window in English](capturas/ventana-principal-en.png) |
| ![Volumen en español](capturas/conversor-unidades-es-volumen.png) | ![Volume in English](capturas/conversor-unidades-en-volumen.png) |

Otras capturas revisadas: [configuración general en inglés](capturas/ajustes-generales-en.png), [ayuda de atajos en inglés](capturas/ayuda-atajos-en.png) y [ayuda de configuración en inglés](capturas/ayuda-ajustes-en.png). Se corrigieron durante la revisión el ancho de las listas de unidades y el recorte de párrafos/notas de la ayuda. No se observaron recortes en la ventana principal, el selector de idioma, Acerca de, el gestor de funciones ni la pestaña Teclado en inglés.

## 6. Límites y pendientes

- Solo se publican **español e inglés**. La infraestructura para más idiomas está probada con la estructura actual, pero no se ha añadido un tercer idioma ni un motor de plurales/género.
- La verificación visual es de estados sembrados; falta una prueba manual real del selector con ratón/teclado y del menú de bandeja en inglés. El estado y la persistencia están cubiertos automáticamente.
- Las traducciones son propias y no se contrastaron con los archivos de idioma del original (D‑002). Las etiquetas de unidades inglesas del núcleo siguen siendo las observadas; las españolas son nuevas.
- Queda pendiente el resto del acabado de distribución (P‑001: marca, licencia, icono e instalador) y los GAP finos de la auditoría del 22‑12‑2026, que no forman parte de este incremento.
