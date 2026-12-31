# Exercise the host preview flag. CLI preview runs leave the scratch model
# available to inspect, so never pass --save or a user's live document.
param([string] $SolidCraftCli = 'solidcraft-cli')
$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath (Join-Path $PSScriptRoot '..')
try {
    function Invoke-ScaleTrial($Steps, $Design) {
        $options = @('run', '-', '--results', '--param-check', 'strict')
        if ($Design) { $options += @('--in', $Design) }
        $output = ConvertTo-Json -InputObject $Steps -Depth 32 -Compress | & $SolidCraftCli @options
        if ($LASTEXITCODE) { throw 'SolidCraft rejected preview trial' }
        # Windows PowerShell cannot deserialize the empty root key in
        # plugin.check's input_property_order map.
        return ((($output -replace '^\s*"":', '"root":') -join [Environment]::NewLine) | ConvertFrom-Json)
    }
    $path = (Resolve-Path -LiteralPath 'scale-marker').Path
    # The form must be a dropdown on its first frame, even when a busy
    # design has not returned a dialog hook response.
    $manifest = Get-Content -LiteralPath 'scale-marker/plugin.json' -Raw -Encoding UTF8 | ConvertFrom-Json
    $fields = ($manifest.runtime.entries | Where-Object name -eq 'create').input_schema.properties
    $position = $fields.alignment
    if (-not $position.oneOf -or $position.'x-solidcraft-choices' -or $position.default -ne 'center') {
        throw 'Guide position falls back to a text box when the dialog hook is unavailable.'
    }
    foreach ($key in 'center', 'top', 'bottom', 'outer', 'inner') {
        if ($key -notin $position.oneOf.const) { throw "Guide position is missing $key." }
    }
    $inspection = Invoke-ScaleTrial @(@{command='plugin.check';params=@{path=$path}})
    function New-PreviewStep($Inputs) {
        return @{command='plugin.run';params=@{path=$path;approval=$inspection.approval;entry='create';params=$Inputs;preview=$true}}
    }
    $model = @{command='document.inspect';params=@{timeline='summary';bodies='names';measure=$false}}
    $stored = @{command='storage.get';params=@{plugin='scale-marker'}}
    $line = (Get-Content -LiteralPath 'scale-marker/tests/straight.json' -Raw | ConvertFrom-Json).params
    $geometry = @{command='model.mesh';params=@{body='Scale preview 1'}}
    $small = Invoke-ScaleTrial @((New-PreviewStep $line), $model, $stored, $geometry) 'scale-marker/tests/plate.sc'
    if ($small[0].result.preview -ne 'layout' -or $small[1].timeline[-1].type -ne 'MeshFeature' -or $small[2].document) {
        throw 'Layout preview must produce visible mesh geometry without committing an emboss or scale settings.'
    }
    $points = $small[3].positions
    # A closed 4-corner stroke has 2 triangles on each of its 6 faces.
    if ($small[3].triangles.Count -ne 41 * 12 -or $points[0][0] -ne -40.25 -or
        $points[1][0] -ne -39.75 -or $points[0][1] -ne -22 -or $points[2][1] -ne -18 -or
        $points[0][2] -le 5 -or $points[0][2] -gt 5.05 -or $points[-1][2] -ne 5) {
        throw 'Expected 41 visible ticks starting with a 0.5 x 4 mm major tick on the top face.'
    }
    $line | Add-Member -NotePropertyName preview_detail -NotePropertyValue 'exact'
    $exact = Invoke-ScaleTrial @((New-PreviewStep $line), $model, $stored) 'scale-marker/tests/plate.sc'
    if ($exact[0].result.preview -ne 'exact' -or $exact[1].timeline[-1].type -ne 'EmbossFeature' -or $exact[2].document) {
        throw 'Exact preview must build the relief without saving settings.'
    }
    $line.preview_detail = 'layout'
    $line | Add-Member -NotePropertyName edit_id -NotePropertyValue 4
    $line | Add-Member -NotePropertyName minor_spacing -NotePropertyValue 5
    $edit = Invoke-ScaleTrial @((New-PreviewStep $line), $model, $stored) 'scale-marker/tests/white.sc'
    if ($edit[0].result.ticks -ne 17 -or $edit[1].timeline[-1].type -ne 'MeshFeature' -or
        $edit[2].document.scales.'4'.ticks -ne 41) { throw 'Edit preview must preserve the original settings.' }

    $fixed = (Get-Content -LiteralPath 'examples/fixed-scale.json' -Raw | ConvertFrom-Json).params
    $steps = @(
        @{command='solid.box';params=@{length=250;width=250;height=5;corner=@(-125,-125,0);name='Plate';body_name='Plate'}}
        @{command='sketch.create';params=@{plane='XY';offset=5;name='Guide'}}
        @{command='sketch.circle.center';params=@{radius=116;center=@(0,0);construction=$true}}
        @{command='sketch.constraint.fix';params=@{entities=@('c1')}}
        @{command='sketch.finish';params=@{}}
        (New-PreviewStep $fixed)
        $model
        $stored
    )
    $watch = [Diagnostics.Stopwatch]::StartNew()
    $dial = Invoke-ScaleTrial $steps
    $watch.Stop()
    $preview = $dial[5].result
    if ($preview.ticks -ne 720 -or $preview.labels -ne 72 -or $preview.triangles -le 1440 -or
        $dial[6].timeline[-1].type -ne 'MeshFeature' -or $dial[7].document) { throw 'Incomplete fixed dial preview.' }
    Write-Output "Preview checks passed. 720 ticks, 72 numbers, $($preview.triangles) triangles in $($watch.ElapsedMilliseconds) ms."
} finally {
    Pop-Location
}
