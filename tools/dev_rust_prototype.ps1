[CmdletBinding()]
param(
    [ValidateSet('core', 'desktop', 'native')][string]$Workspace = 'core',
    [ValidateSet('check', 'build', 'test', 'clippy', 'verify')][string]$Task = 'check',
    [ValidatePattern('^[A-Za-z0-9_-]+$')][string[]]$Package = @(),
    [string]$TestFilter,
    [ValidateRange(1, 16)][int]$Jobs = 1,
    [ValidateRange(1, 1048576)][int]$MinimumFreeGiB = 30,
    [switch]$KeepIncremental,
    [switch]$Release,
    [switch]$Offline,
    [switch]$Plan
)

# Compatibility entry for checkouts that used the former prototype.
& (Join-Path $PSScriptRoot 'dev.ps1') @PSBoundParameters
exit $LASTEXITCODE
