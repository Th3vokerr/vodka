# Dot-source before builds or local playtests to keep generated data in this checkout.
$workspaceRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
foreach ($relative in @('.cache/tmp', '.cache/cargo', '.cache/profile/local', '.cache/profile/roaming', 'cache', 'data', 'logs')) {
    New-Item -ItemType Directory -Force -Path (Join-Path $workspaceRoot $relative) | Out-Null
}
$env:TEMP = Join-Path $workspaceRoot '.cache/tmp'
$env:TMP = $env:TEMP
$env:CARGO_HOME = Join-Path $workspaceRoot '.cache/cargo'
$env:CARGO_TARGET_DIR = Join-Path $workspaceRoot 'target'
$env:LOCALAPPDATA = Join-Path $workspaceRoot '.cache/profile/local'
$env:APPDATA = Join-Path $workspaceRoot '.cache/profile/roaming'
$env:LARP_CACHE_DIR = Join-Path $workspaceRoot 'cache'
$env:LARP_DATA_DIR = Join-Path $workspaceRoot 'data'
$env:LARP_WORKSPACE_DATA = '1'
$env:npm_config_cache = Join-Path $workspaceRoot '.cache/npm'
$env:PYTHONDONTWRITEBYTECODE = '1'

# Use an installed toolchain directly: rustup shims can update files outside the checkout.
$channel = (Select-String -LiteralPath (Join-Path $workspaceRoot 'rust-toolchain.toml') -Pattern '^channel = "([^"]+)"').Matches.Groups[1].Value
$toolchainBin = Join-Path $env:USERPROFILE ".rustup/toolchains/$channel-x86_64-pc-windows-msvc/bin"
if (-not (Test-Path -LiteralPath (Join-Path $toolchainBin 'rustc.exe'))) {
    throw "The pinned Rust toolchain $channel must already be installed."
}
$env:PATH = "$toolchainBin;$env:PATH"
$env:RUSTC = Join-Path $toolchainBin 'rustc.exe'
$env:RUSTDOC = Join-Path $toolchainBin 'rustdoc.exe'
# Bound compiler memory use on 16 GB systems. Does not affect runtime workers.
$env:CARGO_BUILD_JOBS = '4'
