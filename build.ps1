param(
    [string] $WasmTools,
    [string] $SolidCraftCli = 'solidcraft-cli'
)

$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    if (-not $WasmTools) {
        $WasmTools = 'wasm-tools'
        if (Test-Path -LiteralPath 'target/tools/bin/wasm-tools.exe') {
            $WasmTools = (Resolve-Path -LiteralPath 'target/tools/bin/wasm-tools.exe').Path
        }
    }
    if (-not (Get-Command $WasmTools -ErrorAction SilentlyContinue)) {
        throw 'Install wasm-tools with cargo install --locked wasm-tools or supply -WasmTools with its path.'
    }
    $manifest = Get-Content -Raw -Encoding UTF8 -LiteralPath 'scale-marker/plugin.json' | ConvertFrom-Json
    $module = Join-Path 'scale-marker' $manifest.runtime.module
    cargo build --release --locked --target wasm32-unknown-unknown
    if ($LASTEXITCODE) { throw 'Rust build failed.' }

    & $WasmTools component new 'target/wasm32-unknown-unknown/release/scale_marker.wasm' -o $module
    if ($LASTEXITCODE) { throw 'Component packaging failed.' }

    & $SolidCraftCli plugin check 'scale-marker'
    if ($LASTEXITCODE) { throw 'SolidCraft refused the plugin.' }

    New-Item -ItemType Directory -Path 'Releases' -Force | Out-Null
    $zip = "Releases/$($manifest.id)-$($manifest.version).zip"
    Compress-Archive -LiteralPath 'scale-marker/plugin.json', 'scale-marker/scale.svg', $module -DestinationPath $zip -Force
    & $SolidCraftCli plugin check $zip
    if ($LASTEXITCODE) { throw 'SolidCraft refused the release archive.' }
    Write-Output (Resolve-Path -LiteralPath $zip).Path
}
finally {
    Pop-Location
}
