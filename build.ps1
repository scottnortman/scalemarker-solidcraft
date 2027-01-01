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

    # Include the WIT attribution and the notices from the locked dependency
    # sources. Packaging is offline and never reads the user's presets folder.
    $metadata = cargo metadata --offline --locked --format-version 1 --filter-platform wasm32-unknown-unknown
    if ($LASTEXITCODE) { throw 'Cannot read the locked dependencies.' }
    $packages = ($metadata | ConvertFrom-Json).packages
    $package = $packages | Where-Object name -eq $manifest.id
    if ($package.version -ne $manifest.version -or $package.license -ne 'MIT') {
        throw 'Check Cargo.toml against the plugin version and license.'
    }
    $notices = @('SolidCraft plug-in interface', (Get-Content -Raw -Encoding UTF8 -LiteralPath 'wit/LICENSE-MIT'))
    foreach ($dep in $packages | Where-Object source | Sort-Object name,version) {
        $dir = Split-Path -LiteralPath $dep.manifest_path
        if ($dep.license -eq 'Zlib') {
            $files = @('LICENSE')
        } elseif ($dep.license -match 'MIT') {
            $files = @('LICENSE-MIT')
            if ($dep.license -match 'Unicode-3.0') { $files += 'LICENSE-UNICODE' }
        } else {
            throw "Review the license for $($dep.name) before distribution."
        }
        $notices += "$($dep.name) $($dep.version)"
        foreach ($file in $files) {
            $notices += Get-Content -Raw -Encoding UTF8 -LiteralPath (Join-Path $dir $file)
        }
    }
    $noticeFile = 'target/THIRD-PARTY-NOTICES.txt'
    Set-Content -LiteralPath $noticeFile -Encoding UTF8 -Value ($notices -join "`n`n")

    & $WasmTools component new 'target/wasm32-unknown-unknown/release/scale_marker.wasm' -o $module
    if ($LASTEXITCODE) { throw 'Component packaging failed.' }

    & $SolidCraftCli plugin check 'scale-marker'
    if ($LASTEXITCODE) { throw 'SolidCraft refused the plugin.' }

    New-Item -ItemType Directory -Path 'Releases' -Force | Out-Null
    $zip = "Releases/$($manifest.id)-$($manifest.version).zip"
    Compress-Archive -LiteralPath 'scale-marker/plugin.json', 'scale-marker/scale.svg', $module, 'LICENSE', $noticeFile -DestinationPath $zip -Force
    & $SolidCraftCli plugin check $zip
    if ($LASTEXITCODE) { throw 'SolidCraft refused the release archive.' }

    # SolidCraft's GitHub installer needs exactly one ZIP in a release.
    $tools = "Releases/windows-tools-$($manifest.version).tar.gz"
    tar -czf $tools --format=ustar Choose-ScalePreset.cmd Choose-ScalePreset.ps1 Export-ScaleConfig.ps1 LICENSE -C docs Windows-tools.md
    if ($LASTEXITCODE) { throw 'Windows tools packaging failed.' }
    $examples = "Releases/scale-marker-examples-$($manifest.version).tar.gz"
    tar -czf $examples --format=ustar LICENSE -C examples/gallery vernier-caliper.sc beam.json vernier.json pressure-gauge.sc pressure-gauge.json graduated-knob.sc graduated-knob.json
    if ($LASTEXITCODE) { throw 'Example models and presets packaging failed.' }
    Write-Output (Resolve-Path -LiteralPath $examples).Path
    Write-Output (Resolve-Path -LiteralPath $tools).Path
    Write-Output (Resolve-Path -LiteralPath $zip).Path
}
finally {
    Pop-Location
}
