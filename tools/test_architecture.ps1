$ErrorActionPreference = 'Stop'
$OutputEncoding = [Text.UTF8Encoding]::new($false)
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)

# The hosted runner has already built and tested this package.
$options = @{}
if ($env:GITHUB_ACTIONS -eq 'true') { $options.MinimumFreeGiB = 1 }
& (Join-Path $PSScriptRoot 'dev.ps1') -Workspace core -Task test -Package xtask -TestFilter 'architecture::tests' @options
exit $LASTEXITCODE
