[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$GameDirectory,
    [ValidateSet('Prepare', 'Bind', 'Play')][string]$Mode = 'Play'
)
$ErrorActionPreference = 'Stop'
# A saved shell override must not silently replace the selected test profile.
Get-ChildItem Env: | Where-Object Name -Like 'LARP_*' | ForEach-Object {
    [Environment]::SetEnvironmentVariable($_.Name, $null, 'Process')
}
. (Join-Path $PSScriptRoot 'workspace-env.ps1')
$gameRoot = (Resolve-Path -LiteralPath $GameDirectory).Path
$image = Join-Path $gameRoot 'game_scarlett_master.exe'
if (-not (Test-Path -LiteralPath $image -PathType Leaf)) { throw 'Game executable is missing.' }
$binary = Join-Path $workspaceRoot 'target/release/vodka.exe'
if (-not (Test-Path -LiteralPath $binary -PathType Leaf)) { throw 'Run scripts/build-local.ps1 first.' }
[xml]$manifest = Get-Content -LiteralPath (Join-Path $gameRoot 'MicrosoftGame.Config') -Raw
$titleId = [string]$manifest.Game.TitleId
if ($titleId -notmatch '^[0-9A-Fa-f]{8}$') { throw 'Expected an eight-digit title ID.' }
$env:LARP_DATA_DIR = Join-Path $workspaceRoot 'data/rtx-6gb-quality'
$titleData = Join-Path $env:LARP_DATA_DIR $titleId.ToUpperInvariant()
New-Item -ItemType Directory -Force -Path $titleData | Out-Null
$settings = Join-Path $titleData 'settings.ini'
if (-not (Test-Path -LiteralPath $settings)) {
    Copy-Item -LiteralPath (Join-Path $workspaceRoot 'profiles/rtx-6gb-quality.ini') -Destination $settings
}
$env:LARP_GAME_DIR = $gameRoot
$env:LARP_DLSS_PATH = Join-Path $workspaceRoot 'target/release/dlss/nvngx_dlss.dll'
$env:LARP_MNK_BINDINGS = Join-Path $env:LARP_DATA_DIR 'bindings.ini'
$env:LARP_LOG_FILE = Join-Path $workspaceRoot "logs/6gb-$($Mode.ToLowerInvariant())-$(Get-Date -Format yyyyMMdd-HHmmss).log"
$env:LARP_RESOLUTION = '1920x1080'
$env:LARP_DLSS_PRESET = 'K'
$env:LARP_RT = 'hardware'
$env:LARP_ASYNC_COMPUTE = '1'
$env:LARP_LAZY_PIPELINES = '0'
$env:LARP_NO_MODS = '1'
$env:NO_COLOR = '1'
Push-Location -LiteralPath $workspaceRoot
try {
    if ($Mode -eq 'Prepare') {
        & $binary prepare-shaders $gameRoot --prepare-mode full
    } else {
        $arguments = @('run', $image, '--console', 'series-s')
        if ($Mode -eq 'Play') { $arguments += '--execute' }
        & $binary @arguments
    }
    if ($LASTEXITCODE -ne 0) { throw "VODKA $Mode failed: $LASTEXITCODE (see $env:LARP_LOG_FILE)" }
} finally {
    Pop-Location
}
