# Desinstalador de rHEXelon 1.0.0. Se copia a la carpeta de instalación junto a
# la aplicación. Conserva los datos de usuario salvo que el usuario pida borrarlos.

[CmdletBinding()]
param(
    [switch]$Silent,
    [switch]$RemoveData
)

$ErrorActionPreference = 'Stop'
$script:Spanish = ([System.Globalization.CultureInfo]::CurrentUICulture.TwoLetterISOLanguageName -eq 'es')

function T {
    param([string]$Es, [string]$En)
    if ($script:Spanish) { return $Es }
    return $En
}

$dir = $PSScriptRoot
$title = (T 'Desinstalar rHEXelon' 'Uninstall rHEXelon')
$removeData = [bool]$RemoveData

if (Get-Process -Name 'rHEXelon' -ErrorAction SilentlyContinue) {
    $message = (T 'rHEXelon está abierto. Ciérralo antes de desinstalar.' 'rHEXelon is running. Close it before uninstalling.')
    if ($Silent) {
        [Console]::Error.WriteLine($message)
        exit 1
    }
    Add-Type -AssemblyName System.Windows.Forms
    [System.Windows.Forms.MessageBox]::Show(
        $message,
        $title,
        [System.Windows.Forms.MessageBoxButtons]::OK,
        [System.Windows.Forms.MessageBoxIcon]::Information
    ) | Out-Null
    exit 1
}

if (-not $Silent) {
    Add-Type -AssemblyName System.Windows.Forms
    $question = (T "¿Quieres desinstalar rHEXelon 1.0.0?`n`nSí: desinstala y elimina también tus ajustes y datos guardados (historial, funciones, variables, ajustes, teclados y columna).`nNo: desinstala conservando tus datos.`nCancelar: no hace ningún cambio." "Do you want to uninstall rHEXelon 1.0.0?`n`nYes: uninstall and also delete your saved settings and data (history, functions, variables, settings, keyboards and column).`nNo: uninstall and keep your data.`nCancel: make no changes.")
    $result = [System.Windows.Forms.MessageBox]::Show(
        $question,
        $title,
        [System.Windows.Forms.MessageBoxButtons]::YesNoCancel,
        [System.Windows.Forms.MessageBoxIcon]::Question,
        [System.Windows.Forms.MessageBoxDefaultButton]::Button3
    )
    if ($result -eq [System.Windows.Forms.DialogResult]::Cancel) {
        exit 0
    }
    $removeData = ($result -eq [System.Windows.Forms.DialogResult]::Yes)
}

try {
    $startFolder = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\rHEXelon'
    if (Test-Path -LiteralPath $startFolder) {
        Remove-Item -LiteralPath $startFolder -Recurse -Force
    }

    $desktop = [Environment]::GetFolderPath('Desktop')
    if (-not [string]::IsNullOrWhiteSpace($desktop)) {
        $desktopLink = Join-Path $desktop 'rHEXelon.lnk'
        if (Test-Path -LiteralPath $desktopLink) {
            Remove-Item -LiteralPath $desktopLink -Force
        }
    }

    $key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\rHEXelon'
    if (Test-Path -Path $key) {
        Remove-Item -Path $key -Recurse -Force
    }

    if ($removeData) {
        foreach ($folder in @(
            (Join-Path $env:APPDATA 'rhex-app'),
            (Join-Path $env:LOCALAPPDATA 'rhex-app'),
            (Join-Path $dir 'rhex-app-data')
        )) {
            if (Test-Path -LiteralPath $folder) {
                Remove-Item -LiteralPath $folder -Recurse -Force
            }
        }
    }

    foreach ($name in @('rHEXelon.exe', 'README.md', 'LICENSE', 'THIRD_PARTY_NOTICES.md')) {
        $path = Join-Path $dir $name
        if (Test-Path -LiteralPath $path) {
            Remove-Item -LiteralPath $path -Force
        }
    }

    $remaining = @(Get-ChildItem -LiteralPath $dir -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -ne 'uninstall.ps1' })
    if ($remaining.Count -eq 0) {
        # El propio script sigue en uso: un proceso cmd oculto espera a que
        # termine PowerShell y elimina la carpeta ya vacía.
        $cleanup = Join-Path $env:TEMP ('rhexelon-uninstall-{0}.cmd' -f [Guid]::NewGuid().ToString('N'))
        $lines = @(
            '@echo off',
            'ping 127.0.0.1 -n 3 >nul',
            ('rmdir /s /q "{0}"' -f $dir),
            'del "%~f0"'
        )
        [System.IO.File]::WriteAllLines($cleanup, $lines, [System.Text.Encoding]::ASCII)
        Start-Process -FilePath $env:ComSpec -ArgumentList '/c', ('"' + $cleanup + '"') -WindowStyle Hidden
    } else {
        # Quedan datos que el usuario decidió conservar (por ejemplo
        # rhex-app-data dentro de la carpeta). Retiramos solo el desinstalador.
        $scriptPath = Join-Path $dir 'uninstall.ps1'
        Remove-Item -LiteralPath $scriptPath -Force -ErrorAction SilentlyContinue
    }

    if (-not $Silent) {
        $done = (T "rHEXelon se desinstaló correctamente.`n`nTus datos de usuario se conservaron en %APPDATA%\rhex-app." "rHEXelon was uninstalled successfully.`n`nYour user data was kept in %APPDATA%\rhex-app.")
        if ($removeData) {
            $done = (T 'rHEXelon se desinstaló correctamente y se eliminaron tus ajustes y datos guardados.' 'rHEXelon was uninstalled successfully and your saved settings and data were deleted.')
        }
        [System.Windows.Forms.MessageBox]::Show(
            $done,
            $title,
            [System.Windows.Forms.MessageBoxButtons]::OK,
            [System.Windows.Forms.MessageBoxIcon]::Information
        ) | Out-Null
    }
    if ($Silent) {
        [Console]::Out.WriteLine((T 'rHEXelon se desinstaló correctamente.' 'rHEXelon was uninstalled successfully.'))
    }
    exit 0
} catch {
    $errorMessage = $_.Exception.Message
    if ($Silent) {
        [Console]::Error.WriteLine($errorMessage)
    } else {
        [System.Windows.Forms.MessageBox]::Show(
            $errorMessage,
            $title,
            [System.Windows.Forms.MessageBoxButtons]::OK,
            [System.Windows.Forms.MessageBoxIcon]::Error
        ) | Out-Null
    }
    exit 1
}
