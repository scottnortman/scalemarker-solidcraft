# Exercise real file grants, the packaged plugin and the shipped dial without
# touching any installed plugin, user preset or active document.
param([string] $SolidCraftCli = 'solidcraft-cli')
$ErrorActionPreference = 'Stop'
$previousSettings = $env:SOLIDCRAFT_SETTINGS_DIR
Push-Location -LiteralPath (Join-Path $PSScriptRoot '..')
try {
    $work = Join-Path 'target' ('preset-test-' + [guid]::NewGuid().ToString('N'))
    $plugins = (New-Item -ItemType Directory -Path "$work/plugins" -Force).FullName
    # --plugins-dir alone still shares the desktop's recent preset list.
    $env:SOLIDCRAFT_SETTINGS_DIR = (New-Item -ItemType Directory -Path "$work/settings" -Force).FullName
    $dir = (New-Item -ItemType Directory -Path "$work/presets" -Force).FullName
    Copy-Item -LiteralPath 'presets/fixed-dial.json' -Destination $dir
    function Invoke-PresetTrial($Steps, $Design) {
        $options = @('--plugins-dir', $plugins, '--keep-plugin-approvals', 'run', '-', '--results', '--param-check', 'strict')
        if ($Design) { $options += @('--in', $Design) }
        $raw = ConvertTo-Json -InputObject $Steps -Depth 32 -Compress | & $SolidCraftCli @options
        if ($LASTEXITCODE) { throw 'SolidCraft rejected the preset trial.' }
        return ((($raw -replace '^\s*"":', '"root":') -join "`n") | ConvertFrom-Json)
    }
    $manifest = Get-Content 'scale-marker/plugin.json' -Raw -Encoding UTF8 | ConvertFrom-Json
    $zip = (Resolve-Path -LiteralPath "Releases/scale-marker-$($manifest.version).zip").Path
    $check = Invoke-PresetTrial @(@{command='plugin.install';params=@{path=$zip;dry_run=$true}})
    $pkg = Invoke-PresetTrial @(@{command='plugin.install';params=@{
        path=$zip;approval=$check.approval;archive=$check.archive
        approve=@{folders=@(@{name='presets';path=$dir;read=$true;write=$true})}
    }})
    function New-PresetStep($Entry, $Inputs, $Preview=$false) {
        @{command='plugin.run';params=@{path=$pkg.folder;approval=$check.approval;entry=$Entry;params=$Inputs;preview=$Preview}}
    }
    $name = 'export.json'
    $export = Invoke-PresetTrial @((New-PresetStep 'export' @{scale='4';file=$name})) 'scale-marker/tests/white.sc'
    $file = Get-Content -LiteralPath "$dir/$name" -Raw | ConvertFrom-Json
    if ($export.result.saved -ne $name -or $file.format -ne 'scale-marker/1' -or $file.units -ne 'mm' -or
        $file.params.guide -or $file.params.PSObject.Properties['edit_id']) { throw 'Export retained a design-specific reference.' }
    $line = @(@{type='external_sketch_curve';sketch=2;id='l1'})
    $recent = Invoke-PresetTrial @((New-PresetStep 'import' @{guide=$line;action='show'})) 'scale-marker/tests/plate.sc'
    if ($recent.result.params.minor_spacing -ne $file.params.minor_spacing) { throw 'The dialog did not default to the new export.' }
    $inputs = Invoke-PresetTrial @((New-PresetStep 'import' @{file=$name;guide=$line;action='show'})) 'scale-marker/tests/plate.sc'
    $copy = Invoke-PresetTrial @((New-PresetStep 'create' $inputs.result.params)) 'scale-marker/tests/plate.sc'
    if ($copy.result.ticks -ne 41 -or $copy.result.colored_faces -ne 41) { throw 'Recreating the exported ruler failed.' }

    $circle = @(@{type='external_sketch_curve';sketch=2;id='c1'})
    $plate = @(
        @{command='solid.box';params=@{length=250;width=250;height=5;corner=@(-125,-125,0);name='Plate';body_name='Plate'}}
        @{command='sketch.create';params=@{plane='XY';offset=5;name='Guide'}}
        @{command='sketch.circle.center';params=@{radius=116;center=@(0,0);construction=$true}}
        @{command='sketch.constraint.fix';params=@{entities=@('c1')}}
        @{command='sketch.finish';params=@{}}
    )
    $read = Invoke-PresetTrial ($plate + (New-PresetStep 'import' @{file='fixed-dial.json';guide=$circle;action='show'}))
    $p = $read[-1].result.params
    Copy-Item -LiteralPath "$dir/$name" -Destination "$dir/typed ruler.json"
    $other = Invoke-PresetTrial @((New-PresetStep 'import' @{file='other';other_file='typed ruler.json';guide=$line;action='show'})) 'scale-marker/tests/plate.sc'
    if ($other.result.params.minor_spacing -ne 2) { throw 'Manual filename entry failed.' }
    $pickedName = "copied 360$([char]176).json"
    Copy-Item -LiteralPath "$dir/fixed-dial.json" -Destination "$dir/$pickedName"
    if ($env:OS -eq 'Windows_NT') {
        $picker = @{PluginsDir=$plugins;SolidCraftCli=$SolidCraftCli}
        foreach ($badPath in 'presets/fixed-dial.json', "$dir/missing.json", "$dir/invalid.txt") {
            try {
                .\Choose-ScalePreset.ps1 @picker -Path $badPath
                throw 'The Windows picker accepted an invalid file.'
            } catch {
                if ($_.Exception.Message -notlike 'Choose a JSON file directly inside*') { throw }
            }
        }
        $selected = .\Choose-ScalePreset.ps1 @picker -Path "$dir/$pickedName"
    } else {
        $selected = (Invoke-PresetTrial @((New-PresetStep 'choose-preset' @{file=$pickedName}))).result.selected
    }
    if ($selected -cne $pickedName) { throw 'The picker failed to select a file.' }
    $chosen = Invoke-PresetTrial ($plate + (New-PresetStep 'import' @{guide=$circle;action='show'}))
    if ($chosen[-1].result.params.label_spacing -ne 5) { throw 'The picker selection did not reach Import JSON.' }
    $history = Get-Content -LiteralPath "$env:SOLIDCRAFT_SETTINGS_DIR/plugin-user-data/scale-marker.json" -Raw -Encoding UTF8 | ConvertFrom-Json
    if (($history.recent_presets -join '|') -cne "$pickedName|typed ruler.json|fixed-dial.json|export.json") {
        throw 'The recent list should keep one copy of each name in most recent order.'
    }
    $layout = Invoke-PresetTrial ($plate + (New-PresetStep 'create' $p $true))
    if ($p.depth -ne 0.2 -or $p.label_height -ne 2 -or $p.label_spacing -ne 5 -or $p.color -ne '#FFFFFF' -or
        $layout[-1].result.ticks -ne 720 -or $layout[-1].result.labels -ne 72) { throw 'The fixed dial settings changed.' }

    # At whole-dial zoom SolidCraft can draw dark edges over the entire white
    # stroke. A triangle count won't catch this. Sample the tick band on
    # a dark plate, then check the default preview tint on a plain plate.
    if ($env:OS -eq 'Windows_NT') {
        Add-Type -AssemblyName System.Drawing
        foreach ($style in 'white', 'default') {
            $scene = $plate + @{command='browser.visibility';params=@{items=@(2);visible=$false}}
            if ($style -eq 'white') {
                $scene += @{command='appearance.assign';params=@{bodies=@('Plate');color='#101010'}}
            } else {
                $p.color = ''
            }
            $scene += New-PresetStep 'create' $p $true
            $scriptPath = Join-Path (Resolve-Path -LiteralPath $work).Path "$style.json"
            [IO.File]::WriteAllText($scriptPath, (ConvertTo-Json -InputObject $scene -Depth 32 -Compress))
            $image = "$work/$style.png"
            & $SolidCraftCli --plugins-dir $plugins --keep-plugin-approvals snapshot $scriptPath --out $image --view top --width 1000 --height 1000 --no-axes --no-grid | Out-Null
            if ($LASTEXITCODE) { throw 'Could not render the imported preview.' }
            $bitmap = [Drawing.Bitmap]::new((Resolve-Path -LiteralPath $image).Path)
            try {
                $top = 0
                while ($top -lt 500 -and $bitmap.GetPixel(500,$top).R -gt 100) { $top++ }
                $radius = 500 - $top
                $lit = 0
                for ($y = $top + [math]::Round(0.045 * $radius); $y -lt $top + 0.09 * $radius; $y++) {
                    for ($x = 450; $x -lt 550; $x++) {
                        $pixel = $bitmap.GetPixel($x,$y)
                        if ($style -eq 'white' -and $pixel.R -gt 120) { $lit++ }
                        if ($style -eq 'default' -and $pixel.B -gt $pixel.R + 60) { $lit++ }
                    }
                }
                if ($lit -lt 50) { throw "$style dial ticks disappeared at full view ($lit pixels)." }
                Write-Output "$style ticks visible at full view ($lit pixels)."
            } finally {
                $bitmap.Dispose()
            }
        }
    }
    Write-Output 'Preset checks passed. The exported ruler rebuilt and the fixed dial preview has 720 ticks and 72 numbers.'
} finally {
    $env:SOLIDCRAFT_SETTINGS_DIR = $previousSettings
    Pop-Location
}
