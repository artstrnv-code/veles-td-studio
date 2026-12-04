# Run from any working directory. Stop on the first failing Cargo invocation.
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
    Invoke-CargoCheck -Arguments @('test')
    Invoke-CargoCheck -Arguments @('check', '--features', 'graphics', '--example', 'original_pam_combat')
} finally { Pop-Location }
