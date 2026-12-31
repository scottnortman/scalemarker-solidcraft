# Exercise real file grants, the packaged plugin and the shipped dial without
# touching any installed plugin, user preset or active document.
param([string] $SolidCraftCli = 'solidcraft-cli')
$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath (Join-Path $PSScriptRoot '..')
try {
    $work = Join-Path 'target' ('preset-test-' + [guid]::NewGuid().ToString('N'))
    $plugins = (New-Item -ItemType Directory -Path "$work/plugins" -Force).FullName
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
    $layout = Invoke-PresetTrial ($plate + (New-PresetStep 'create' $p $true))
    if ($p.depth -ne 0.2 -or $p.label_height -ne 2 -or $p.label_spacing -ne 5 -or $p.color -ne '#FFFFFF' -or
        $layout[-1].result.ticks -ne 720 -or $layout[-1].result.labels -ne 72) { throw 'The fixed dial settings changed.' }
    Write-Output 'Preset checks passed. The exported ruler rebuilt and the fixed dial preview has 720 ticks and 72 numbers.'
} finally {
    Pop-Location
}
