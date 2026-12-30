# Read scale settings from a saved design without changing it or loading the plug-in.
[CmdletBinding()]
param(
    [Parameter(Mandatory, Position=0)]
    [string] $Design,
    [Parameter(Position=1)]
    [string] $OutputPath,
    [ValidateRange(1, 2147483647)]
    [int] $Feature,
    [switch] $Force,
    [string] $SolidCraftCli = 'solidcraft-cli'
)

$ErrorActionPreference = 'Stop'
$source = (Resolve-Path -LiteralPath $Design).ProviderPath
if ([IO.Path]::GetExtension($source) -ne '.sc') {
    throw 'Choose a saved SolidCraft .sc design.'
}
if (-not $OutputPath) {
    $suffix = if ($Feature) { "scale-$Feature.json" } else { 'scales.json' }
    $OutputPath = [IO.Path]::ChangeExtension($source, $suffix)
}
$destination = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputPath)
if ([IO.Path]::GetExtension($destination) -ne '.json') {
    throw 'The output must be a .json file.'
}
if ((Test-Path -LiteralPath $destination) -and -not $Force) {
    throw "File already exists. Choose a new name or pass -Force to replace $destination"
}

$commands = '[{"command":"storage.get","params":{"plugin":"scale-marker"}},{"command":"document.inspect","params":{"timeline":"summary","measure":false,"bodies":false}}]'
$encoding = [Console]::OutputEncoding
try {
    [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
    $reply = $commands | & $SolidCraftCli run - --results --in $source --param-check strict
    if ($LASTEXITCODE) { throw 'SolidCraft could not read the design.' }
} finally {
    [Console]::OutputEncoding = $encoding
}
$data = ($reply -join [Environment]::NewLine) | ConvertFrom-Json
$records = $data[0].document.scales
$scales = foreach ($item in $data[1].timeline) {
    $key = [string] $item.id
    if ($records.$key -and (-not $Feature -or $item.id -eq $Feature)) {
        $records.$key
    }
}
if (-not $scales) { throw 'No matching saved scale. Check the feature ID and save the design with Scale Marker 0.5 or later.' }
# A feature request returns the same object as Scale JSON. Otherwise keep a
# stable array shape even when only one scale exists.
if ($Feature) {
    $json = ConvertTo-Json -InputObject $scales -Depth 32
} else {
    $json = ConvertTo-Json -InputObject @($scales) -Depth 32
}
$mode = if ($Force) { [IO.FileMode]::Create } else { [IO.FileMode]::CreateNew }
$stream = [IO.File]::Open($destination, $mode, [IO.FileAccess]::Write)
try {
    $bytes = [Text.Encoding]::UTF8.GetBytes($json + [Environment]::NewLine)
    $stream.Write($bytes, 0, $bytes.Length)
} finally {
    $stream.Dispose()
}
Write-Output $destination
