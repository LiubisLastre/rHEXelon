# Construye rHEXelon-<versión>-setup.exe con IExpress (incluido en Windows).
# Requisitos: haber compilado antes target\release\rHEXelon.exe.
# Uso: pwsh -NoProfile -File packaging\installer\build-installer.ps1

[CmdletBinding()]
param(
    [string]$RepoRoot,
    [string]$OutputPath
)

$ErrorActionPreference = 'Stop'
$version = '1.0.0'
if ([string]::IsNullOrWhiteSpace($RepoRoot)) {
    $RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
}

if ([string]::IsNullOrWhiteSpace($OutputPath)) {
    $OutputPath = Join-Path $RepoRoot ("dist\rHEXelon-{0}-setup.exe" -f $version)
}
$OutputPath = [System.IO.Path]::GetFullPath($OutputPath)
$outputFolder = Split-Path -Parent $OutputPath
if (-not (Test-Path -LiteralPath $outputFolder)) {
    New-Item -ItemType Directory -Path $outputFolder -Force | Out-Null
}
if (Test-Path -LiteralPath $OutputPath) {
    Remove-Item -LiteralPath $OutputPath -Force
}

$appExe = Join-Path $RepoRoot 'target\release\rHEXelon.exe'
if (-not (Test-Path -LiteralPath $appExe)) {
    throw 'Falta target\release\rHEXelon.exe. Compila antes con: cargo build -p rhex-app --release --offline'
}

$stage = Join-Path $RepoRoot 'target\installer-stage'
if (Test-Path -LiteralPath $stage) {
    Remove-Item -LiteralPath $stage -Recurse -Force
}
New-Item -ItemType Directory -Path $stage -Force | Out-Null

Copy-Item -LiteralPath $appExe -Destination (Join-Path $stage 'rHEXelon.exe')
foreach ($name in @('README.md', 'LICENSE', 'THIRD_PARTY_NOTICES.md')) {
    Copy-Item -LiteralPath (Join-Path $RepoRoot $name) -Destination (Join-Path $stage $name)
}
foreach ($name in @('install.ps1', 'install.cmd', 'uninstall.ps1')) {
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot $name) -Destination (Join-Path $stage $name)
}

$sed = @"
[Version]
Class=IEXPRESS
SEDVersion=3
[Options]
PackagePurpose=InstallApp
ShowInstallProgramWindow=0
HideExtractAnimation=1
UseLongFileName=1
InsideCompressed=0
CAB_FixedSize=0
CAB_ResvCodeSigning=0
RebootMode=N
InstallPrompt=
DisplayLicense=
FinishMessage=
TargetName=$OutputPath
FriendlyName=rHEXelon $version Setup
AppLaunched=cmd.exe /c install.cmd
PostInstallCmd=<None>
AdminQuietInstCmd=
UserQuietInstCmd=
SourceFiles=SourceFiles
[Strings]
FILE0="rHEXelon.exe"
FILE1="README.md"
FILE2="LICENSE"
FILE3="THIRD_PARTY_NOTICES.md"
FILE4="uninstall.ps1"
FILE5="install.ps1"
FILE6="install.cmd"
[SourceFiles]
SourceFiles0=$stage
[SourceFiles0]
%FILE0%=
%FILE1%=
%FILE2%=
%FILE3%=
%FILE4%=
%FILE5%=
%FILE6%=
"@

$sedPath = Join-Path $stage 'rHEXelon-setup.sed'
[System.IO.File]::WriteAllText($sedPath, $sed, [System.Text.Encoding]::ASCII)

$iexpress = Start-Process -FilePath "$env:WINDIR\System32\iexpress.exe" -ArgumentList @('/N', '/Q', $sedPath) -Wait -PassThru -WindowStyle Hidden
if ($null -eq $iexpress -or $iexpress.ExitCode -ne 0) {
    $code = if ($null -eq $iexpress) { 'desconocido' } else { $iexpress.ExitCode }
    throw ("IExpress terminó con código {0}" -f $code)
}
if (-not (Test-Path -LiteralPath $OutputPath)) {
    throw ("IExpress no creó el instalador esperado: {0}" -f $OutputPath)
}

$hash = (Get-FileHash -LiteralPath $OutputPath -Algorithm SHA256).Hash.ToLowerInvariant()
("$hash  {0}" -f (Split-Path -Leaf $OutputPath)) | Set-Content -LiteralPath ($OutputPath + '.sha256') -Encoding ASCII
Write-Host ("Instalador creado: {0}" -f $OutputPath)
Write-Host ("SHA-256: {0}" -f $hash)
