# Program settings — inspección por Computer Use (18-12-2026)

Ventana abierta manualmente por el usuario en su instancia original 6.07 (`D:\Portable\HEXelon MAX 6\hexelon.exe`). El agente recorrió las pestañas con Computer Use y las capturó; no modificó casillas, valores ni guardó ajustes. Se cerró con Cancel.

Evidencia propia en `reference/capturas-usuario/`: `ajustes-01-general.png`, `ajustes-02-language.png`, `ajustes-03-functions-publication.png`, `ajustes-04-keyboard-configuration.png`, `ajustes-05-internet-connection.png`.

La ventana se titula «Program settings» (591×403 px en la sesión). Botones en la parte inferior: OK, Save, Cancel, Help. Pestañas: General, Language, Functions publication, Keyboard configuration, Internet connetion (así, con la errata).

## General

Estado observado en esta instancia (no se afirma que sean los valores por defecto de una instalación nueva):

- Grupo **When program is closing**: casillas `remember angle`, `remember numeral system`, `remember formula`, `remember value of memory`, las cuatro desmarcadas.
- Casillas marcadas: `snap main window to screen border`, `start program with Windows`, `show hints`.
- Grupo **Tray icon**: marcadas `program icon in tray` y `program minimized into system tray`.
- Grupo **thousand separator in calculator result**: muestra un ejemplo grande azul `12`345`678` y un desplegable cuyo texto es «` - ASCII 96» (el separador es el carácter ASCII 96, acento grave/backtick). No se desplegaron las opciones.
- Los controles de casilla son dibujados por la aplicación: no aparecen como CheckBox en el árbol UIA, solo en captura; la ventana expone los cuatro botones y las pestañas.

Pendiente de comportamiento: efecto de marcar cada opción y reiniciar, diferencia OK/Save/Cancel, si las opciones de memoria se aplican a las tres calculadoras, valores y formatos admitidos por el desplegable de separador, y comportamiento en una instalación limpia.

## Language

- Etiqueta en negrita: `Language - requires program restart`.
- Desplegable mostrado: `English`.
- `Language file`: `D:\Portable\HEXelon MAX 6\lang\english.lng` (ruta de esta instancia portable).
- `Translator name`: `Jerzy Znamirowski`.
- No se cambió ni se desplegó el selector. La ayuda/documentación previa indica inglés, polaco y checo; no se verificó aquí la lista real del desplegable ni el cambio de idioma.

## Functions publication

- Texto informativo (con sus erratas): «This settings concern functions publication in Internet. Data of the field will be shown for all program users together a function. If field includes e-mail too, moderator will inform you after confirm publication.»
- Campo **Author's name/e-mail** con valor actual `unknown`.
- Esta pestaña corresponde a publicación en Internet, fuera del alcance inicial por D-004. Solo se documenta su presencia y texto; no se probó publicación.

## Keyboard configuration

- Instrucción: «For configure your own keyboard. Drag and drop an item from list to a button or between two buttons».
- Lista blanca con barra de desplazamiento a la izquierda; en el tramo visible: `-`, `!`, `%`, `)`, `*`, `/`, `^`, `+`, `<`, `<=`, `<>`, `=`, `>`, `>=`, `Abs`, `ACos`, `And`, `ASin`, `ATan`, `AverageA`, `Bin`, … (continúa).
- A la derecha, representación del teclado en cinco conjuntos numerados 1–5, con teclas (C, operadores, funciones trig, inversas, modo bin/oct/hex, etc.) y zona inferior desplazable/recortada.
- Botón **Default settings of all sets**.
- No se arrastró ningún elemento, no se pulsó el botón de restablecer y no se verificó persistencia de configuraciones de teclado.

## Internet connetion

- Grupo **Server proxy configuration**.
- Casilla `use proxy server` desmarcada.
- Campos `IP /host:` vacío y `port:` con `0`, ambos deshabilitados/grises en el estado observado.
- No se probó ningún cambio ni conexión; los extras online están fuera del alcance inicial (D-004).

## Alcance de lo verificado

Solo se acredita la estructura y el estado visual inicial descritos. Las pruebas funcionales de cada opción (guardar, reiniciar, recordar, cambio de idioma, edición de teclado) siguen pendientes. No se cambiaron ajustes ni archivos de configuración durante esta inspección; el diálogo se cerró con Cancel.

## Prueba funcional de Save y persistencia de ángulo (18-12-2026, Computer Use)

El usuario reabrió Program settings. Antes de tocar nada se respaldó `%APPDATA%\HEXelon\config\hexelon.ini` (750 bytes, SHA-256 `7BB7B0F1238531A5917A06EE4873F3190B4F50789CCE3114BD4B0340B67D9E52`). Contenía entre otros `Angle1=d`, `Memory1=0`, las tres calculadoras en grados y los campos de posición/ventanas; no contenía aún las claves de casillas de General.

1. Se marcó `remember angle` y se pulsó **Save**. El diálogo permaneció abierto; el archivo creció a 942 bytes y ganó las claves `AngleRemember=1`, `NumSysRemember=0`, `ExpressionRemember=0`, `MemoryRemember=0`, `WinSnap=1`, `ThousandSeparator=96`, `ProxyUse=0`, `ProxyServer=`, `ProxyPort=0`, `TrayActive=1`, `MinimizeToTray=1`, `ShowHints=1`. Es decir, Save persiste sin cerrar y escribe tanto las casillas como los valores observados de los demás controles.
2. Se desmarcó `show hints` y se pulsó otra vez Save: `ShowHints=0` quedó escrito. Tras **OK** el diálogo se ocultó. La ayudas/línea `info` de la calculadora principal siguieron visibles; después de reiniciar también seguían visibles. Por tanto ShowHints=0 no oculta esas líneas informativas; el efecto concreto de la opción no se determinó en esta prueba.
3. Se pulsó el botón `rad` de la calculadora principal: quedó resaltado en amarillo (`reference/capturas-usuario/ajustes-07-radianes-antes-de-cerrar.png`). Se cerró la ventana principal; el proceso terminó y el archivo quedó con `Angle1=r`, `AngleRemember=1`, `ShowHints=0`.
4. Se relanzó la calculadora con Computer Use. Al abrir volvió a mostrar **rad resaltado en amarillo** (`reference/capturas-usuario/ajustes-08-tras-reinicio-angle-remember.png`). Queda verificado que con remember angle activado la calculadora recuerda el modo angular entre ejecuciones; no se probó si con la casilla desmarcada vuelve a grados en una instalación limpia.
5. Se cerró de nuevo, se restauró el archivo de respaldo y se comprobó el mismo SHA-256 `7BB7B0F1…67D9E52`, 750 bytes, `Angle1=d`, sin `AngleRemember`/`ShowHints`. Se relanzó la calculadora: apareció de nuevo con `deg` resaltado y las ayudas visibles. La copia temporal y restos temporales propios se eliminaron.

La prueba se hizo en la instancia real del usuario porque él mismo abrió las ventanas y dio paso; el estado se restauró y se verificó por hash. No se probó Guardar con OK solo, ni NumSys/Expression/MemoryRemember, ni el resto de casillas o selector de separador/idioma.

## segunda prueba funcional: remember numeral system, formula y memory (18-12-2026)

El usuario reabrió Program settings. Se respaldó de nuevo `hexelon.ini` (750 bytes, SHA-256 `7BB7B0F1…67D9E52`; el respaldo se guardó en `reference/.settings-backup.ini` y se borró al restaurar). Se marcaron `remember numeral system`, `remember formula` y `remember value of memory`, dejando `remember angle` desmarcada. Save escribió `NumSysRemember=1`, `ExpressionRemember=1`, `MemoryRemember=1`, `AngleRemember=0`.

Antes de cerrar, en la calculadora principal se introdujo `1+2` (mostró `3`), se pulsó M+ (memoria visible `3`) y se pulsó `hex` en la barra superior: el resultado pasó a `hex: 03`, la pastilla `hex` quedó amarilla y la memoria siguió mostrando `3` (decimal en ese campo). Al cerrar y revisar el archivo: `NumSys1=hex`, `Memory1=3`, `ExpressionRemember=1`, pero `expression1.txt` contenía solo CRLF. Al relanzar, `hex` seguía activo y la memoria mostraba `3`, pero la fórmula no apareció. Es decir, en esa primera vuelta la fórmula no se persistió.

Segunda vuelta con las mismas opciones activas: se escribió `4+5` y se confirmó con Enter; la pantalla mostró `hex: 09`. Con la aplicación aún abierta, `config/expression1.txt` ya contenía los bytes `34 2B 35 0D 0A` (`4+5\r\n`). Se cerró, los ajustes seguían `NumSys1=hex`, `Memory1=3`, `ExpressionRemember=1`, y al relanzar aparecieron a la vez: **`4+5` en la expresión, resultado `hex: 09` y memoria `3`**. `expression2.txt` y `expression3.txt` permanecieron vacíos (CRLF). Por tanto:

- remember numeral system: verificado entre reinicios (volvió en hex).
- remember value of memory: verificado entre reinicios (3 reapareció en la primera calculadora).
- remember formula: `4+5` reapareció escrito al reiniciar. Primer intento con `1+2` no quedó guardado; observado que pulsar Enter tras introducir `4+5` sí escribió `expression1.txt`; aún no se aísla si la causa fue Enter, el momento de escritura o haber escrito tras configurar la opción, y falta probar las calculadoras 2/3.

Evidencia: `reference/capturas-usuario/ajustes-09-general-segunda-prueba.png` (casillas marcadas y guardadas), `ajustes-10-estado-antes-reinicio.png` (1+2, hex03, memoria3), `ajustes-11-tras-reinicio-numsys-formula-memory.png` (solo hex y memoria3 sobreviven) y `ajustes-12-formula-restaurada.png` (4+5, hex09 y memoria3 tras segunda vuelta).

Restauración: se cerró, se copió de nuevo el respaldo a `hexelon.ini`, se comprobó SHA-256 exacto `7BB7B0F1238531A5917A06EE4873F3190B4F50789CCE3114BD4B0340B67D9E52` (750 bytes, `Angle1=d`, `NumSys1=dec`, `Memory1=0`, sin claves Remember), se vaciaron `expression1.txt`–`expression3.txt` a CRLF y se borró el respaldo. Al relanzar mediante Computer Use se vio `dec` amarillo, `deg` activo, memoria0 y expresión vacía con aviso de falta de fórmula. `keyboard.ini` no se tocó manualmente (su fecha cambió al iniciar la aplicación).

## Prueba funcional de cambio de idioma (18-12-2026)

Con un respaldo nuevo del `hexelon.ini` original y Computer Use, se abrió Language y se enfocó el desplegable. Con el foco en el selector, `Alt+Abajo` cambió la elección de `English` a `Polski`; la etiqueta «Language file» pasó a `D:\Portable\HEXelon MAX 6\lang\polski.lng`. No se consiguió enumerar aquí la lista completa de opciones del desplegable (los archivos instalados incluyen también `czech.lng`).

Save permaneció abierto y escribió `LangFile=polski.lng` (y las cuatro claves Remember=0). Al pulsar OK apareció el modal **Message**: «New language requires program restart. Please wait - HEXelon will be restart now.», con botón Aceptar (texto del sistema en español) y cerrar. Captura `reference/capturas-usuario/ajustes-13-aviso-reinicio-idioma.png`.

Al pulsar Aceptar, la aplicación se reinició sola y mostró la interfaz en polaco (`reference/capturas-usuario/ajustes-14-interfaz-polski.png`): menús `Plik`, `Edycja`, `Narzędzia`, `Opcje`, `Pomoc`, `WWW`; botones `Funkcje`, `Zmienne`, `Dziel`, `Reszta`, `Wstaw wynik`; estado `deg`/`rad`/`sgrad` y aviso de fórmula. Algunos caracteres de acentos se veían dañados en la captura, compatibles con la codificación del archivo de idioma. El cambio es efectivo tras el reinicio automático, sin reabrir manualmente el ejecutable.

Después se cerró la instancia polaca, se restauró el respaldo original y se verificó de nuevo hash `7BB7B0F1…67D9E52`, 750 bytes, sin `LangFile`. Al relanzar con Computer Use volvió la interfaz en inglés. El respaldo temporal se eliminó. No se probó checo ni el cambio a otro idioma desde la interfaz polaca.

## Keyboard configuration: intento de personalización (18-12-2026)

El usuario abrió Program settings en la pestaña Keyboard configuration, que mostraba el conjunto 1 seleccionado. Antes se respaldaron `hexelon.ini` (SHA-256 `7BB7B0F1238531A5917A06EE4873F3190B4F50789CCE3114BD4B0340B67D9E52`) y `config/keyboard.ini` (1065 bytes, SHA-256 `AD8E20676CB06FA7A86B8B520C275BE829ECFA448C31F99F4C9401D3818B2DD1`). Captura inicial: `reference/capturas-usuario/ajustes-15-keyboard-antes.png`.

- Estructura observada de `keyboard.ini`: secciones `[ButtonDef1]` a `[ButtonDef5]`, cada una con `B1=…` a `B24=…`. Los conjuntos 1–3 contienen códigos como `a23`, `a35`, etc.; los conjuntos 4 y 5 contienen `?0` en las 24 posiciones. No se descifró la correspondencia código↔elemento.
- Se intentó arrastrar `Abs` desde la lista al botón `Exp` del conjunto 1: primero con `drag`, luego con ratón mantenido y 12 movimientos intermedios. Computer Use informó `dispatched: true` y ruta `window-message`, y `Abs` quedó seleccionado en azul en la lista, pero el botón de vista previa siguió mostrando `Exp`; no apareció diálogo ni cambio. Por tanto la entrada sintética por mensajes de ventana no completó el arrastre tipo VCL/OLE. No se verificó la inserción ni el arrastre «entre dos botones».
- Se pulsó el botón `Default settings of all sets`: permaneció enfocado, sin modal ni cambio visible. Después se pulsó Save (siguió abierto); `keyboard.ini` tuvo hash idéntico al respaldo, por lo que o ya estaba en los valores por defecto o el restablecimiento no produjo diferencia observable.
- Cancel cerró el diálogo. Se cerró la calculadora y se restauraron ambos respaldos: `hexelon.ini` SHA-256 `7BB7B0F1238531A5917A06EE4873F3190B4F50789CCE3114BD4B0340B67D9E52`, `keyboard.ini` SHA-256 `AD8E20676CB06FA7A86B8B520C275BE829ECFA448C31F99F4C9401D3818B2DD1`. Se eliminaron los respaldos y la vista ampliada temporal. Se relanzó la calculadora y quedó abierta en inglés.

**Pendiente para el usuario:** hacer manualmente un arrastre real (por ejemplo `Abs` sobre `Exp`), pulsar Save/OK y decir si cambia el botón y si al pulsarlo en la calculadora se comporta como Abs. Con eso se puede completar la verificación sin depender del arrastre sintético.

### Verificación manual del usuario (misma fecha)

El usuario realizó el arrastre real y comunicó que **funciona: al pulsar Save el botón de la interfaz de la calculadora cambia al nuevo elemento arrastrado**. Esta es evidencia manual del usuario, no una acción ejecutada por Computer Use. Comprobación pasiva posterior del archivo: `keyboard.ini` pasó de SHA-256 `AD8E20676CB06FA7A86B8B520C275BE829ECFA448C31F99F4C9401D3818B2DD1` a `6904D12A9C9149F94110AD648938D2640B611DDA67003C66FB1AC11BE409671F`, mismo tamaño 1065. En el tramo leído, `[ButtonDef1]` cambió `B16=a48` a `B16=a39`; el resto de esa sección se mantuvo igual. Queda así verificada la personalización de una tecla mediante arrastre manual y su reflejo en la UI tras Save. El cambio manual del usuario se dejó persistido; no se revirtió. No se probaron los códigos del resto de elementos, arrastrar entre dos botones, los conjuntos 4/5 ni la persistencia tras reiniciar esta personalización concreta.

### Corrección y conjuntos 2–5 (19-12-2026)

En una consulta aislada posterior se obtuvieron los diseños de los conjuntos 2 y 3 colocando su `ButtonDefN` como `ButtonDef1` en el perfil desechable, y se comprobó que los conjuntos 4 y 5 (`?0` en las 24 posiciones) se dibujan como teclas vacías deshabilitadas con la C fija. Las tablas completas están en `docs/fase2/ventana-principal.md`.

La correspondencia posición↔código muestra: `a47=Abs`, `a48=Exp`, **`a39=ACos`**, `a27=AverageA`, `a32=N^x`, `a44=√x`, `a52=Bin`. Por tanto, la frase anterior «probablemente el botón que era Exp» al cambiar B16 de `a48` a `a39` no puede significar que el código nuevo sea Abs: el código `a39` corresponde a ACos. El archivo real actual tiene `a39` tanto en B11 como en B16. Se corrige la atribución; qué etiqueta mostró exactamente la UI durante aquella prueba manual no se pudo reconstruir y no se usa ese perfil personalizado como diseño por omisión. Las capturas del oráculo para los conjuntos 2–5 están en `docs/fase2/capturas-oraculo/`; la cuenta, regla, perfiles y credenciales temporales se eliminaron y la configuración real conserva sus hashes.
