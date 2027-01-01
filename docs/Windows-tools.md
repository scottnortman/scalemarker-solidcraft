# Scale Marker tools for Windows

Extract this ZIP into a folder of your choice. Keep the scripts together. They use Windows PowerShell and the SolidCraft CLI. Install the separate `scale-marker-0.6.2.zip` in SolidCraft first.

## Choose a JSON file

1. Put a preset such as `fixed-dial.json` directly in the folder you approved when installing Scale Marker.
2. Double-click `Choose-ScalePreset.cmd` and open the JSON file. Cancel keeps your previous choice.
3. Open **Scale Marker → Import JSON** in SolidCraft. The file is preselected. Choose your sketch guide and click **Continue**.

The picker saves only the filename in your Scale Marker settings. It uses the existing folder approval. It does not open or edit the design.

## Export from a saved design

Run the following in PowerShell from the extracted folder. Replace the paths and feature ID with your own.

```powershell
.\Export-ScaleConfig.ps1 .\part.sc .\my-scale.json -Feature 4
```

Omit `-Feature` to export all saved scales as an array. Import JSON accepts a single scale or an array containing one scale. Existing files are preserved unless you pass `-Force`.

[Scale Marker documentation](https://github.com/scottnortman/scalemarker-solidcraft#save-or-reuse-a-configuration)
