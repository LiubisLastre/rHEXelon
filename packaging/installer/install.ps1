# Instalador de rHEXelon 1.0.0 (por usuario, sin privilegios de administrador).
# Lo ejecuta el autoextraíble creado con IExpress; también admite modo silencioso
# para pruebas: -Silent -InstallDir <ruta> [-NoShortcuts] [-NoRegistry] [-NoLaunch].

[CmdletBinding()]
param(
    [string]$InstallDir,
    [switch]$Silent,
    [switch]$NoShortcuts,
    [switch]$NoDesktopShortcut,
    [switch]$NoRegistry,
    [switch]$NoLaunch
)

$ErrorActionPreference = 'Stop'
$script:AppVersion = '1.0.0'
$script:Spanish = ([System.Globalization.CultureInfo]::CurrentUICulture.TwoLetterISOLanguageName -eq 'es')

function T {
    param([string]$Es, [string]$En)
    if ($script:Spanish) { return $Es }
    return $En
}

if ([string]::IsNullOrWhiteSpace($InstallDir)) {
    $InstallDir = Join-Path $env:LOCALAPPDATA 'Programs\rHEXelon'
}

function Resolve-InstallDir {
    param([string]$Path)
    if ([string]::IsNullOrWhiteSpace($Path)) {
        throw (T 'Elige una carpeta de instalación válida.' 'Choose a valid installation folder.')
    }
    $clean = $Path.Trim().Trim('"')
    try {
        $full = [System.IO.Path]::GetFullPath($clean)
    } catch {
        throw (T 'La carpeta de instalación no es una ruta válida.' 'The installation folder is not a valid path.')
    }
    $root = [System.IO.Path]::GetPathRoot($full)
    if ($full.TrimEnd('\') -eq $root.TrimEnd('\')) {
        throw (T 'No se puede usar la raíz de una unidad como carpeta de instalación.' 'The root of a drive cannot be used as the installation folder.')
    }
    return $full.TrimEnd('\')
}

function Invoke-Install {
    param([Parameter(Mandatory = $true)][string]$TargetDir)

    $dir = Resolve-InstallDir $TargetDir
    if (Get-Process -Name 'rHEXelon' -ErrorAction SilentlyContinue) {
        throw (T 'rHEXelon está abierto. Ciérralo antes de continuar.' 'rHEXelon is running. Close it before continuing.')
    }

    $payload = @('rHEXelon.exe', 'README.md', 'LICENSE', 'THIRD_PARTY_NOTICES.md', 'uninstall.ps1')
    foreach ($name in $payload) {
        $source = Join-Path $PSScriptRoot $name
        if (-not (Test-Path -LiteralPath $source -PathType Leaf)) {
            throw ((T 'No se encontró el archivo necesario: {0}' 'Required file not found: {0}') -f $name)
        }
    }

    New-Item -ItemType Directory -Path $dir -Force | Out-Null
    foreach ($name in $payload) {
        Copy-Item -LiteralPath (Join-Path $PSScriptRoot $name) -Destination (Join-Path $dir $name) -Force
    }

    $exe = Join-Path $dir 'rHEXelon.exe'
    $uninstallScript = Join-Path $dir 'uninstall.ps1'
    $powershell = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
    $uninstallArgs = '-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File "' + $uninstallScript + '"'
    $uninstallCommand = '"' + $powershell + '" ' + $uninstallArgs

    if (-not $NoShortcuts) {
        $shell = New-Object -ComObject WScript.Shell

        $programs = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'
        $startFolder = Join-Path $programs 'rHEXelon'
        if (-not (Test-Path -LiteralPath $startFolder)) {
            New-Item -ItemType Directory -Path $startFolder -Force | Out-Null
        }

        $startLink = $shell.CreateShortcut((Join-Path $startFolder 'rHEXelon.lnk'))
        $startLink.TargetPath = $exe
        $startLink.WorkingDirectory = $dir
        $startLink.IconLocation = ($exe + ',0')
        $startLink.Description = 'rHEXelon 1.0.0'
        $startLink.Save()

        $uninstallLinkPath = Join-Path $startFolder ((T 'Desinstalar rHEXelon' 'Uninstall rHEXelon') + '.lnk')
        $uninstallLink = $shell.CreateShortcut($uninstallLinkPath)
        $uninstallLink.TargetPath = $powershell
        $uninstallLink.Arguments = $uninstallArgs
        $uninstallLink.WorkingDirectory = $dir
        $uninstallLink.IconLocation = ($exe + ',0')
        $uninstallLink.Description = (T 'Desinstala rHEXelon' 'Uninstall rHEXelon')
        $uninstallLink.Save()

        if (-not $NoDesktopShortcut) {
            $desktop = [Environment]::GetFolderPath('Desktop')
            if (-not [string]::IsNullOrWhiteSpace($desktop)) {
                $desktopLink = $shell.CreateShortcut((Join-Path $desktop 'rHEXelon.lnk'))
                $desktopLink.TargetPath = $exe
                $desktopLink.WorkingDirectory = $dir
                $desktopLink.IconLocation = ($exe + ',0')
                $desktopLink.Description = 'rHEXelon 1.0.0'
                $desktopLink.Save()
            }
        }
    }

    if (-not $NoRegistry) {
        $key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\rHEXelon'
        if (Test-Path -Path $key) {
            Remove-Item -Path $key -Recurse -Force
        }
        New-Item -Path $key -Force | Out-Null

        $stringValues = @{
            DisplayName = 'rHEXelon'
            DisplayVersion = $script:AppVersion
            Publisher = 'Liubis Lastre'
            DisplayIcon = ($exe + ',0')
            InstallLocation = $dir
            UninstallString = $uninstallCommand
            QuietUninstallString = ($uninstallCommand + ' -Silent')
            URLInfoAbout = 'https://github.com/LiubisLastre/rHEXelon'
            HelpLink = 'https://github.com/LiubisLastre/rHEXelon'
            InstallDate = (Get-Date).ToString('yyyyMMdd')
            Comments = (T 'Calculadora científica de escritorio en Rust.' 'Desktop scientific calculator written in Rust.')
        }
        foreach ($name in $stringValues.Keys) {
            New-ItemProperty -Path $key -Name $name -Value $stringValues[$name] -PropertyType String -Force | Out-Null
        }
        New-ItemProperty -Path $key -Name 'NoModify' -Value 1 -PropertyType DWord -Force | Out-Null
        New-ItemProperty -Path $key -Name 'NoRepair' -Value 1 -PropertyType DWord -Force | Out-Null

        $bytes = (Get-ChildItem -LiteralPath $dir -Recurse -File | Measure-Object -Property Length -Sum).Sum
        $sizeKb = [int][Math]::Ceiling($bytes / 1KB)
        New-ItemProperty -Path $key -Name 'EstimatedSize' -Value $sizeKb -PropertyType DWord -Force | Out-Null
    }

    return $dir
}

function Show-InstallerUi {
    param([string]$DefaultDir)

    Add-Type -AssemblyName System.Windows.Forms
    Add-Type -AssemblyName System.Drawing
    [System.Windows.Forms.Application]::EnableVisualStyles()

    $form = [System.Windows.Forms.Form]::new()
    $form.Text = (T 'Instalador de rHEXelon 1.0.0' 'rHEXelon 1.0.0 Setup')
    $form.ClientSize = [System.Drawing.Size]::new(560, 372)
    $form.StartPosition = [System.Windows.Forms.FormStartPosition]::CenterScreen
    $form.FormBorderStyle = [System.Windows.Forms.FormBorderStyle]::FixedDialog
    $form.MaximizeBox = $false
    $form.MinimizeBox = $false
    $form.Font = [System.Drawing.Font]::new('Segoe UI', [single]9.5)
    $form.BackColor = [System.Drawing.Color]::FromArgb(244, 248, 251)
    $form.TopMost = $true
    try {
        $form.Icon = [System.Drawing.Icon]::ExtractAssociatedIcon((Join-Path $PSScriptRoot 'rHEXelon.exe'))
    } catch {
        # El icono de la ventana es opcional.
    }

    $header = [System.Windows.Forms.Panel]::new()
    $header.Dock = [System.Windows.Forms.DockStyle]::Top
    $header.Height = 78
    $header.BackColor = [System.Drawing.Color]::FromArgb(23, 55, 73)
    $form.Controls.Add($header)

    $title = [System.Windows.Forms.Label]::new()
    $title.Text = 'rHEXelon 1.0.0'
    $title.AutoSize = $true
    $title.Location = [System.Drawing.Point]::new(24, 12)
    $title.Font = [System.Drawing.Font]::new('Segoe UI', [single]20, [System.Drawing.FontStyle]::Bold)
    $title.ForeColor = [System.Drawing.Color]::White
    $header.Controls.Add($title)

    $subtitle = [System.Windows.Forms.Label]::new()
    $subtitle.Text = (T 'Calculadora científica de escritorio · Reescritura en Rust' 'Desktop scientific calculator · Rust rewrite')
    $subtitle.AutoSize = $true
    $subtitle.Location = [System.Drawing.Point]::new(26, 48)
    $subtitle.ForeColor = [System.Drawing.Color]::FromArgb(220, 234, 244)
    $header.Controls.Add($subtitle)

    $intro = [System.Windows.Forms.Label]::new()
    $intro.Text = (T 'Instala rHEXelon para tu usuario. No necesita permisos de administrador.' 'Install rHEXelon for your user account. Administrator rights are not required.')
    $intro.Location = [System.Drawing.Point]::new(24, 94)
    $intro.Size = [System.Drawing.Size]::new(512, 40)
    $form.Controls.Add($intro)

    $folderLabel = [System.Windows.Forms.Label]::new()
    $folderLabel.Text = (T 'Carpeta de instalación:' 'Installation folder:')
    $folderLabel.AutoSize = $true
    $folderLabel.Location = [System.Drawing.Point]::new(24, 142)
    $form.Controls.Add($folderLabel)

    $installBox = [System.Windows.Forms.TextBox]::new()
    $installBox.Location = [System.Drawing.Point]::new(24, 164)
    $installBox.Size = [System.Drawing.Size]::new(420, 25)
    $installBox.Text = $DefaultDir
    $form.Controls.Add($installBox)

    $browseButton = [System.Windows.Forms.Button]::new()
    $browseButton.Text = (T 'Examinar…' 'Browse…')
    $browseButton.Location = [System.Drawing.Point]::new(452, 162)
    $browseButton.Size = [System.Drawing.Size]::new(84, 29)
    $form.Controls.Add($browseButton)

    $desktopBox = [System.Windows.Forms.CheckBox]::new()
    $desktopBox.Text = (T 'Crear un acceso directo en el escritorio' 'Create a desktop shortcut')
    $desktopBox.AutoSize = $true
    $desktopBox.Location = [System.Drawing.Point]::new(24, 204)
    $desktopBox.Checked = $true
    $form.Controls.Add($desktopBox)

    $launchBox = [System.Windows.Forms.CheckBox]::new()
    $launchBox.Text = (T 'Iniciar rHEXelon al terminar' 'Launch rHEXelon when finished')
    $launchBox.AutoSize = $true
    $launchBox.Location = [System.Drawing.Point]::new(24, 232)
    $launchBox.Checked = $true
    $form.Controls.Add($launchBox)

    $info = [System.Windows.Forms.Label]::new()
    $info.Text = (T 'También se añadirá al menú Inicio y a Aplicaciones instaladas.' 'It will also be added to the Start menu and Installed apps.')
    $info.AutoSize = $true
    $info.Font = [System.Drawing.Font]::new('Segoe UI', [single]8.5)
    $info.ForeColor = [System.Drawing.Color]::FromArgb(90, 106, 118)
    $info.Location = [System.Drawing.Point]::new(24, 266)
    $form.Controls.Add($info)

    $status = [System.Windows.Forms.Label]::new()
    $status.Text = ''
    $status.Location = [System.Drawing.Point]::new(24, 300)
    $status.Size = [System.Drawing.Size]::new(512, 24)
    $status.Font = [System.Drawing.Font]::new('Segoe UI', [single]9.5, [System.Drawing.FontStyle]::Bold)
    $status.ForeColor = [System.Drawing.Color]::FromArgb(43, 103, 136)
    $form.Controls.Add($status)

    $installButton = [System.Windows.Forms.Button]::new()
    $installButton.Text = (T 'Instalar' 'Install')
    $installButton.Location = [System.Drawing.Point]::new(348, 332)
    $installButton.Size = [System.Drawing.Size]::new(96, 30)
    $form.Controls.Add($installButton)

    $cancelButton = [System.Windows.Forms.Button]::new()
    $cancelButton.Text = (T 'Cancelar' 'Cancel')
    $cancelButton.Location = [System.Drawing.Point]::new(452, 332)
    $cancelButton.Size = [System.Drawing.Size]::new(84, 30)
    $cancelButton.DialogResult = [System.Windows.Forms.DialogResult]::Cancel
    $form.Controls.Add($cancelButton)

    $footer = [System.Windows.Forms.Label]::new()
    $footer.Text = '© 2026 Liubis Lastre · MIT'
    $footer.AutoSize = $true
    $footer.Font = [System.Drawing.Font]::new('Segoe UI', [single]8)
    $footer.ForeColor = [System.Drawing.Color]::FromArgb(106, 122, 134)
    $footer.Location = [System.Drawing.Point]::new(24, 342)
    $form.Controls.Add($footer)

    $form.AcceptButton = $installButton
    $form.CancelButton = $cancelButton

    $browseButton.Add_Click({
        $dialog = [System.Windows.Forms.FolderBrowserDialog]::new()
        $dialog.Description = (T 'Selecciona la carpeta de instalación' 'Choose the installation folder')
        $dialog.ShowNewFolderButton = $true
        if (Test-Path -LiteralPath $installBox.Text) {
            $dialog.SelectedPath = $installBox.Text
        }
        if ($dialog.ShowDialog($form) -eq [System.Windows.Forms.DialogResult]::OK) {
            $installBox.Text = $dialog.SelectedPath
        }
    })

    $installButton.Add_Click({
        $installButton.Enabled = $false
        $browseButton.Enabled = $false
        $cancelButton.Enabled = $false
        $installBox.Enabled = $false
        $desktopBox.Enabled = $false
        $launchBox.Enabled = $false
        $status.Text = (T 'Instalando…' 'Installing…')
        $form.Refresh()

        $launchFailed = $false
        try {
            if ($desktopBox.Checked) {
                $installedDir = Invoke-Install -TargetDir $installBox.Text
            } else {
                $installedDir = Invoke-Install -TargetDir $installBox.Text -NoDesktopShortcut
            }

            if ($launchBox.Checked -and -not $NoLaunch) {
                try {
                    Start-Process -FilePath (Join-Path $installedDir 'rHEXelon.exe') -WorkingDirectory $installedDir
                } catch {
                    $launchFailed = $true
                }
            }

            $status.Text = (T 'Instalación completada.' 'Installation complete.')
            $form.Refresh()
            $message = (T 'rHEXelon 1.0.0 se instaló correctamente.' 'rHEXelon 1.0.0 was installed successfully.')
            if ($launchFailed) {
                $message = $message + "`n`n" + (T 'No se pudo iniciar automáticamente; ábrelo desde el acceso directo.' 'It could not be started automatically; open it from the shortcut.')
            }
            [System.Windows.Forms.MessageBox]::Show(
                $message,
                $form.Text,
                [System.Windows.Forms.MessageBoxButtons]::OK,
                [System.Windows.Forms.MessageBoxIcon]::Information
            ) | Out-Null
            $form.Close()
        } catch {
            $status.Text = (T 'No se pudo completar la instalación.' 'The installation could not be completed.')
            [System.Windows.Forms.MessageBox]::Show(
                $_.Exception.Message,
                $form.Text,
                [System.Windows.Forms.MessageBoxButtons]::OK,
                [System.Windows.Forms.MessageBoxIcon]::Error
            ) | Out-Null
            $installButton.Enabled = $true
            $browseButton.Enabled = $true
            $cancelButton.Enabled = $true
            $installBox.Enabled = $true
            $desktopBox.Enabled = $true
            $launchBox.Enabled = $true
        }
    })

    [System.Windows.Forms.Application]::Run($form)
}

if ($Silent) {
    try {
        $installedDir = Invoke-Install -TargetDir $InstallDir
        [Console]::Out.WriteLine($installedDir)
        exit 0
    } catch {
        [Console]::Error.WriteLine($_.Exception.Message)
        exit 1
    }
}

try {
    Show-InstallerUi -DefaultDir (Resolve-InstallDir $InstallDir)
} catch {
    Add-Type -AssemblyName System.Windows.Forms
    [System.Windows.Forms.MessageBox]::Show(
        $_.Exception.Message,
        (T 'Instalador de rHEXelon 1.0.0' 'rHEXelon 1.0.0 Setup'),
        [System.Windows.Forms.MessageBoxButtons]::OK,
        [System.Windows.Forms.MessageBoxIcon]::Error
    ) | Out-Null
    exit 1
}
