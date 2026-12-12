[CmdletBinding()]
param([switch]$Offline)

$ErrorActionPreference = 'Stop'
$repository = Split-Path -Parent $PSScriptRoot
# Check the same disk reserve before compiling only the lightweight harness.
& (Join-Path $PSScriptRoot 'dev.ps1') -Plan | Out-Null
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$arguments = @('test', '--locked', '--manifest-path', (Join-Path $repository 'Cargo.toml'),
    '--target-dir', (Join-Path $repository 'target'), '--jobs', '1', '--profile', 'devtools',
    '--package', 'xtask', '--no-default-features', '--lib', '--test', 'development_entry')
if ($Offline) { $arguments += '--offline' }
& cargo.exe @arguments
exit $LASTEXITCODE
