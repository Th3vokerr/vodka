# Builds for the current PC only. For redistributable builds use build-release.ps1.
[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'workspace-env.ps1')
Push-Location -LiteralPath $workspaceRoot
try {
    $revision = git rev-parse --short=12 HEAD
    if ($LASTEXITCODE -ne 0) { throw 'Cannot read source revision.' }
    if (git status --porcelain --untracked-files=normal) { throw 'Commit the source before building a local playtest.' }
    $env:VODKA_BUILD_ID = "$revision-$(Get-Date -Format yyyyMMddHHmmss)"
    $env:RUSTFLAGS = '-C target-cpu=native'
    $env:CARGO_ENCODED_RUSTFLAGS = $null
    cargo build --release --locked -p larp
    if ($LASTEXITCODE -ne 0) { throw "Local build failed: $LASTEXITCODE" }
    Write-Host "Built $env:VODKA_BUILD_ID at $workspaceRoot/target/release/vodka.exe"
} finally {
    Pop-Location
}
