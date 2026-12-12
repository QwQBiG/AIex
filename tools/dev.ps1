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

$ErrorActionPreference = 'Stop'
if ($PSBoundParameters.ContainsKey('TestFilter') -and
    ($Task -ne 'test' -or [string]::IsNullOrWhiteSpace($TestFilter) -or
        $TestFilter.StartsWith('-') -or $TestFilter -match '\p{Cc}')) {
    throw 'TestFilter requires Task=test and a nonempty test name without control characters or a leading dash.'
}
$repository = [IO.Path]::GetFullPath((Split-Path -Parent $PSScriptRoot))
$target = if ($Workspace -eq 'desktop') {
    Join-Path $repository 'crates/ai-ex-desktop/target'
} else {
    Join-Path $repository 'target'
}
$drive = [IO.Path]::GetPathRoot($target).TrimEnd('\').TrimEnd(':')
$required = [long]$MinimumFreeGiB * 1GB
function Get-CheckedBuildSpace {
    $available = (Get-PSDrive -Name $drive).Free
    if ($available -lt $required) {
        throw "Insufficient free disk space: $available bytes available, $required required. Inspect tools/manage_build_cache.ps1 first."
    }
    return $available
}
$free = Get-CheckedBuildSpace
if ($Plan) {
    # First checkout preview also works when Cargo is absent. CI compares it to Rust.
    $manifest = Join-Path $repository (@{
        core = 'Cargo.toml'; desktop = 'crates/ai-ex-desktop/Cargo.toml'; native = 'native-workers/Cargo.toml'
    }[$Workspace])
    $incremental = '0'
    if ($KeepIncremental) { $incremental = '1' }
    elseif (!$Release -and $Task -in @('check','build') -and $env:CARGO_INCREMENTAL) { $incremental = $env:CARGO_INCREMENTAL }
    $base = @('--manifest-path', $manifest, '--all-features', '--locked')
    foreach ($name in $Package) { $base += @('--package', $name) }
    if (!$Package.Count) { $base += '--workspace' }
    if ($Release) { $base += '--release' }
    if ($Offline) { $base += '--offline' }
    $steps = if ($Task -eq 'verify') { 'fmt','test','clippy' } else { $Task.ToLowerInvariant() }
    $commands = foreach ($step in $steps) {
        $arguments = @($step) + $base
        if ($step -eq 'fmt') { $arguments = @('fmt','--manifest-path',$manifest,'--all','--','--check') }
        if ($step -eq 'clippy') { $arguments += @('--all-targets','--','-D','warnings') }
        if ($step -eq 'test' -and $TestFilter) { $arguments += @('--', $TestFilter) }
        @{ program = 'cargo'; arguments = $arguments }
    }
    [ordered]@{
        workspace = $Workspace; target = $target; free_bytes = $free; minimum_free_bytes = $required
        incremental = $incremental; jobs = $Jobs; commands = @($commands)
    } | ConvertTo-Json -Depth 6
    exit 0
}
# Keep bootstrap separate from the selected target's debug/release artifacts.
$bootstrap = Join-Path $repository 'target'
foreach ($directory in @($bootstrap, $target)) {
    if ((Test-Path -LiteralPath $directory) -and
        ((Get-Item -LiteralPath $directory -Force).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw 'Cannot bootstrap through a linked target directory.'
    }
}
$lock = Join-Path $target '.development.lock'
if (Test-Path -LiteralPath $lock) {
    try { [IO.File]::Open($lock, 'Open', 'ReadWrite', 'None').Dispose() }
    catch [IO.IOException] { throw "Development target is already in use or inaccessible: $target" }
}
$launch = @('run', '--quiet', '--manifest-path', (Join-Path $repository 'Cargo.toml'),
    '--package', 'xtask', '--bin', 'ai-ex-dev', '--no-default-features', '--profile', 'devtools',
    '--target-dir', $bootstrap, '--locked', '--jobs', [string]$Jobs)
if ($Offline) { $launch += '--offline' }
$launch += @('--', 'dev', '--project', $repository, '--workspace', $Workspace, '--task', $Task,
    '--jobs', [string]$Jobs, '--minimum-free-gib', [string]$MinimumFreeGiB)
foreach ($name in $Package) { $launch += @('--package', $name) }
if ($TestFilter) { $launch += @('--test-filter', $TestFilter) }
if ($KeepIncremental) { $launch += '--keep-incremental' }
if ($Release) { $launch += '--release' }
if ($Offline) { $launch += '--offline' }

# The Rust supervisor takes over the build lease and the actual target volume.
$cargo = Get-Command cargo.exe -CommandType Application -TotalCount 1
$info = [Diagnostics.ProcessStartInfo]::new($cargo.Path)
$info.UseShellExecute = $false
$info.WorkingDirectory = $repository
foreach ($argument in $launch) { $info.ArgumentList.Add($argument) }
$process = [Diagnostics.Process]::Start($info)
try {
    while (-not $process.WaitForExit(2000)) { [void](Get-CheckedBuildSpace) }
    exit $process.ExitCode
} finally {
    try {
        if (-not $process.HasExited) {
            $process.Kill($true)
            if (-not $process.WaitForExit(5000)) { throw 'Cargo did not exit in time.' }
        }
    } finally { $process.Dispose() }
}
