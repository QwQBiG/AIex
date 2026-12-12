@echo off
setlocal
cd /d "%~dp0"

if exist "crates\ai-ex-desktop\target\release\ai-ex-desktop.exe" (
    start "AIex" "crates\ai-ex-desktop\target\release\ai-ex-desktop.exe" %*
    exit /b 0
)
if exist "crates\ai-ex-desktop\target\debug\ai-ex-desktop.exe" goto launch_debug

where cargo >nul 2>&1
if errorlevel 1 (
    echo AIex desktop is not built and Cargo was not found.
    echo Install Rust or place ai-ex-desktop.exe in crates\ai-ex-desktop\target\release.
    pause
    exit /b 1
)

where pwsh.exe >nul 2>&1
if errorlevel 1 (
    echo Install PowerShell 7 to build from source, or use the portable release.
    pause
    exit /b 1
)

echo Checking disk space and building the desktop...
pwsh.exe -NoProfile -File "tools\dev.ps1" -Workspace desktop -Task build
if errorlevel 1 goto build_failed
if not exist "crates\ai-ex-desktop\target\debug\ai-ex-desktop.exe" goto build_failed

:launch_debug
start "AIex" "crates\ai-ex-desktop\target\debug\ai-ex-desktop.exe" %*
exit /b 0

:build_failed
echo Desktop build failed or the debug executable is missing.
pause
exit /b 1
