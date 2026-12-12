[CmdletBinding()]
param([switch]$Apply)

$ErrorActionPreference = 'Stop'
$repository = [IO.Path]::GetFullPath((Split-Path -Parent $PSScriptRoot))
$arguments = @('cache-inventory', '--project', $repository)
if ($Apply) { $arguments = @('cache-clean', '--project', $repository, '--apply') }

# Never start a build to recover disk space. A running Cargo parent also blocks cleanup.
foreach ($relative in @('target/devtools/ai-ex-dev.exe', 'target/debug/xtask.exe')) {
    $tool = Join-Path $repository $relative
    if (-not (Test-Path -LiteralPath $tool -PathType Leaf)) { continue }
    foreach ($part in @((Join-Path $repository 'target'), (Split-Path -Parent $tool), $tool)) {
        if ((Get-Item -LiteralPath $part -Force).Attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw 'Cache maintenance cannot launch a linked tool.'
        }
    }
    & $tool @arguments
    exit $LASTEXITCODE
}
throw 'Prepare the cache tool first: cargo build --profile devtools --package xtask --no-default-features --bin ai-ex-dev --locked'
