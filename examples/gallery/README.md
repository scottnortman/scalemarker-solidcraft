# Scale Marker example files

[Download all three models and four presets](https://github.com/scottnortman/scalemarker-solidcraft/releases/download/v0.6.3/scale-marker-examples-0.6.3.tar.gz) and extract the archive to a new folder, or choose individual files below.

These static models were made in SolidCraft 0.79.0 with Scale Marker 0.6.2. The ticks and numbers are editable features. The jaws, needle and knob stay in the positions shown.

| SolidCraft model | JSON presets | Sketch guide |
| --- | --- | --- |
| [Vernier caliper](vernier-caliper.sc) | [Beam](beam.json) · [Vernier](vernier.json) | Two parallel lines, 130 mm and 39 mm |
| [Pressure gauge](pressure-gauge.sc) | [Dial](pressure-gauge.json) | A 45 mm radius circle on the flat dial |
| [Graduated knob](graduated-knob.sc) | [Drum](graduated-knob.json) | A 29.95 mm radius circle on the cylinder |

On GitHub, open a file above and choose **Download raw file**. To change a scale, open the `.sc` file in SolidCraft, select its **Scale** feature in the timeline and choose **Scale Marker → Edit scale**. Each model also includes the **Studio** render setup used for the gallery.

To reuse the markings on another part, put the JSON file in your [presets folder](../../README.md#import-a-preset). Choose **Scale Marker → Import JSON** and pick a guide on your part. The presets contain only the scale settings. The instrument bodies, pointers and colored bands are in the models.

## Read the caliper

![Straight-on view of the two scales with the vernier zero between 37 and 38 mm](../../docs/gallery/vernier-reading.png)

1. Find the orange pointer. The last whole millimeter to the left of the sliding zero is **37 mm**.
2. Look for the pair of ticks that line up. The eighth division after zero, labeled **4**, meets the **53 mm** tick on the beam.
3. The vernier spans 39 mm in 20 divisions. Each division is 1.95 mm, or 0.05 mm short of two beam intervals. The reading is **37 mm + 8 × 0.05 mm = 37.40 mm**.

To recreate the layout, draw both lines from left to right. The beam uses **Bottom of ticks** and the vernier uses **Top of ticks**, so their tick ends face one another.

## Set up the round scales

- **[Pressure gauge](../../docs/gallery/pressure-gauge.png)** starts at 225° and sweeps clockwise through 270°. A tick every 5.4° gives 50 intervals of 2 kPa. Numbers every 27° mark 10 kPa steps. The needle points to 64 kPa.
- **[Graduated knob](../../docs/gallery/graduated-knob.png)** uses a sketch perpendicular to the shaft, 0.85 mm above the bottom of the drum. Ticks run up the wall from the circle. A 162° start angle puts 30 at the front index. The 3.6° spacing makes 100 divisions, with a single zero where the ends meet.

For a layout like the [rotary plate in the gallery](../../docs/gallery/angle-table.png), try the [fixed dial preset](../../presets/fixed-dial.json) on a flat face. Allow at least 7 mm beyond a 116 mm radius circle for the ticks and numbers, plus clearance at the rim.
