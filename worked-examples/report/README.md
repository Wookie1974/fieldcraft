# A report for the client, with the checks a reviewer looks for

> **In the official release v0.11.0:** ✔ works as written. Written for it. [All pages](../release.md)

- **[The empty template](template.md).** Ten sections, two to four pages when filled in.
- **[Filled in: the lifting bracket](bracket.md)**, a job we already had, in bricks.
- **[Filled in: a sheet-metal machine cover](../job-cover/README.md)**, a new job from the STEP file on, in shells and bricks.
- **[Filled in: a milled motor bracket](../job-motor/README.md)**, from the STEP file on, in tetrahedra, with own frequency and fatigue.

Everything was done with the official release, FieldCraft v0.11.0. AI-assisted. **A report is a proof only when a second engineer has checked it.**

## What FieldCraft gives you, and what you write

**The release has no report.** It gives pictures and number tables. An open change by another contributor ([#1898](https://github.com/tangency-labs/fieldcraft/pull/1898)) will write one: the version, a fingerprint of the CAD file, materials, supports, loads, mesh, largest values with their place, balance of forces, warnings, and pictures you add. When it is in a release, sections 4, 5 and half of 6 come from there. We have read about it, not tried it.

It will not write the other half, and that half is what a reviewer asks for: what the part is for, where a limit comes from, what was left out of the model, the second mesh, the calculation by hand, and what nobody has checked.

| Section | Where the numbers are in v0.11.0 |
|---|---|
| 1 Result, picture | Results workspace, Export tab, *Save Image*. It has no colour scale: take a picture of the whole window too, or write the range into the caption |
| 3 Mass | a step with a *Gravity* load: reaction / 9,810 mm/s² = tonnes ([how](../runway/README.md#build-it-in-the-app)) |
| 4 Materials, 5 loads | by hand from the *Browser*; click an entry to see its values |
| 5 Balance | Evaluate tab, *Reactions*; or *Export* as a CSV file for the table |
| 6 Mesh | the *Browser* counts the elements; for the nodes press Ctrl+K and type *Model Info*. For the second mesh save the model under a new name first |
| 7 By hand | your sheet |
| 8 Warnings | *Activity* on the right, after every solve |

## Three rules for a report that survives a review

1. **The result stands first,** with the use of every limit, and it says "not fit" when it is not.
2. **No value without its source.** "From memory" is an honest source, and it tells the reviewer where to look.
3. **A value that does not settle with a finer mesh is not printed as a result.** Say where it is and why it is not used.
