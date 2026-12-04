# Public-repository checks. Optional game fixtures are not required.
$ErrorActionPreference = 'Stop'
function Invoke-CargoCheck {
    param([string[]]$Arguments)
    & cargo @Arguments
    if ($LASTEXITCODE -ne 0) { throw "cargo $($Arguments -join ' ') failed: $LASTEXITCODE" }
}
Push-Location (Join-Path $PSScriptRoot '..')
try {
    Invoke-CargoCheck -Arguments @('test', '--no-default-features')
    Invoke-CargoCheck -Arguments @('test', '--no-default-features', '--features', 'td-toolkit')
    Invoke-CargoCheck -Arguments @('check', '--no-default-features', '--features', 'creator', '--bin', 'veles-creator')
    Invoke-CargoCheck -Arguments @('check', '--no-default-features', '--features', 'runtime', '--bin', 'veles-game')
} finally { Pop-Location }
