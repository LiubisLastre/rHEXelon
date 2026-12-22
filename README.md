# rHEXelon 1.0.0

**La calculadora científica de escritorio inspirada en HEXelon MAX, reescrita desde cero en Rust.**

**Autor:** Liubis Lastre · **Licencia:** MIT · **Plataforma:** Windows x64 · **Versión:** 1.0.0

[Español](#espanol) · [English](#english)

<a id="espanol"></a>
## Español

### Una nueva etapa para una calculadora clásica

**rHEXelon** es una reescritura independiente de la calculadora científica de escritorio HEXelon MAX. Conserva la esencia que hizo útil al original —sus tres calculadoras, su lenguaje de expresiones, su conversor de unidades y su forma de trabajar— y la lleva a una aplicación nativa moderna escrita en **Rust**.

Esta es la **primera versión estable (1.0.0)**: una calculadora completa, en español e inglés, pensada para usarse a diario y para seguir creciendo en versiones posteriores.

> **Independencia y reconocimiento.** rHEXelon es una obra nueva e independiente, inspirada en HEXelon MAX, creado por Jerzy Znamirowski. No tiene relación directa, afiliación ni respaldo del autor original. No contiene código, iconos, textos de ayuda ni archivos de idioma de HEXelon MAX. Las referencias al original se hacen únicamente para reconocer su inspiración y explicar la procedencia de la idea.

### Novedades y mejoras de rHEXelon 1.0

- **Reescritura completa en Rust.** Código y recursos propios, con una base moderna y segura sobre la que seguir mejorando la aplicación.
- **Instalador para Windows.** Instalación guiada por usuario, sin permisos de administrador, con accesos directos y desinstalación desde Aplicaciones instaladas. También se ofrece la versión portable.
- **Interfaz renovada, clara y cómoda.** Tarjetas, tipografía nítida, iconos vectoriales propios, menús legibles y un marco de trabajo continuo pensado para que lo importante —la expresión y el resultado— destaque.
- **Modo oscuro completo.** Un tema oscuro cuidado, con contraste comprobado, que se aplica a todas las ventanas y se recuerda entre sesiones.
- **Español e inglés.** Toda la interfaz, las ayudas, las unidades y los avisos están disponibles en los dos idiomas. El español es el idioma inicial.
- **Ventanas independientes.** Conversor de unidades, columna de números, historial, configuración y gestores de funciones y variables son ventanas nativas propias: puedes tenerlas abiertas a la vez sin bloquear la calculadora.
- **Editor inteligente.** La zona de escritura crece y se adapta al contenido, con hasta siete líneas visibles, desplazamiento cuando hace falta y una opción de escala automática para expresiones largas.
- **Menús y controles repensados.** Navegación con teclado y ratón, atajos visibles, iconos propios, casillas y conmutadores coherentes en toda la aplicación.
- **Más formas de personalizar el escritorio.** Tema claro u oscuro, tamaño del editor, pistas al pasar el ratón, separador de miles, ángulos y bases por calculadora, cinco conjuntos de teclado y disposición de ventanas.
- **Integración cuidada con Windows.** Icono propio de aplicación, bandeja del sistema, minimizar a la bandeja, «Siempre encima», inicio con Windows, ajuste a los bordes de la pantalla, instancia única y arranque centrado.
- **Estabilidad y cuidado de los datos.** Guardado automático de la sesión, recuperación de archivos ilegibles mediante copias de seguridad y límites seguros para que la aplicación responda sin sorpresas.

### Lo que puedes hacer con rHEXelon

#### Calculadora científica completa

- **41 funciones**, **8 constantes** y los operadores matemáticos, lógicos, de bits y de combinatoria del original.
- Trigonometría en **grados, radianes y gradianes**, logaritmos, raíces, potencias, factorial, porcentaje, combinaciones, lógica y operaciones de bits.
- **Tres calculadoras independientes** en la misma ventana: cada una conserva su expresión, resultado, ángulo, base y formato.
- Resultados con hasta **15 cifras significativas**, decimales fijos de **0 a 6**, y presentación en **binario, octal, decimal o hexadecimal**.
- **Agrupador de miles** con diez separadores posibles y un ejemplo en vivo en la configuración.
- Aritmética de **80 bits (Extended)** para reproducir con fidelidad el comportamiento numérico del original.
- Avisos claros en la propia ventana ante errores de sintaxis, dominio, división por cero o desbordamiento.

#### Escritura, edición y memoria

- Edición de expresiones con selección, portapapeles, **deshacer y rehacer**.
- **Prompter** de funciones y constantes: pulsa **Espacio** para abrir la lista, escribe para filtrar y pulsa Enter para completar.
- **Historial** de expresiones y resultados; añade la expresión actual con Ctrl+Insert o recupérala desde el historial.
- **Memoria** con M+, M−, MR y MC, con aviso si una operación desborda.
- **Llevar el resultado** a la expresión con Ctrl+Enter o desde el botón correspondiente.
- Corrección de la grafía de nombres conocidos con `abc→Abc` o Ctrl+I.
- Deshacer y rehacer también tienen en cuenta los saltos de línea del editor.
- Borrar con **C** elimina toda la expresión o solo la parte seleccionada.

#### Funciones y variables propias

- Crea, edita y borra tus propias **funciones** (con parámetros, fórmula, autor y descripción) y **variables** de usuario.
- Se guardan en un archivo propio y se restauran al abrir la aplicación; puedes tener hasta **1 000 funciones y 1 000 variables**.
- Se insertan en la expresión desde sus gestores o desde el prompter.
- Cualquier cambio en una definición actualiza las tres calculadoras al instante.

#### Conversor de unidades

- **14 categorías** y **169 unidades** de uso común.
- Conversión en ambos sentidos, con magnitud editable y **temperatura** tratada correctamente como conversión afín.
- Catálogo de idioma español e inglés, con la misma precisión en ambos.

#### Columna de números

- Herramienta de **acumulación por filas** para sumar, restar, multiplicar o dividir paso a paso.
- Operador por omisión configurable, ángulo independiente y hasta **10 000 filas**.
- Valores mostrados con ocho cifras significativas, filas deshabilitadas con `;`, errores en rojo sin interrumpir el trabajo.
- Insertar, eliminar, editar y limpiar filas; edición con F2.
- Las filas confirmadas, el operador y el ángulo se **guardan y restauran** al volver a abrir la herramienta.

#### Personalización

- **Configuración → General:** recuerda ángulo, sistema numérico, expresión y memoria; ajuste a los bordes; inicio con Windows; icono y minimizado a la bandeja; pistas al pasar el ratón; separador de miles; modo oscuro.
- **Configuración → Teclado:** cinco conjuntos de teclas configurables, con **56 acciones integradas**, arrastrar y soltar, intercambio de posiciones, vaciar o restablecer. Los conjuntos 4 y 5 empiezan vacíos para que los diseñes a tu manera.
- **Configuración → Idioma:** español o inglés, aplicado al guardar y recordado entre sesiones.
- **Siempre encima** con Ctrl+T o desde Opciones.
- Puedes elegir qué datos recordar entre sesiones: ángulo, sistema numérico, expresión y memoria. La sesión y las herramientas se guardan automáticamente.

#### Ventanas, menús y atajos

- **Ventanas nativas independientes** para las herramientas, el historial, la configuración y los gestores de funciones y variables.
- Menús **Archivo, Edición, Herramientas, Opciones y Ayuda** con iconos, atajos visibles y navegación completa con teclado.
- **Escape** cierra la capa superior (menú, ayuda, aviso…); en las ventanas secundarias cierra la ventana. Si no hay capas, minimiza la calculadora.
- Ayuda de atajos integrada con **F1** y ayuda contextual en las herramientas.

| Acción | Atajo |
|---|---|
| Abrir o cerrar la ayuda | F1 |
| Funciones y constantes / Variables | F2 / F3 |
| Conversor de unidades | F8 |
| Decimales: automático → 0 → … → 6 | F9 |
| Elegir conjunto de teclado | Ctrl+1…5 |
| Calculadora siguiente / anterior | Ctrl+Tab / Shift+Ctrl+Tab |
| Siguiente sistema numérico / ángulo | Ctrl+Q / Ctrl+W |
| Deshacer / rehacer | Ctrl+Z / Ctrl+Y (también Ctrl+Shift+Z) |
| Historial / añadir al historial | Ctrl+H / Ctrl+Insert |
| Llevar el resultado a la expresión | Ctrl+Enter |
| Borrar la expresión o la selección | Ctrl+Del o botón C |
| Abrir el prompter en la expresión | Espacio |
| Insertar 000 | Ctrl+0 |
| Agrupador de miles | Ctrl+~ |
| Siempre encima | Ctrl+T |
| Corregir la grafía de los nombres | Ctrl+I |

### Estabilidad, fidelidad y privacidad

- **Calidad comprobada:** la versión 1.0.0 supera **244 pruebas automáticas** en compilación de desarrollo y de producción, además de **657 casos de expresiones** y **310 conversiones de unidades** contrastados con el comportamiento del original. Incluye pruebas de la lógica de la interfaz, del almacenamiento, de los atajos y de la integración con Windows.
- **Fidelidad:** se conserva el modelo numérico de 80 bits, las funciones, constantes, formatos y flujos del original, con límites y errores equivalentes en los casos comprobados.
- **Tus datos, en tu equipo:** rHEXelon funciona **sin conexión**, no incluye telemetría ni servicios online y no lee ni modifica la configuración de HEXelon MAX. Sus propios datos (sesión, funciones y variables, ajustes, teclados y columna) se guardan en `%APPDATA%\rhex-app`; si esa carpeta no se puede escribir, se usa automáticamente otra ubicación local.
- **Protección frente a archivos dañados:** si un archivo de datos no se puede leer, la aplicación avisa y guarda una copia aparte antes de continuar, en lugar de perder la información silenciosamente.
- **Sin sorpresas:** los errores se explican en el idioma activo y las operaciones con resultados fuera de rango o con expresiones demasiado complejas se avisan sin cerrar la aplicación.

### Descarga e instalación

Hay dos formas de usar rHEXelon 1.0.0:

**Instalador (recomendado)**

1. Descarga **`rHEXelon-1.0.0-setup.exe`** desde la sección [Releases](https://github.com/LiubisLastre/rHEXelon/releases/latest).
2. Ejecútalo y pulsa **Instalar**. Se instala para tu usuario en `%LOCALAPPDATA%\Programs\rHEXelon`, **sin permisos de administrador**, con accesos directos en el menú Inicio y en el escritorio.
3. Al terminar puedes iniciar rHEXelon, desinstalarlo desde **Configuración → Aplicaciones → Aplicaciones instaladas**, o desde el acceso directo **Desinstalar rHEXelon**. La desinstalación permite conservar tus datos o borrarlos.

**Versión portable**

1. Descarga **`rHEXelon-1.0.0-windows-x64.zip`**.
2. Descomprímelo donde quieras y ejecuta **`rHEXelon.exe`**. No requiere instalación ni permisos de administrador.

Con cualquiera de las dos opciones:

3. Escribe una expresión y pulsa Enter. Para empezar a explorar, pulsa **F1** y consulta los atajos, o **Espacio** para abrir el buscador de funciones.
4. Puedes cambiar el idioma, el tema y el resto de preferencias en **Opciones → Configuración**.

La versión portable puedes moverla de carpeta o llevarla en una unidad extraíble; para retirarla, borra el ejecutable. Ambas opciones guardan tus datos en `%APPDATA%\rhex-app`; desinstalar la aplicación no los borra salvo que elijas hacerlo.

### Notas de esta versión

- Sistema previsto: **Windows de 64 bits**.
- El ejecutable y el instalador **no están firmados digitalmente**; es posible que Windows SmartScreen muestre un aviso la primera vez.
- Esta versión es completamente **local y sin conexión**. Quedan fuera de su alcance el conversor de divisas, la publicación o descarga de funciones, la comprobación de versiones, las páginas del autor y otras funciones que dependían de servidores ya desaparecidos.
- Chart 2D no se incluye: no era accesible en el menú de la versión 6.07 tomada como referencia.
- Algunas interacciones avanzadas con ratón y teclado físicos y ciertas configuraciones de varios monitores o DPI quedan pendientes de revisión manual; están anotadas para futuras versiones.
- No se importan los archivos de configuración, teclados, funciones o variables de HEXelon MAX. rHEXelon usa un formato propio.

### Próximas versiones

Estas son las mejoras que ya están anotadas para futuras versiones; no forman parte de la 1.0.0:

- **Ayuda más completa:** descripción de cada función, ayuda bajo el cursor mientras se escribe y una ficha ampliada por función con el botón «Más información».
- **Más atajos de teclado:** comportamiento de Ctrl+clic sobre los botones de función, pendiente de validar frente al original.
- **Afinado de casos límite:** edición y portapapeles avanzados, redondeo de precisión en valores extremos y más comprobaciones del conversor de unidades.
- **Accesibilidad:** navegación completa por teclado de todos los controles, lectores de pantalla y escalado de texto.
- **Firma de código:** firmar el ejecutable y el instalador para evitar avisos del sistema.
- **Rendimiento y verificación:** optimización del editor en expresiones largas y revisión manual en más configuraciones de pantalla, DPI y escritorios.

### Autoría, licencia y créditos

**Autor y titular de esta reescritura:** Liubis Lastre.

El código de rHEXelon y sus recursos gráficos propios se distribuyen bajo la **licencia MIT**. Consulta el archivo [LICENSE](LICENSE). Los componentes de terceros usados por la aplicación se listan en [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

**Inspiración y reconocimiento:** HEXelon MAX fue creado por **Jerzy Znamirowski**. rHEXelon nace como homenaje y alternativa moderna a esa calculadora, sin relación directa con HEXelon MAX ni con su autor. HEXelon MAX y sus recursos pertenecen a su autor; este proyecto no los incluye ni los redistribuye.

---

<a id="english"></a>
## English

### A new chapter for a classic calculator

**rHEXelon** is an independent rewrite of the HEXelon MAX desktop scientific calculator. It keeps what made the original useful —its three calculators, its expression language, its unit converter and the way it works— and brings it to a modern native application written in **Rust**.

This is the **first stable release (1.0.0)**: a complete calculator in Spanish and English, built for everyday use and ready to grow in future versions.

> **Independence and acknowledgement.** rHEXelon is a new, independent work inspired by HEXelon MAX, created by Jerzy Znamirowski. It is not directly related to, affiliated with, or endorsed by the original author. It contains no code, icons, help text or language files from HEXelon MAX. References to the original are solely meant to acknowledge its inspiration and explain where the idea comes from.

### What is new and improved in rHEXelon 1.0

- **A complete rewrite in Rust.** Own code and own graphic assets, with a modern and safe foundation for future improvements.
- **Windows installer.** A guided per-user installation with no administrator rights, shortcuts and uninstall from Installed apps. A portable version is also available.
- **A fresh, clear and comfortable interface.** Cards, crisp typography, original vector icons, readable menus and a continuous work area designed to keep the expression and the result in focus.
- **Full dark mode.** A carefully designed dark theme with verified contrast, applied to every window and remembered between sessions.
- **Spanish and English.** The entire interface, help, units and notices are available in both languages. Spanish is the initial language.
- **Independent windows.** Unit converter, column of numbers, history, settings and the function and variable managers are native windows of their own: you can keep them open at the same time without blocking the calculator.
- **A smart editor.** The writing area grows and adapts to the content, with up to seven visible lines, scrolling when needed and an automatic text-scaling option for long expressions.
- **Rethought menus and controls.** Keyboard and mouse navigation, visible shortcuts, original icons and consistent checkboxes and switches throughout the application.
- **More ways to make it yours.** Light or dark theme, editor height, hover hints, thousands separator, angle and base per calculator, five keyboard sets and window behaviour.
- **Thoughtful Windows integration.** Own application icon, system tray, minimize to tray, always on top, start with Windows, snap to screen edges, single instance and centred startup.
- **Stability and data care.** Automatic session saving, recovery of unreadable files through backup copies and safe limits so the application always responds cleanly.

### What you can do with rHEXelon

#### A complete scientific calculator

- **41 functions**, **8 constants** and the mathematical, logical, bit and combinatorics operators of the original.
- Trigonometry in **degrees, radians and gradians**, logarithms, roots, powers, factorial, percentages, combinations, logic and bit operations.
- **Three independent calculators** in the same window; each one keeps its own expression, result, angle, base and format.
- Results with up to **15 significant digits**, fixed decimal places from **0 to 6**, and output in **binary, octal, decimal or hexadecimal**.
- **Digit grouping** with ten possible separators and a live example in settings.
- **80-bit (Extended) arithmetic** to faithfully reproduce the original's numerical behaviour.
- Clear, inline messages for syntax, domain, division-by-zero and overflow errors.

#### Writing, editing and memory

- Expression editing with selection, clipboard, **undo and redo**.
- **Prompter** for functions and constants: press **Space** to open the list, type to filter and press Enter to complete.
- **History** of expressions and results; add the current expression with Ctrl+Insert or restore one from the history.
- **Memory** with M+, M−, MR and MC, with a notice if an operation overflows.
- **Carry the result** back into the expression with Ctrl+Enter or the button of the same name.
- Spelling correction for known names with `abc→Abc` or Ctrl+I.
- Undo and redo also track the editor's line breaks.
- The **C** button clears the whole expression or only the selected part.

#### Your own functions and variables

- Create, edit and delete your own **functions** (with parameters, formula, author and description) and **variables**.
- They are stored in their own file and restored when the application opens; you can keep up to **1,000 functions and 1,000 variables**.
- Insert them into the expression from their managers or from the prompter.
- Any change to a definition updates all three calculators immediately.

#### Unit converter

- **14 categories** and **169 units** for everyday conversions.
- Two-way conversion with an editable amount and **temperature** handled correctly as an affine conversion.
- Spanish and English catalogues with the same precision in both languages.

#### Column of numbers

- A row-by-row **accumulator** tool for adding, subtracting, multiplying or dividing step by step.
- Configurable default operator, independent angle and up to **10,000 rows**.
- Values shown to eight significant digits, rows disabled with `;`, errors in red without interrupting your work.
- Insert, delete, edit and clear rows; edit with F2.
- Confirmed rows, the default operator and the angle are **saved and restored** when you reopen the tool.

#### Personalisation

- **Settings → General:** remember angle, numeral system, expression and memory; snap to screen edges; start with Windows; tray icon and minimize to tray; hover hints; thousands separator; dark mode.
- **Settings → Keyboard:** five configurable key sets with **56 built-in actions**, drag and drop, position swapping, clear or reset. Sets 4 and 5 start empty so you can design them your way.
- **Settings → Language:** Spanish or English, applied on save and remembered between sessions.
- **Always on top** with Ctrl+T or from the Options menu.
- You can choose which data to remember between sessions: angle, numeral system, expression and memory. Your session and tools are saved automatically.

#### Windows, menus and shortcuts

- **Independent native windows** for the tools, history, settings and the function and variable managers.
- **File, Edit, Tools, Options and Help** menus with icons, visible shortcuts and full keyboard navigation.
- **Escape** closes the topmost layer (menu, help, notice…); in secondary windows it closes the window. With no layers open, it minimizes the calculator.
- Built-in shortcut reference with **F1**, plus contextual help inside the tools.

| Action | Shortcut |
|---|---|
| Open or close help | F1 |
| Functions and constants / Variables | F2 / F3 |
| Unit converter | F8 |
| Decimal places: automatic → 0 → … → 6 | F9 |
| Select keyboard set | Ctrl+1…5 |
| Next / previous calculator | Ctrl+Tab / Shift+Ctrl+Tab |
| Next numeral system / angle | Ctrl+Q / Ctrl+W |
| Undo / redo | Ctrl+Z / Ctrl+Y (also Ctrl+Shift+Z) |
| History / add to history | Ctrl+H / Ctrl+Insert |
| Carry the result into the expression | Ctrl+Enter |
| Clear the expression or selection | Ctrl+Del or the C button |
| Open the prompter in the expression | Space |
| Insert 000 | Ctrl+0 |
| Digit grouping | Ctrl+~ |
| Always on top | Ctrl+T |
| Fix the spelling of names | Ctrl+I |

### Stability, fidelity and privacy

- **Proven quality:** version 1.0.0 passes **244 automated tests** in both development and production builds, plus **657 expression cases** and **310 unit conversions** checked against the original's behaviour. Tests cover the interface logic, storage, shortcuts and Windows integration.
- **Fidelity:** the 80-bit numeric model, functions, constants, formats and workflows of the original are preserved, with matching limits and errors in the tested cases.
- **Your data stays with you:** rHEXelon works **offline**, includes no telemetry or online services, and never reads or modifies HEXelon MAX's configuration. Its own data (session, functions and variables, settings, keyboards and column) is stored in `%APPDATA%\rhex-app`; if that folder is not writable, another local location is chosen automatically.
- **Protection against damaged files:** if a data file cannot be read, the application warns you and keeps a separate backup before continuing, instead of silently losing information.
- **No surprises:** errors are explained in the active language, and out-of-range results or overly complex expressions are reported without closing the application.

### Download and installation

There are two ways to use rHEXelon 1.0.0:

**Installer (recommended)**

1. Download **`rHEXelon-1.0.0-setup.exe`** from the [Releases](https://github.com/LiubisLastre/rHEXelon/releases/latest) section.
2. Run it and click **Install**. It installs for your user in `%LOCALAPPDATA%\Programs\rHEXelon`, **without administrator rights**, and creates shortcuts in the Start menu and on the desktop.
3. Afterwards you can launch rHEXelon or uninstall it from **Settings → Apps → Installed apps**, or from the **Uninstall rHEXelon** shortcut. Uninstall lets you keep or delete your data.

**Portable version**

1. Download **`rHEXelon-1.0.0-windows-x64.zip`**.
2. Extract it anywhere and run **`rHEXelon.exe`**. No installation or administrator rights are required.

With either option:

3. Type an expression and press Enter. To start exploring, press **F1** for the shortcuts or **Space** to open the function finder.
4. You can change the language, theme and other preferences in **Options → Settings**.

The portable version can be moved between folders or kept on a removable drive; to remove it, delete the executable. Both options keep your data in `%APPDATA%\rhex-app`; uninstalling the application does not delete it unless you choose to.

### Notes about this release

- Intended system: **64-bit Windows**.
- The executable and the installer are **not digitally signed**, so Windows SmartScreen may show a warning the first time you run them.
- This release is fully **local and offline**. The currency converter, publishing or downloading functions, version checks, the author's pages and other features that depended on servers that no longer exist are out of scope.
- Chart 2D is not included: it was not reachable from the menu in version 6.07 used as the reference.
- Some advanced mouse and keyboard interactions, and certain multi-monitor or DPI setups, are still pending manual review and are listed for future versions.
- Configuration, keyboard, function and variable files from HEXelon MAX are not imported. rHEXelon uses its own format.

### What comes next

These improvements are already noted for future versions; they are not part of 1.0.0:

- **Richer help:** a description for every function, in-editor help under the cursor and an expanded per-function sheet with a «More info» button.
- **More keyboard shortcuts:** Ctrl+click behaviour on function buttons, still to be validated against the original.
- **Edge-case refinement:** advanced editing and clipboard cases, precision rounding at extreme values and more unit-converter checks.
- **Accessibility:** full keyboard navigation for every control, screen-reader support and text scaling.
- **Code signing:** sign the executable and the installer to avoid system warnings.
- **Performance and verification:** faster editing of long expressions and manual review on more screen, DPI and desktop configurations.

### Authorship, licence and credits

**Author and copyright holder of this rewrite:** Liubis Lastre.

The rHEXelon source code and its original graphic assets are released under the **MIT License**. See the [LICENSE](LICENSE) file. Third-party components used by the application are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

**Inspiration and acknowledgement:** HEXelon MAX was created by **Jerzy Znamirowski**. rHEXelon is a tribute and a modern alternative to that calculator, with no direct relationship to HEXelon MAX or its author. HEXelon MAX and its assets belong to its author; this project neither includes nor redistributes them.
