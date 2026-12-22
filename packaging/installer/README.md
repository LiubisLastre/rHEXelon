# Instalador de rHEXelon 1.0.0

`rHEXelon-1.0.0-setup.exe` es un autoextraíble creado con **IExpress** (incluido en Windows). Al ejecutarse extrae el instalador en una carpeta temporal y abre un asistente WinForms en español o inglés, según el idioma de la interfaz de Windows.

## Qué hace

- Instala **para el usuario actual** en `%LOCALAPPDATA%\Programs\rHEXelon` por omisión; no pide permisos de administrador. El asistente permite cambiar la carpeta.
- Copia `rHEXelon.exe`, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md` y `uninstall.ps1`.
- Crea un acceso directo en el menú Inicio y, si está marcada la casilla, otro en el escritorio.
- Registra la entrada de desinstalación en `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\rHEXelon`.
- El desinstalador se abre desde **Configuración → Aplicaciones → Aplicaciones instaladas** o desde el acceso directo **Desinstalar rHEXelon**. Pregunta si conservar o borrar los datos de `%APPDATA%\rhex-app`; por omisión los conserva.
- No toca `%APPDATA%\HEXelon` ni lee archivos del original.

## Construir

Requisitos: `target\release\rHEXelon.exe` ya compilado y los archivos de la raíz del repositorio (`README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`). No hay dependencias nuevas: se usa `iexpress.exe` y Windows PowerShell 5.1, ambos incluidos en Windows.

```powershell
cargo build -p rhex-app --release --offline
powershell.exe -NoProfile -ExecutionPolicy Bypass -File packaging\installer\build-installer.ps1
```

Salida:

- `dist\rHEXelon-1.0.0-setup.exe`
- `dist\rHEXelon-1.0.0-setup.exe.sha256`

El script deja la etapa de construcción en `target\installer-stage` (se puede borrar; está ignorada por Git). El SED de IExpress se escribe en ASCII y apunta a esa etapa.

## Archivos

| Archivo | Función |
|---|---|
| `install.ps1` | Asistente WinForms e instalación. Acepta `-Silent -InstallDir <ruta>` y, para pruebas, `-NoShortcuts -NoDesktopShortcut -NoRegistry -NoLaunch`. |
| `uninstall.ps1` | Desinstalador. Acepta `-Silent` y `-RemoveData`. Se copia a la carpeta instalada. |
| `install.cmd` | Lanzador que usa IExpress tras la extracción. Si existe la variable de entorno `RHEXELON_INSTALL_TEST_DIR`, instala de forma silenciosa en esa carpeta y omite accesos directos, registro y arranque (solo para pruebas automatizadas). |
| `build-installer.ps1` | Prepara la etapa y genera el autoextraíble con IExpress. |

Los tres `.ps1` se guardan en UTF-8 con BOM para que Windows PowerShell 5.1 lea bien los acentos. `install.cmd` es ASCII con finales CRLF.

## Probar sin tocar la instalación del usuario

```powershell
$stage = 'target\installer-stage'
powershell.exe -NoProfile -ExecutionPolicy Bypass -STA -File "$stage\install.ps1" -InstallDir "$PWD\target\installer-test-user" -Silent -NoShortcuts -NoRegistry -NoLaunch
powershell.exe -NoProfile -ExecutionPolicy Bypass -STA -File "$PWD\target\installer-test-user\uninstall.ps1" -Silent
Start-Sleep -Seconds 4
Test-Path "$PWD\target\installer-test-user"   # False
```

También se puede probar el setup empaquetado con la variable `RHEXELON_INSTALL_TEST_DIR` definida antes de ejecutarlo. El instalador comprueba que rHEXelon no esté abierto antes de copiar; si lo está, pide cerrarlo.

## Límites conocidos

- El instalador y el ejecutable **no están firmados digitalmente**; Windows SmartScreen puede mostrar un aviso.
- La instalación es por usuario y no crea una entrada en el menú contextual ni asocia extensiones de archivo (rHEXelon no usa extensiones propias).
- Los datos existentes de `%APPDATA%\rhex-app` se conservan al actualizar o desinstalar, salvo que se elija borrarlos durante la desinstalación.
- El entorno confinado de desarrollo puede impedir escribir en `%LOCALAPPDATA%\Programs` y en `HKCU`; eso limita las pruebas automáticas de accesos directos y registro, no el uso normal del instalador por un usuario de Windows.
