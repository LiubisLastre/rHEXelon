@echo off
setlocal
set "PWSH=%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe"
if defined RHEXELON_INSTALL_TEST_DIR goto testmode
"%PWSH%" -NoProfile -ExecutionPolicy Bypass -STA -File "%~dp0install.ps1"
exit /b %ERRORLEVEL%
:testmode
"%PWSH%" -NoProfile -ExecutionPolicy Bypass -STA -File "%~dp0install.ps1" -InstallDir "%RHEXELON_INSTALL_TEST_DIR%" -Silent -NoShortcuts -NoRegistry -NoLaunch
exit /b %ERRORLEVEL%
