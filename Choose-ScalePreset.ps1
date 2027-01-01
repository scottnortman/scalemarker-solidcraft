# Select a JSON file for the next Import JSON dialog. Use the installed
# plugin and its existing grant, never read a preset with PowerShell.
[CmdletBinding()]
param(
    [string] $Path,
    [string] $PluginsDir = (Join-Path $env:LOCALAPPDATA 'SolidCraft\plugins'),
    [string] $SolidCraftCli = 'solidcraft-cli'
)

$ErrorActionPreference = 'Stop'
function Invoke-PresetCommand([string] $Command, [hashtable] $Inputs) {
    $step = @{command=$Command;params=$Inputs}
    $raw = ConvertTo-Json -InputObject @($step) -Depth 8 -Compress |
        & $SolidCraftCli --plugins-dir $PluginsDir --keep-plugin-approvals run - --results --param-check strict
    if ($LASTEXITCODE) { throw "SolidCraft could not run $Command." }
    return ($raw -join [Environment]::NewLine) | ConvertFrom-Json
}

$consoleEncoding = [Console]::OutputEncoding
$OutputEncoding = [Text.UTF8Encoding]::new($false)
try {
    [Console]::OutputEncoding = $OutputEncoding
    $grants = (Invoke-PresetCommand 'plugin.grants' @{}).grants
    $grant = $grants | Where-Object { $_.id -eq 'scale-marker' -and $_.status -eq 'current' }
    $folder = ($grant.folders | Where-Object { $_.name -eq 'presets' -and $_.read }).folder
    if (!$folder) { throw 'Install Scale Marker with read access to the presets folder first.' }
    $root = [IO.DirectoryInfo]::new($folder).FullName.TrimEnd('\')

    if (!$Path) {
        Add-Type -AssemblyName System.Windows.Forms
        $picker = [Windows.Forms.OpenFileDialog]::new()
        try {
            $picker.Title = 'Choose a preset for Scale Marker - Import JSON'
            $picker.Filter = 'Scale Marker presets (*.json)|*.json'
            $picker.InitialDirectory = $root
            $picker.RestoreDirectory = $true
            $picker.DereferenceLinks = $false
            if ($picker.ShowDialog() -ne [Windows.Forms.DialogResult]::OK) { return }
            $Path = $picker.FileName
        } finally {
            $picker.Dispose()
        }
    }

    $file = [IO.FileInfo]::new($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Path))
    if ($file.DirectoryName.TrimEnd('\') -ne $root -or $file.Extension -ne '.json' -or
        !$file.Exists -or ($file.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw "Choose a JSON file directly inside $root."
    }
    $result = Invoke-PresetCommand 'plugin.run' @{
        path = Join-Path $PluginsDir 'scale-marker'
        approval = $grant.package_hash
        entry = 'choose-preset'
        params = @{file=$file.Name}
    }
    if ($result.result.selected -cne $file.Name) { throw 'SolidCraft did not select the requested preset.' }
    Write-Output $result.result.selected
} finally {
    [Console]::OutputEncoding = $consoleEncoding
}
