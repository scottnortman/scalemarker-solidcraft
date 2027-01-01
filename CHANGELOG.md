# Changelog

## [0.6.3](https://github.com/scottnortman/scalemarker-solidcraft/releases/tag/v0.6.3) — 2027-01-01

Explore the [gallery](README.md) and [download the examples](https://github.com/scottnortman/scalemarker-solidcraft/releases/download/v0.6.3/scale-marker-examples-0.6.3.tar.gz) to try Scale Marker on a vernier caliper, a pressure gauge and a graduated knob.

- Open any of the three SolidCraft models and use **Edit scale** to change its markings. The [example guide](examples/gallery/README.md) explains the 37.40 mm vernier reading and the two circular layouts.
- Import the four JSON presets to reuse the beam, vernier, dial or drum settings on your own parts.

The plug-in behavior and permissions are unchanged from 0.6.2.

## [0.6.2](https://github.com/scottnortman/scalemarker-solidcraft/releases/tag/v0.6.2) — 2027-01-01

First public release of Scale Marker for SolidCraft.

- Pick a sketch line, arc or circle to place raised or recessed graduations. Scale Marker infers the target face and uses millimeters for lines and degrees for arcs and circles.
- Place a flat dial on its inner edge, centerline or outer edge. On a cylinder or cone, use a concentric arc or circle.
- Set the major tick spacing, minor tick spacing and number spacing independently. For example, mark every 5° and print a number every 15°.
- Preview the layout, choose the marking color and edit an applied scale through **Edit scale**.
- Export settings to JSON and reuse them on another guide. **Import JSON** remembers recent filenames. An optional Windows picker preselects a file for the next import.

The [fixed dial preset](presets/fixed-dial.json) uses a 116 mm guide radius, 720 ticks and 72 numbers. The [vernier demo](docs/angular-vernier.html) shows the moving scale on the inner diameter.

### Installation notes

Install `scale-marker-0.6.2.zip` in SolidCraft 0.78.0 or later and choose a dedicated presets folder. On import or edit, turn on **Preview** at the bottom of the populated form. For dense scales, use **Fast layout** while adjusting the settings. **Exact relief** can take several minutes.
