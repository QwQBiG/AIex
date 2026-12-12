[CmdletBinding()]
param(
    [string]$FakeToolCompiler,
    [string[]]$FakeCompilerArguments = @(),
    [switch]$Offline
)

# Legacy compiler arguments are unnecessary. Cargo builds the fixture as a test.
& (Join-Path $PSScriptRoot 'test_development.ps1') -Offline:$Offline
exit $LASTEXITCODE
