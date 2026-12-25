# Comparing a solve with a test

A table of values measured on the real part, read from a CSV file and kept with the model, beside
the same places and quantities of a solved step: measured, calculated, the difference, and the
difference over the measurement's uncertainty.

| | |
|---|---|
| **Commands** | `model.test_data.import`, `model.test_data.delete`; `results.test_data`; `model.rename` with `"kind": "test_data"` |
| **Code** | `crates/engine/src/cmd/test_data.rs` (file, comparison), `crates/model/src/test_data.rs` (the stored table), `crates/io/src/csv.rs` (delimited text) |
| **Verified by** | `crates/engine/src/cmd/test_data/tests.rs`: a pulled bar with values a known amount off, points on Lamé's tube off a coarse mesh, values without a match, bad files |

FieldCraft lists numbers. Whether a model is good enough for its purpose is the engineer's to say.

## Synopsis

```text
name;gauge;angle;x [mm];y [mm];z [mm];quantity;value;unit;uncertainty;step
SG 1 / 0°;SG1;0;;;;;490,0;µm/m;5;Load
SG 1 / 90°;SG1;90;;;;;-152;µm/m;5;Load
LVDT tip;;;100;5;20;displacement_z;-0,247;mm;0,002;Load
```

```json
[
  {"command": "model.test_data.import", "params": {"name": "Run4", "path": "run4.csv"}},
  {"command": "results.test_data", "params": {"name": "Run4"}}
]
```

## The file

A header row, then a row per value; the columns come in any order. Commas, semicolons and tabs
separate them, and decimal points and commas are both read.

| Column | Meaning |
|---|---|
| `name` | What the test calls the value; its own in the table. Required |
| `value` | The measured value. Required |
| `gauge` | A [virtual strain gauge](strain-gauges.md) of the model: the value is its strain |
| `angle` | The grid of a rosette, in degrees |
| `x`, `y`, `z` | Where it was measured, for a value without a gauge |
| `quantity` | A `results.contour` id such as `displacement_z`, `temperature` or `stress_xx`, for a value at a point |
| `unit` | The value's unit. A strain takes µm/m (also um/m, µε, microstrain), mm/m, % or none |
| `uncertainty` | The measurement's uncertainty, in the value's unit |
| `step` | The step it belongs to; the one asked for when empty |
| `note`, `comment` | For you; not kept |

A unit can stand in the header instead: `x [mm]`, `value [µm/m]`. A number without one is in the
display system's unit, a strain in plain numbers. A file with an unknown column, a repeated name, a
unit that does not fit its quantity or a bad number is refused whole, with its line.

## The comparison

- A **gauge** reads as it always does: the mean strain over its grid.
- A **point** is read in the solid element that holds it, with that element's shape functions, else
  at the nearest point of the mesh's surface. Sensors sit on the design's surface, which a coarse
  mesh of a round face cuts short of; `distance` says by how much. A point farther away than
  `tolerance` (1 % of the mesh's diagonal when left out) is outside the part.
- `difference` is calculated − measured, `relative` that over |measured|, and `normalised` that over
  the uncertainty. A size above 1 means that they differ by more than the uncertainty given.
- Repeated readings of one gauge are rows of their own, each with its name, in one table or in a table
  per run. A table read again under its name with `replace` takes the old one's place.
- `summary` has, per quantity, the mean difference, the largest one with its sign, and the spread
  s = √(Σ (dᵢ − d̄)² / (n − 1)). Each value counts once: three readings on two specimens are three, not
  two. A mean of 0 can hide differences that cancel; the largest does not. A
  mean far from 0 with a small spread points to one cause for all sensors, such as the load or the
  stiffness; a large spread to the sensors or their places.
- A value that cannot be compared stays in the list with its `reason`, and does not enter the summary.
- Temperatures differ by steps; they have no relative difference, as it would depend on the unit's zero.

The comparison is made anew each time, with the gauge as it stands in the model. A gauge that is turned
or moved after the import is read in its new place, so check the table still belongs to it.

A stale result is not compared. Not covered yet: runs and specimens as groups of their own, measured
mode shapes, histories over time, and quantities in a named coordinate system.

## References

- Joint Committee for Guides in Metrology, *JCGM 100: Guide to the Expression of Uncertainty in
  Measurement*, 2008 (mean, experimental standard deviation, §4.2).
