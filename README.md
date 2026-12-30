# Scale Marker for SolidCraft

Scale Marker creates raised or recessed graduations on a flat face, cylinder or cone. Run **Model → Plugins → Scale Marker** with a design open. To install a build on another machine, use **Preferences → Plugins → Install plugin…** and select `Releases/scale-marker-0.1.0.zip`. The plugin targets SolidCraft 0.78.0 or newer.

## Create a scale

1. Finish the sketch and make it visible. Construction curves work too.
2. Open **Scale Marker**, pick one curve under **Sketch guide**, then click **Target face** and pick the face to mark.
3. Choose the guide position, units, length and spacings. A length of **0** uses the full guide. For a partial scale, enter the desired length or sweep.
4. Set the relief, depth and the length and width of each tick size. Choose **Every major tick**, **Start and stop only** or **Ticks only**. The start and stop values can be negative, fractional or decreasing.
5. Check the preview and choose **Create scale**. One Undo removes the entire operation. The generated sketch is hidden. Clear **Hide guide sketch after creation** to keep the source sketch visible.

| Target | Sketch guide | What “top” means |
| --- | --- | --- |
| Flat face | Line on a parallel sketch plane | Left of the line when traveling from its original start to end |
| Flat dial | Arc or circle on a parallel sketch plane | Away from the center |
| Cylindrical or conical wall | Concentric arc or circle in a cross section perpendicular to the axis | Along the positive sketch normal, following the slope on a cone |

**Top of ticks** puts each upper end on the guide. **Bottom of ticks** puts each lower end on it. **Centerline** centers each tick individually. Reversing numbering preserves those sides. On a round wall the sketch plane sets the height. The wall radius there determines the physical spacing, even when the construction circle has a different radius.

## Spacing and starting position

A straight scale uses millimeters. An arc or circle can use either millimeters measured along the curve or degrees. Length must be a whole multiple of major spacing. Minor spacing must divide major spacing evenly, or be zero to omit minor ticks. The dialog warns about uneven spacing and suggests a correction. The limit is 2,000 ticks per scale.

- **Line** starts at its first endpoint. **Reverse direction** starts at the other end.
- **Arc** follows the counterclockwise span reported by SolidCraft. Reverse starts at the opposite endpoint and travels clockwise.
- **Circle** starts at **Circle start angle**, measured from sketch +X toward +Y. Viewed from the front of the sketch, 0° is three o’clock and 90° is twelve o’clock. Reverse changes the travel direction and keeps that start point.

The two ends of an open scale are both marked. On a full circle the stop value shares the starting location. The plugin draws only the starting tick and number there, including in **Start and stop only** mode. Label values interpolate evenly across the span. **Decimal places** sets display precision, with trailing zeros removed.

### Clockwise dial

For a dial numbered 0–360, choose a circle, set the start angle to 90°, enable **Reverse direction**, and choose degrees. Use length 360°, major spacing 30°, minor spacing 5°, and numbers 0 through 360. This gives 72 ticks and 12 numbers, starting with 0 at the top and 90 on the right.

![A SolidCraft dial with 0 at the top and values increasing clockwise](docs/clockwise-dial.png)

### Straight ruler

For a line 80 mm long, use length 0, major spacing 10 mm, minor spacing 2 mm, and numbers 0 through 80. The result has 9 major and 32 minor ticks.

## Editing and rebuilding

The plugin takes the guide geometry at creation time. To change spacing or follow an edited guide, undo or remove the previous scale features, show the guide in the Browser and run Scale Marker again.

Flat faces, cylinders and steep cones use a **Scale markings** sketch and a **Scale** Emboss feature. Shallow cones use a temporary wrap cylinder and two conical limits to keep the depth normal to the face. The final **Scale** combine consumes the temporary bodies. The generated sketch uses native text on flats and cylinders and projected numeral outlines on cones.

## Build and test

Use Rust with the WebAssembly target, `wasm-tools` and the SolidCraft CLI. From PowerShell in this repository, install missing prerequisites and build with

```powershell
rustup target add wasm32-unknown-unknown
cargo install --locked wasm-tools --root target/tools
.\build.ps1
solidcraft-cli plugin test scale-marker --require-cases
```

The build accepts `-WasmTools` and `-SolidCraftCli` for tools in other locations. It checks both the plugin folder and the ZIP. The host tests use the example parts in `scale-marker/tests` in a scratch installation. The release archive includes the manifest, icon and compiled WebAssembly component.

The WIT interface is a subset of [SolidCraft’s plugin API](https://github.com/tangency-labs/solidcraft/blob/v0.78.0/crates/craft-plugin/wit/plugin.wit). See [the plugin guide](https://github.com/tangency-labs/solidcraft/blob/v0.78.0/docs/plugins.md) for host behavior and [the upstream license](wit/LICENSE-MIT) for attribution.
