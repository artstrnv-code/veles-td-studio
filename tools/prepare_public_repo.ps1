# Run after applying the patch. No local project files are deleted.
# Existing ignore rules and the remote LICENSE are not replaced.
$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..')
try {
    if (-not (Test-Path -LiteralPath 'Cargo.toml')) { throw 'Wrong engine directory' }
    git rev-parse --is-inside-work-tree | Out-Null
    if ($LASTEXITCODE -ne 0) { throw 'Not a Git working tree' }
    $utf8 = [System.Text.UTF8Encoding]::new($false)
    $ignorePath = Join-Path (Get-Location) '.gitignore'
    $old = if (Test-Path -LiteralPath $ignorePath) { [IO.File]::ReadAllText($ignorePath) } else { '' }
    $block = [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'public_repo.gitignore'))
    # Replace only the managed block, leaving custom rules intact.
    $old = [regex]::Replace($old, '(?ms)^# BEGIN VELES PUBLIC REPOSITORY\r?\n.*?^# END VELES PUBLIC REPOSITORY[^\r\n]*(?:\r?\n)?', '')
    [IO.File]::WriteAllText($ignorePath, $old.TrimEnd() + "`n`n" + $block, $utf8)
    # Remove only explicitly named legacy paths from the INDEX; working files remain.
    $legacy = @('assets','content','scripts','render_reference','src/board_level.rs',
        'projects/pvz_demo','projects/pvz_playtest','projects/creator_demo',
        'PRE*.md','PRE*.json','RELEASE_NOTES*.md','TEST_REPORT*.md','DEV*.md',
        'tools/extract_pre*_menu.py','tools/extract_pre*_map.py')
    git rm -r --cached --ignore-unmatch -- @legacy
    if ($LASTEXITCODE -ne 0) { throw 'git rm failed; inspect staged changes (no forced removal)' }
    git add -- .gitignore
    if ($LASTEXITCODE -ne 0) { throw 'Could not stage .gitignore' }
    # Small redistributable regression fixture, not a game archive.
    git add -f -- tests/fixtures/pre92_python.vproj
    if ($LASTEXITCODE -ne 0) { throw 'Could not stage VPROJ test fixture' }
    git status --short
    Write-Host 'Review changes before git add / commit / push. Local assets are untouched.'
} finally { Pop-Location }
