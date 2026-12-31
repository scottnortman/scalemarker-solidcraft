# Run on a scratch plate. The short arc crosses two batch boundaries.
# -Full times the complete 720-tick dial instead of the edit/undo checks.
param([switch] $Full, [string] $SolidCraftCli = 'solidcraft-cli')
$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath (Join-Path $PSScriptRoot '..')
try {
    $path = (Resolve-Path -LiteralPath 'scale-marker').Path
    $check = @(@{command='plugin.check';params=@{path=$path}})
    $raw = ConvertTo-Json -InputObject $check -Depth 8 -Compress | & $SolidCraftCli run - --results
    if ($LASTEXITCODE) { throw 'Plugin check failed.' }
    # Windows PowerShell cannot read the empty key in the schema order map.
    $approval = ((($raw -replace '^\s*"":', '"root":') -join "`n") | ConvertFrom-Json).approval
    function New-ScaleStep($Inputs) {
        @{command='plugin.run';params=@{path=$path;approval=$approval;entry='create';params=$Inputs}}
    }
    $fixed = (Get-Content -LiteralPath 'examples/fixed-scale.json' -Raw | ConvertFrom-Json).params
    $ticks = 720
    $labels = 72
    $count = 914
    if (-not $Full) {
        $fixed.length = $fixed.stop = 45
        $ticks = 91
        $labels = 10
        $count = 109
    }
    $looks = @{command='appearance.list';params=@{}}
    $store = @{command='storage.get';params=@{plugin='scale-marker'}}
    $steps = @(
        @{command='solid.box';params=@{length=250;width=250;height=5;corner=@(-125,-125,0);name='Plate';body_name='Plate'}}
        @{command='sketch.create';params=@{plane='XY';offset=5;name='Guide'}}
        @{command='sketch.circle.center';params=@{radius=116;center=@(0,0);construction=$true}}
        @{command='sketch.constraint.fix';params=@{entities=@('c1')}}
        @{command='sketch.finish';params=@{}}
        @{command='appearance.assign';params=@{body='Plate';faces=,@(0,0,0);color='#224466'}}
        (New-ScaleStep $fixed)
        $looks
        $store
        @{command='model.select';params=@{body='Plate';feature=4;kind='face';type='plane';normal=@(0,0,1)}}
    )
    if (-not $Full) {
        $steps += @(
            @{command='edit.undo';params=@{}}
            $looks
            $store
            @{command='edit.redo';params=@{}}
            $looks
            (New-ScaleStep @{guide=$fixed.guide;edit_id=4;length=10;major_spacing=1;minor_spacing=0;labels='none';color='#aa3300'})
            $looks
            $store
        )
    }
    $raw = ConvertTo-Json -InputObject $steps -Depth 32 -Compress |
        & $SolidCraftCli run - --results --timings --param-check strict
    if ($LASTEXITCODE) { throw 'SolidCraft rejected the color test.' }
    $report = $raw -join "`n" | ConvertFrom-Json
    $r = $report.results
    $scale = $r[6].result
    $white = @($r[7].faces | Where-Object { $_.appearance.color -eq '#ffffff' })
    $saved = $r[8].document.colors.'4'
    if ($scale.ticks -ne $ticks -or $scale.labels -ne $labels -or $scale.colored_faces -ne $count -or
        $white.Count -ne $count -or $saved.Count -ne $count -or $r[9].matches.Count -ne $count) {
        throw 'The marking, appearance and saved point counts must agree.'
    }
    $points = [Collections.Generic.HashSet[string]]::new()
    for ($i = 0; $i -lt $count; $i++) {
        $point = $white[$i].point
        $key = ConvertTo-Json -InputObject $point -Compress
        if ($white[$i].body -ne 'Plate' -or [Math]::Abs($point[2] - 4.7) -gt 1e-7 -or
            -not $points.Add($key) -or $key -ne (ConvertTo-Json -InputObject $saved[$i] -Compress) -or
            $key -ne (ConvertTo-Json -InputObject $r[9].matches[$i].point -Compress)) {
            throw "Face $i must be a unique recessed marking floor with a matching saved point."
        }
    }
    if (-not $Full) {
        if ($r[11].faces.Count -ne 1 -or $r[11].faces[0].appearance.color -ne '#224466' -or
            $r[12].document -or $r[14].faces.Count -ne $count + 1) {
            throw 'All color batches and their settings must undo and redo with the scale.'
        }
        if ($r[15].result.feature -ne 4 -or $r[17].document.colors.'4'.Count -ne 11 -or
            $r[16].faces.Count -ne 12 -or $r[16].faces[0].appearance.color -ne '#224466' -or
            @($r[16].faces | Where-Object { $_.appearance.color -eq '#aa3300' }).Count -ne 11) {
            throw 'Editing must replace all previous markings and preserve unrelated appearances.'
        }
    }
    $seconds = [Math]::Round($report.timings[6].ms / 1000, 2)
    Write-Output "Color checks passed. $ticks ticks, $labels numbers, $count white faces in $seconds seconds."
} finally {
    Pop-Location
}
