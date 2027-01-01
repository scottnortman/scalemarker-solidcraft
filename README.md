# Scale Marker for SolidCraft

Pick a sketch line, arc or circle to emboss or engrave a scale on a flat face, cylinder or cone. Set separate intervals for minor ticks, major ticks and numbers.

**[Download Scale Marker 0.6.3](https://github.com/scottnortman/scalemarker-solidcraft/releases/download/v0.6.3/scale-marker-0.6.3.zip)** · [Install](#install-scale-marker) · [Create a scale](#create-a-scale) · [Models and JSON presets](examples/gallery/README.md)

![SolidCraft model of a steel vernier caliper with a graduated beam and a blue sliding scale](docs/gallery/vernier-caliper.png)

**Vernier caliper · 37.40 mm** &nbsp; [SolidCraft model](examples/gallery/vernier-caliper.sc) · [Beam preset](examples/gallery/beam.json) · [Vernier preset](examples/gallery/vernier.json)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/gallery/angle-table.png"><img src="docs/gallery/angle-table.png" alt="Full circular scale around a stepped bore on a square rotary plate"></a>
      <p><strong>Rotary plate</strong><br>
      Numbers mark every 5° around the bore. Try the <a href="presets/fixed-dial.json">720-tick preset</a> on a 116 mm radius circle.</p>
    </td>
    <td width="50%" valign="top">
      <a href="docs/gallery/vernier-detail.png"><img src="docs/gallery/vernier-detail.png" alt="The line labeled 4 on the sliding vernier aligns with the 53 mm tick on the beam"></a>
      <p><strong>Reading the vernier</strong><br>
      The sliding zero sits just past 37 mm. The line marked 4 aligns with 53 mm on the beam, adding 0.40 mm.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/gallery/pressure-gauge.png"><img src="docs/gallery/pressure-gauge.png" alt="Ivory pressure dial with a red needle pointing to 64 kPa and a red zone from 80 to 100 kPa"></a>
      <p><strong>Pressure gauge</strong><br>
      The 270° dial covers 0–100 kPa, with ticks every 2 kPa and numbers every 10 kPa.</p>
      <a href="examples/gallery/pressure-gauge.sc">Model</a> · <a href="examples/gallery/pressure-gauge.json">JSON preset</a>
    </td>
    <td width="50%" valign="top">
      <a href="docs/gallery/graduated-knob.png"><img src="docs/gallery/graduated-knob.png" alt="Blue fluted knob with recessed white graduations around its cylindrical wall and an orange index at 30"></a>
      <p><strong>Graduated knob</strong><br>
      A full turn has 100 divisions. Every fifth tick is long and every tenth has a number.</p>
      <a href="examples/gallery/graduated-knob.sc">Model</a> · <a href="examples/gallery/graduated-knob.json">JSON preset</a>
    </td>
  </tr>
</table>

## Install Scale Marker

1. Download [scale-marker-0.6.3.zip](https://github.com/scottnortman/scalemarker-solidcraft/releases/download/v0.6.3/scale-marker-0.6.3.zip). Keep the ZIP intact.
2. In SolidCraft 0.78.0 or later, open **Preferences → Plugins → Install plugin…** and select the downloaded ZIP.
3. For **presets**, choose a dedicated folder where Scale Marker can read and write JSON files.
4. Open a design and choose **Model → Plugins → Scale Marker → Create scale**.

### Optional downloads

| File | How to use it |
| --- | --- |
| [scale-marker-examples-0.6.3.tar.gz](https://github.com/scottnortman/scalemarker-solidcraft/releases/download/v0.6.3/scale-marker-examples-0.6.3.tar.gz) | Extract the [three gallery models and four presets](examples/gallery/README.md) to a new folder. Open a `.sc` file to edit its scales or copy a JSON file to your **presets** folder. |
| [fixed-dial.json](https://github.com/scottnortman/scalemarker-solidcraft/releases/download/v0.6.3/fixed-dial.json) | Save this preset directly in your **presets** folder, then [import it](#import-a-preset) on a circle with a 116 mm radius. |
| [angular-vernier.html](https://github.com/scottnortman/scalemarker-solidcraft/releases/download/v0.6.3/angular-vernier.html) | Download the [interactive demo](#angular-vernier) and open the file locally in a browser. |
| [windows-tools-0.6.3.tar.gz](https://github.com/scottnortman/scalemarker-solidcraft/releases/download/v0.6.3/windows-tools-0.6.3.tar.gz) | [Extract the Windows tools](docs/Windows-tools.md) to pick presets or export saved scales. These scripts run outside SolidCraft and require Windows PowerShell and the SolidCraft CLI. |
| [SHA256SUMS.txt](https://github.com/scottnortman/scalemarker-solidcraft/releases/download/v0.6.3/SHA256SUMS.txt) | Compare a download’s SHA-256 hash with the entry for its filename. In PowerShell, run `Get-FileHash .\scale-marker-0.6.3.zip` in your downloads folder. |

See the [changelog](CHANGELOG.md) for release notes.

## Create a scale

1. Draw the entire guide on a single face, clear of its edges and holes. Finish the sketch and make it visible. Construction geometry works too.
2. Open **Scale Marker → Create scale** and pick one line, circular arc or circle under **Sketch guide**. Check the detected body and surface under the picker.
3. Choose the guide position, length and spacings. A length of **0** uses the full guide. For a partial scale, enter the desired distance or sweep.
4. Expand **Tick geometry** to set the relief, depth and the length and width of each tick size. Under **Numbers**, choose **On major ticks**, **Start and stop only** or **Ticks only**. The start and stop values can be negative, fractional or decreasing.
5. For white markings, enter `#FFFFFF` under **Tick geometry → Marking color**. Any six-digit `#RRGGBB` color works. Blank uses the body finish. This sets the CAD appearance on tick and numeral tops or recessed floors. The surrounding face and side walls keep their finish. Assign printer filaments separately in your slicer.
6. Check **Preview** at the bottom of the form to see changes. Choose **Apply scale** to build the full relief. One Undo removes the entire operation. The generated sketch is hidden. Clear **Hide guide sketch after creation** to keep the source sketch visible.

Follow **Operations** at the bottom right. The bar shows the current step. It can pause while SolidCraft builds the relief on a dense dial. During coloring, the row shows how many marking faces are complete and updates after each batch. A number can have several faces. Use the row's cancel button to stop the run.

For a faster trial, leave **Marking color** blank. This skips the face lookup and coloring and keeps the relief geometry and the body finish. Use **Fast layout** to try different spacings or colors before applying the scale.

### Preview a scale

**Create scale** opens with **Preview** on when launched directly. After **Import JSON → Continue** or **Edit scale**, SolidCraft opens the populated form with **Preview** off. Click the **Preview** row near the bottom, just above **Restore defaults**. If the scrollbar covers the checkbox, click the label on the left. Use **Preview detail** near the top to choose what to display.

- **Fast layout** is the default. It shows every tick and number, using the selected color and simplified numerals on the surface. When **Marking color** is blank, the preview uses blue and the finished scale keeps the body finish. Use this view to check placement, direction and spacing. It leaves out relief depth and final checks such as whether the entire lettering fits on the face.
- **Exact relief** builds the actual emboss or cut in SolidCraft's preview colors. Use this for depth, font outlines and fit. Dense dials can take several minutes.

![SolidCraft rendering of the fast layout at the zero crossing of the 720-tick dial](docs/fixed-scale-preview.png)

The [SolidCraft preview](https://github.com/tangency-labs/solidcraft/blob/v0.78.0/docs/plugins.md#preview) runs on a temporary copy. **Apply scale** always builds and colors the final geometry. The preview mesh and detail setting stay out of the saved scale.

### Guide position

For an arc or circle on a **flat face**, choose which part of the ticks the guide controls. Reversing direction leaves these sides unchanged.

| Guide position | Ticks | Default number side |
| --- | --- | --- |
| **Outer edge** | Extend inward, with both outer corners on the guide | Inside |
| **Centerline** | Extend equally on both sides | Outside |
| **Inner edge** | Extend outward from the guide | Outside |

For example, on a 250 mm square plate a centered 124 mm radius circle leaves 1 mm at the four closest edges. A centered 4 mm tick extends 2 mm outward. Choose **Outer edge** to keep the scale on the plate. For an arc just outside a bore, choose **Inner edge**. Override the default under **Numbers → Number side** if needed. A manual choice stays in effect when the guide position changes.

For a **straight line** or **cylindrical or conical wall**, choose **Top of ticks**, **Centerline** or **Bottom of ticks**. Top is left of the line as drawn. On a round wall, use a concentric arc or circle in a cross section perpendicular to the axis. Top follows the positive sketch normal along the wall.

The plug-in checks the **whole guide**, even for a partial scale. A guide on two touching bodies is ambiguous. Move it to a single face. If the sketch is offset from the surface, place it on the surface. On a cone, match the radius at the height of the sketch. For example, halfway up a cone that tapers from a 30 mm radius to a 20 mm radius, draw a 25 mm radius guide. Leave room on the face for the ticks and numbers too.

## Spacing and starting position

The guide sets the units for scale length, tick spacing and number spacing automatically. Tick sizes, label dimensions and relief depth are physical lengths in millimeters.

| Guide | Length and spacing | Default major spacing | Default minor spacing |
| --- | --- | --- | --- |
| Line | Millimeters | 10 mm | 2 mm |
| Arc or circle | Degrees | 30° | 5° |

Length must be a whole multiple of major spacing. Minor spacing must divide major spacing evenly, or be zero to omit minor ticks. The dialog warns about uneven spacing and suggests a correction. The limit is 2,000 ticks per scale.

- **Line** starts at its first endpoint. **Reverse direction** starts at the other end.
- **Arc** follows the counterclockwise span reported by SolidCraft. Reverse starts at the opposite endpoint and travels clockwise.
- **Circle** starts at **Circle start angle**, measured from sketch +X toward +Y. Viewed from the front of the sketch, 0° is three o’clock and 90° is twelve o’clock. Reverse changes the travel direction and keeps that start point.

The two ends of an open scale are both marked. On a full circle the stop value shares the starting location. The plugin draws only the starting tick and number there, including in **Start and stop only** mode. Label values interpolate evenly across the span. **Decimal places** sets display precision, with trailing zeros removed.

### Major ticks every 5° with numbers every 15°

For a full circle, set **Major spacing** to **5°** and **Minor spacing** to **0**. Under **Numbers**, select **On major ticks**, set **Number spacing** to **15°**, and set **Start number** to **0** and **Stop number** to **360**. The dial has 72 major ticks and 24 numbers from 0 through 345. Use **1°** minor spacing to add four shorter ticks between each pair of major ticks.

![SolidCraft close-up of an outer-edge dial with two unnumbered major ticks between 0 and 15 and between 15 and 30](docs/number-spacing.png)

**Number spacing** follows the major spacing until you edit it. Choose a whole multiple of the major spacing. Numbers start at the first tick and keep their values from the full scale range. If the interval misses the last tick, the dialog warns you and leaves that tick unnumbered. For a full circle it warns about a shorter gap across the seam.

### Clockwise dial

For a dial numbered 0–360, choose a circle, set the start angle to 90° and enable **Reverse direction**. Use length 360°, major spacing 30°, minor spacing 5°, and numbers 0 through 360. This gives 72 ticks and 12 numbers, starting with 0 at the top and 90 on the right.

![A SolidCraft dial with 0 at the top and values increasing clockwise](docs/clockwise-dial.png)

### Straight ruler

For a line 80 mm long, use length 0, major spacing 10 mm, minor spacing 2 mm, and numbers 0 through 80. The result has 9 major and 32 minor ticks.

### Angular vernier

Download [angular-vernier.html](https://github.com/scottnortman/scalemarker-solidcraft/releases/download/v0.6.3/angular-vernier.html) and open it locally in a browser. The moving minute scale sits inside the fixed degree scale. Step through the readings in 1′ increments, toggle the matching ticks, or compare white line widths. Expand **Scale Marker settings** for the guide positions and spacings.

## Editing and rebuilding

1. Select **Scale** in the timeline or select its **Scale markings** sketch. Choose **Scale Marker → Edit scale**. A single saved scale can also be opened without selecting it. If there are several, select a saved scale in the list and choose **Continue**.
2. Check the **Editing feature** number. Adjust the settings and choose **Apply scale**. To remove a marking color, clear the color field. A change to the guide itself takes effect when you reapply the scale.
3. The plugin rebuilds at the original location in history and restores the history marker. The sketch and feature IDs stay the same. One Undo reverses the update. A failed update leaves the previous scale in place.

SolidCraft 0.78 reserves double-click for its native editor. Use the plug-in command for scale settings. It reads settings saved by Scale Marker 0.5.0 and later. Earlier scales have only native features. To adopt the new workflow for an earlier scale, keep a backup, remove the old markings and run **Create scale** again from its guide.

Keep the generated features together, unsuppressed and before the history marker. The guide must exist at the original scale position. Use a new scale for another body or to switch between a shallow conical wrap and a direct emboss. The stored settings describe the last plug-in operation. Direct edits to native features do not update them.

Flat faces, cylinders and steep cones use a **Scale markings** sketch and a **Scale** Emboss feature. Shallow cones use a temporary wrap cylinder and two conical limits to keep the depth normal to the face. The final **Scale** combine consumes the temporary bodies. The generated sketch uses native text on flats and cylinders and projected numeral outlines on cones.

## Save or reuse a configuration

### Import a preset

1. Save your JSON file directly in the **presets** folder chosen at installation. To try [fixed-dial.json](https://github.com/scottnortman/scalemarker-solidcraft/releases/download/v0.6.3/fixed-dial.json), finish a sketch with a **116 mm radius circle** on a flat face. Leave at least 7 mm outside the circle for the ticks, gap and numbers, plus clearance at the rim.
2. Select **Scale Marker → Import JSON**. Click **Preset file** and choose a name such as `fixed-dial.json`. Pick the new sketch guide, leave **Action** on **Review in Create scale**, and click **Continue**.
3. In **Create scale**, check **Preview** just above **Restore defaults**. Review the layout and zoom in to inspect the marks. Click **Apply scale** to create the new feature. Cancel leaves the design unchanged.

**Preset file** lists `fixed-dial.json` and up to 32 recent filenames, with the most recent choice first. Importing or exporting a preset remembers its name in your SolidCraft settings across designs. The list cannot detect a file you moved or deleted.

For another file you copied into the folder, use **Other filename…** and type just the filename. On Windows you can also extract the [optional Windows tools](docs/Windows-tools.md) and double-click `Choose-ScalePreset.cmd` **before** opening **Import JSON**. Select the file in the Windows Open dialog and click **Open**. It will be preselected the next time you open **Import JSON**. Cancel leaves the selection unchanged. Keep the launcher and `Choose-ScalePreset.ps1` together.

SolidCraft 0.79 supports a [dropdown in command dialogs](https://github.com/tangency-labs/solidcraft/blob/v0.79.0/docs/plugins.md#choices-the-hook-lists). Its folder browser cannot select individual files, and the [importer file picker](https://github.com/tangency-labs/solidcraft/blob/v0.79.0/docs/plugins.md#importers) opens a new design. That is why the Windows picker runs separately.

The fixed dial uses **Inner edge** with the numbers outside. Zero is at three o’clock and values increase counterclockwise. The 360° dial has 1° major ticks, 0.5° minor ticks and a number every 5° for 720 ticks and 72 numbers. Both tick sizes are 0.22 mm wide. The 2 mm numbers and ticks are recessed 0.20 mm and colored white.

### Export a preset

Select **Scale Marker → Export JSON**, choose an applied scale, give it a new name such as `dial-v2.json`, then click **Save JSON**. The file appears in the same **presets** folder. Use a different name for each revision. A duplicate filename is refused.

The JSON contains `format` (`scale-marker/1`), `units` and `params`. On a round guide `radius_mm` records the source radius for reference. The destination guide determines the actual radius and face. Use a line for millimeters and an arc or circle for degrees. Import always uses the new selection and discards any old guide and edit ID. Choose **Edit scale** to update an existing feature in place.

### View saved data or use a script

Each successful operation saves its JSON in the design. Save the `.sc` file to keep it. **Scale Marker → Scale JSON** lets you choose a saved scale. Leave **Action** on **Show JSON** and choose **Continue** to view the configuration. The JSON includes the feature IDs, target, guide units, mark counts, color and inputs under `params`.

To write a standalone JSON file on Windows, extract the [optional Windows tools](docs/Windows-tools.md) and open PowerShell in the extracted folder. The export script uses the SolidCraft CLI to read a saved design without changing it or granting the plugin folder access. Replace `.\dial.sc` with the path to your saved design.

```powershell
.\Export-ScaleConfig.ps1 .\dial.sc
.\Export-ScaleConfig.ps1 .\dial.sc .\fixed-scale.json -Feature 4
```

The first command writes an array to `dial.scales.json`. The second writes a single record for feature 4. Use your actual timeline ID. The script refuses to replace an existing file unless you pass `-Force`. **Import JSON** also accepts these earlier exports when the file contains one record. For a design with multiple scales, supply `-Feature`.

The [fixed outer scale](examples/fixed-scale.json) and [inner vernier](examples/inner-vernier.json) are exports from separate test designs with 116 mm and 115.6 mm reading radii. Both use 0.22 mm white lines recessed 0.3 mm. The fixed dial has 720 ticks and 72 numbers. The 14.5° vernier has 30 intervals and seven numbers. These radii leave room for the outer numbers on a 250 mm plate and maintain the demo's 0.4 mm gap.

For automation, call `export` with `{"scale":"4","file":"dial-v2.json"}` or call `import` with `file`, the destination `guide` and `"action":"show"`. Pass the returned `params` to `create`. Read the original record with `config` and a string ID such as `{"scale":"4"}`. To update the original, include the numeric `edit_id` equal to its `feature` in those parameters. The `edit` entry and the import review form require an interactive session.

## Build and test

For regular numbering, pass `labels: "major"` and set `label_spacing` in the guide units. Omit `label_spacing` to number every major tick. The `ends` and `none` modes ignore this field.

For scripts, use `alignment` values `outer`, `center` or `inner` on flat dials. The earlier values `top` and `bottom` still select the outer and inner ends respectively. Omit `label_side` to follow the guide position or pass `bottom` for inside and `top` for outside.

Scripts written for 0.1.0 should remove `face` and `units` from the entry parameters. Supply only `guide` for selection. For circular guides previously specified in millimeters, convert the length and spacings to degrees using `degrees = millimeters × 180 / (π × radius_mm)`.

The build uses Rust with the WebAssembly target, `wasm-tools`, `tar` and the SolidCraft CLI. Run these commands from PowerShell in the repository root.

```powershell
rustup target add wasm32-unknown-unknown
cargo install --locked wasm-tools --root target/tools
.\build.ps1
solidcraft-cli plugin test scale-marker --require-cases
.\tests\preview.ps1
.\tests\color.ps1
.\tests\presets.ps1
```

The build accepts `-WasmTools` and `-SolidCraftCli` for tools in other locations. It checks the plugin folder and the plugin ZIP with the SolidCraft CLI. The host tests use the example parts in `scale-marker/tests` in a scratch installation.

The build writes three archives to the local `Releases` folder.

- `scale-marker-0.6.3.zip` contains the manifest, icon, compiled WebAssembly component, `LICENSE` and `THIRD-PARTY-NOTICES.txt`.
- `scale-marker-examples-0.6.3.tar.gz` contains the three SolidCraft models, four JSON presets and `LICENSE`.
- `windows-tools-0.6.3.tar.gz` contains the preset picker, export script, [Windows tools guide](docs/Windows-tools.md) and `LICENSE`.

The color test checks a 45° arc, including Undo, Redo and a change to the scale with an unrelated face color on the same body. Run `.\tests\color.ps1 -Full` for a longer benchmark. It measures the create command on the [fixed dial](examples/fixed-scale.json) and checks all 914 recessed faces against the saved color assignments. Both tests use a new plate in the CLI and leave open designs alone.

## License

Scale Marker is released under the [MIT License](LICENSE).

The WIT interface is a subset of [SolidCraft’s plugin API](https://github.com/tangency-labs/solidcraft/blob/v0.78.0/crates/craft-plugin/wit/plugin.wit). See [the plugin guide](https://github.com/tangency-labs/solidcraft/blob/v0.78.0/docs/plugins.md) for host behavior and [the upstream MIT license](wit/LICENSE-MIT) for attribution. The plugin ZIP includes the interface and Rust dependency notices in `THIRD-PARTY-NOTICES.txt`.
