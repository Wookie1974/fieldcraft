# Job: steel platform in thin-walled profiles

> **In the official release v0.11.0:** ◐ works with a change. The quick model with beams gives the same numbers. **Buckling in shells is refused**. [All pages](../release.md)

*Example report, written as for a client. The platform, its loads and its limits are ours. FieldCraft develop 816c2382
(December 2026). AI-assisted. It shows a way of working; it does not replace a check by the engineer who signs.*

## Result

**As first drawn, the platform does not pass. With three changes it does, for 45 kg more steel.**

It sways 35 mm where 20 are allowed, and its corners are overloaded. The changes: box columns 100 × 100 × 4 mm instead of 80 × 80 × 4, columns that run up to the deck with a plate inside, and stiffeners 100 mm high instead of 80. [How we got there](#from-not-met-to-a-design-that-passes)

![The design that passes](after.png)

*The design that passes, same load and colours as the first one below: blue 0 to red 180 MPa.*

**The first design:**

| Check | Value | Limit | Use |
|---|---|---|---|
| Deck plate between stiffeners, bending | 29 MPa | 235 MPa | 0.12 |
| Stiffener with the deck | 117 MPa | 235 MPa | 0.50 |
| Long edge beam, alone | 91 MPa | 235 MPa | 0.39 |
| Column, force and bending, enlarged by the sway | 208 MPa | 235 MPa | 0.89 |
| Column, buckling under force and bending | | | 0.93 |
| Deck between stiffeners, buckling | 5.8 times the load | 1 | met |
| Whole frame, critical factor | 4.3 | at least 3 | met, and the sway must be counted |
| Deck, sinking in the middle | 4 mm | 10 mm | 0.40 |
| **Sway** | **31 to 35 mm** | **20 mm** | **1.8** |
| Lowest frequency, sideways | 2.0 Hz | none given | people will feel it |

**And the corner** where beams and column meet: the model shows stresses above yield there. Right on the line they grow with every finer mesh and mean nothing, but 15 mm away
there are still 350 MPa. The thin wall of the column cannot take the push of the beam's flange. That is a fault of the design, not of the mesh.

![The shell model under load and sideways push](shells.png)

*Shell model, design load with the push to the right, von Mises stress, blue 0 to red 180 MPa, movement drawn 10 times too large.*

## From "not met" to a design that passes

**Three things had to change, and each has its own cure.** Look for what gives way, not for more steel everywhere.

| What failed | Why | Change | Steel |
|---|---|---|---|
| Sway, 35 mm of 20 | The columns bend; nine tenths of the sway by hand is theirs | Columns 100 × 100 × 4 mm. Twice as stiff for a quarter more weight | + 30 kg |
| Corner, 350 MPa beside the weld | The beam's lower flange pushes on a 4 mm wall with nothing behind it | The column runs up to the deck, the beams are welded against it, and an 8 mm plate inside it carries the flange through | + 3 kg for the plates |
| Stiffener, 0.98 in the quick model | There it bears alone, without the deck. In the real platform it has a factor of 2.0 | 100 × 8 mm. **Not needed**, but then the quick model passes too and nobody has to argue | + 12 kg |

The shell model went from 627 to 672 kg.

| Check | First design | **Changed design** | Limit |
|---|---|---|---|
| **Sway along x / y** | 35.3 / 35.0 mm | **16.4 / 16.0 mm** | 20 mm |
| **Corner, largest stress of any plate, 15 mm from the welds** | 350 MPa | **123 MPa** | 235 MPa |
| right at the welds, finest mesh | 612 MPa, growing | 167 MPa | 235 MPa |
| Stiffener with the deck | 117 MPa, factor 2.0 | 79 MPa, **factor 3.0** | 235 MPa |
| Stiffener in the quick model, alone | 239 MPa, factor 0.98 | 156 MPa, **factor 1.50** | |
| Column, from the forces of the quick model | 178 MPa, factor 1.32 | 131 MPa, **factor 1.80** | |
| Long and short edge beam, quick model | factors 2.8 and 3.9 | factors 3.1 and 4.6 | |
| Column, force and bending, enlarged by the sway, by hand | 208 MPa, use 0.89 | 137 MPa, use 0.58 | |
| Column, buckling, by hand | use 0.93 | use 0.57 | 1 |
| Frame, critical factor | 4.3 | 9.0 | at least 3 |
| Deck, critical factor | 5.8 | 6.6 | 1 |
| Deck, sinking in the middle | 3.9 mm | 2.8 mm | 10 mm |
| Lowest frequency, sideways | 2.0 Hz | 2.8 Hz | none given |

- **Wider columns alone are not enough.** We tried that first, with a plate on top of each column: 19.1 mm of sway on the coarse mesh, and the corner still gave way. Running the column through brought 17.4 mm, the plate inside 16.4.
- **Running the column through without the plate inside is worse at the corner:** 233 and 341 MPa on two meshes. The flange then pushes on the middle of a free wall. (Stress averaged at the nodes.)
- **The first buckling shape is now the deck, not the frame.** The frame leans at 9.0, the third shape. Look at the pictures before you take the first number for the sway.
- **The sway must still be counted,** because 9.0 is below 10. It adds 13 % to the sideways part. Even on the whole 167 MPa that would be 188 MPa.
- **Meshes:** 50, 25 and 15 mm for the corner. 15 mm from the welds it changes from 112 to 123 MPa from the second to the third.

![The corner of the design that passes, from below](corner-after.png)

*The corner from below, moved 10 times too far, blue 0 to red 180 MPa. The colours run from the beam into the column without a hot spot.*

**The columns once more, on 1 January 2027,** with the [sheet for hollow sections](../steel/README.md#square-rectangular-and-round-tubes) that gives the numbers of printed examples:

| Column, both ways of sway, moments about both axes | By hand, above | Sheet |
|---|---|---|
| First design, 80 × 80 × 4: strength, buckling | 0.89, 0.93 | 0.74, **0.85** |
| Changed design, 100 × 100 × 4: strength, buckling | 0.58, 0.57 | 0.48, **0.53** |

Nothing changes in the result. The sheet allows the whole section to yield, which a wall this thick may (class 1); the hand calculation stopped at the first fibre. It also has the rounded corners (area 3 % less) and the small moment from the deck the other way.

**Still to be checked before this is built:** the welds themselves, the foot plates and anchors, and the assumptions listed below.

## The platform and its loads

A deck of 3 × 2 m, 6 mm thick, on flat stiffeners 80 × 8 mm every 500 mm. Edge beams the size of an IPE 160. Four columns, cold-formed box 80 × 80 × 4 mm,
3 m high, hinged at the foot. The beams are welded stiffly to the columns, and there are no braces. Steel S235. About 600 kg.

| Load | Service | Design |
|---|---|---|
| Own weight | × 1.0 | × 1.35 |
| Load on the deck | 5 kN/m² | × 1.5 |
| Sideways, along x or y | 10 % of the deck load, 3 kN | × 1.5, plus the frame leaning by 1/230 |

**Assumed, to be confirmed by the client:** all loads; sway limit of height / 150; sinking limit of 10 mm; hinged feet.

**Not checked:** the corners, the foot plates and anchors, the welds, railings and stairs, wind, earthquake, load on half the deck only.

## The rules used

| Rule | Value | Read in |
|---|---|---|
| When sway counts | critical factor below 10; from 3 up the sideways forces may be enlarged by 1 / (1 − 1/factor) | [SteelConstruction.info](https://www.steelconstruction.info/Allowing_for_the_effects_of_deformed_frame_geometry) |
| Critical factor of a frame on hinged feet | exact, kh tan kh = 6 (I_beam / L) / (I_column / h) | Timoshenko and Gere, *Theory of Elastic Stability* |
| Plate pressed in its own plane | σ = k π² E / (12 (1 − ν²)) (t/b)² | Bryan 1891 |
| Section classes, reduced width, buckling curve c for cold-formed boxes, force with bending | EN 1993-1-1 and 1993-1-5 | for the columns printed in free books, seen on 1 January ([list](../steel/README.md#is-it-right)); for the deck **unchecked, from memory** |
| Yield 235 MPa, load factors 1.35 and 1.5 | EN 1993-1-1, EN 1990 | **unchecked, from memory** |

The 0.93 of the columns turns into "not met" when one of these values is off by about 7 %. With the 100 mm columns we recommend it does not, even at 20 %. What each value decides: [list](../code-values.md).

The columns' walls (17 times as wide as thick) and the stiffeners (10 times) are stocky. The deck is not: 83 times. It is pressed with 15 MPa at most, far below its buckling stress, so it
still works with its whole width.

## Two models, and a third

**First: the way one draws it.** The deck in shells, everything else in beams that share the deck's nodes. **Second: everything in shells**, each plate in its real place.
Half an hour against half a day.

**The third** is the first with every beam at its real depth. That needs the beam offset of #2259, on our fork branch `claude/beam-offset`, not in FieldCraft yet.

| | Beams on a shell deck | The same, beams at their depth | Everything in shells | By hand |
|---|---|---|---|---|
| Unknowns | 18,294 | 18,318 | 60,762 and 153,384 | |
| Sinking in the middle, on a stiffener | **11.1 mm** | **4.05 mm** | 3.9 and 4.0 mm | at most 5.5 mm |
| Sinking of the long edge beam | 3.15 mm | 1.82 mm | 1.72 mm | |
| Lowest frequency of the deck | 17.2 Hz | 27.2 Hz | 27 Hz | |
| Sway along x / y | 31.8 / 31.2 mm | 33.7 / 33.4 mm | 35.3 / 35.0 mm | 31.7 / 31.0 mm |
| Lowest frequency, x / y | 2.10 / 2.12 Hz | 2.04 / 2.05 Hz | 1.95 / 1.96 Hz | 2.15 / 2.17 Hz |
| Stiffener, largest stress | not shown | not shown | 112 and 117 MPa | 117 MPa |
| Column 200 mm below the beam, first order | from its forces only | from its forces only | 143 MPa | 154 MPa |
| **"Largest von Mises" of the solve** | **38 MPa** | 57 MPa, the deck at a corner | in the corner, not usable | |
| Critical factor of the frame | refused | refused | 4.43 and 4.28 | 4.63 and 4.70 exact for stiff corners, 5.52 by the simple formula |
| Critical factor of the deck | refused | refused | 5.95 and 5.81 | between 4.4 (hinged edges) and 8.0 (fixed edges) |

- **With the beams at their depth the quick model is good enough.** Sinking and the deck's frequency agree with the shell model within 2 %, the edge beam within 6 %, with an eighth of the
  unknowns. Its columns run up to the deck, 83 mm longer than between the feet and the beams' axis, which is part of its larger sway.
- **The shell model sways 11 % more than the hand calculation.** The columns stand on the thin lower flange, which gives way. The hand calculation takes the corner as rigid.
- **The deck helps the edge beams.** Together they are much stiffer than the beam alone, so the middle sinks less than by hand.
- **That help has a price.** The deck is then pressed in both directions, 13 MPa along the stiffeners and 6 MPa across. By hand we had first taken only the one along and got a factor
  of 9.3. The model gave 5.8, and with both directions the hand calculation fits.
- **The deck also bends the columns.** That was missing in our first hand calculation; the model's columns had more stress than ours. It is 1.1 kN·m, a fifth of the whole.

![The deck buckling between its stiffeners](buckle3.png)

*Third buckling shape, 5.8 times the design load: the deck between its stiffeners. The first two are the frame leaning along x and y.*

## Where a user is misled today

1. **The largest stress leaves the beams out.** The first model says 38 MPa and a safety factor of 6.2. The columns have 177 MPa and 1.3 by their own forces, before the sway is even
   counted. On develop nothing says that beams are not in it. [With the open pull requests](#the-same-with-the-beam-results-31-december-2026) the user is told, and sees the 1.3.
2. **The columns are drawn in orange.** That is also the colour of high stress in the legend, so a stress picture shows red-hot columns under a blue deck (below). By chance it is nearly right
   here. PR 1993 draws beams grey when a stress is shown.
3. **Beams sit in the middle of the deck.** A beam has no offset, so a stiffener under a plate loses three quarters of its stiffness and the deck sinks almost three times too far. It is on the safe side, but
   wrong. An offset repairs it (third model): #2259, part of #1306, finished on a fork branch. Until then: draw stiffeners as shells.
4. **A linear step says nothing about sway.** Here it is 28 % on the sideways part. Only *Buckling* tells, and it refuses beams (#694). Nonlinear steps refuse beams and shells, clearly and at once.

![The first model on develop: a blue deck on orange columns](beams.png)

*The first model on develop, same load, same colours for the stress. The orange is not a stress.*

**Which open pull requests change an answer?** We solved both models on develop and with 52 of our open pull requests merged. No solved number changes. What changes is what the user reads and
sees: PR 1956 (the warning, and the moments at the feet) and PR 1993 (the colour).

## The same with the beam results, 31 December 2026

The first model again, with all our ready pull requests and the four on beam results (#2319, #2320, #2326, #2327). Does a user now see the 1.3?

**Yes, with one more step.** The solve still ends with 38 MPa, and a contour of the safety factor still starts at 6.2: both are the deck's. Beside them now stands *949 beams are not included* (PR 1956),
in the result's warnings and in the legend. *Beam Stress*, then gives the second column:

| Members, largest of the load cases | Stress from force and bending | **With shear and torsion** | Yield over that | By hand, force and bending |
|---|---|---|---|---|
| Columns | 152 and −178 MPa | 178 MPa | **1.32** | 177 MPa |
| Long edge beams | ± 83 MPa | 83 MPa | 2.8 | 91 MPa for the beam alone |
| Short edge beams | ± 36 MPa | **60 MPa** | **3.9** | |
| Stiffeners | ± 239 MPa | 239 MPa | **0.98** | 117 MPa together with the deck |

**Corrected on 1 January 2027.** This table had a safety factor from *Beam Stress*. That factor left out shear and torsion, which is not safe: for the short edge beams it said 6.5, and it is 3.9, because the deck twists them. A shaft that only twists would have had an endless one.
We took the factor out of PR 2327. The columns do not change: their shear stress is 2 MPa. The third column is worked out from the members' forces in [`section.py`](section.py). PR 2377 by another contributor brings the whole stress into the program; [we checked it](https://github.com/tangency-labs/fieldcraft/pull/2377#pullrequestreview-6582837339) and found
box profiles 5 to 17 % too low in torsion, which they can cure.

- **The 0.98 of the stiffeners is true for this model and wrong for the platform.** Drawn on the deck's nodes, a stiffener bends alone, with as much tension as compression. In reality it works together with
  the deck. Before, nobody saw that; now the least factor of the whole frame points straight at it. The offset of #2259 is what repairs the model.
- For the edge beams it adds *Shear or torsion is large here*, because those are not in this stress. It is right: see the short ones in the table.
- So there is still no single number for the whole model. The person who reads only the solve's largest stress sees 38 MPa with a warning.

## The eight rules

Applied from [Before you trust a result](../trust/rules.md):

1. **Elements that bend:** quad4 shells carry bending; beams too.
2. **Layers:** no solids.
3. **Finer mesh:** 50 and 25 mm. Everything used here changes by less than 5 %.
4. **Reactions:** 52,982 N down and 4,729 N sideways, equal to the loads.
5. **Sharp corner:** yes, at the beam-to-column corners: 319 and 419 MPa. Not used.
6. **Reference temperature:** one material, no temperatures.
7. **Shell faces:** both faces and the middle were read; the deck differs by 5 MPa between them, the columns by 5 %.
8. **Yield and movement:** below yield apart from the corner, but the movement matters: that is the sway factor.

## What FieldCraft could not do here

| | Gap | Covered by |
|---|---|---|
| 1 | Stress in beams. We worked it out from the forces | PRs 2319, 2326 and 2327 bring force and bending, without a safety factor; PR 2377 of another contributor adds shear, torsion and the factor; PR 1956 warns beside the largest stress |
| 2 | *Buckling* with beams. Every frame has to be built from shells to get its critical factor | #694; the beam part has no pull request yet |
| 3 | Second-order forces of frames | #1308, PRs 1677 and 1683 for beams; #1307, PR 1682 for shells |
| 4 | Beams with an offset | #2259, fork branch `claude/beam-offset`, waits for a maintainer |
| 5 | Section classes and the member check | no issue |
| 6 | Load combinations, limits in one table, a report | #1779, #1783, #1732 |

[The gaps of all jobs, ranked](../gaps.md)

## Run it

`python3 hand.py` prints the hand calculation. `FC=target/ci/fieldcraft-cli python3 job.py beams 50` and `job.py shells 25` solve the two models; `job.py offset 50` needs the branch `claude/beam-offset`. `picture.py` draws the pictures, `peak.py 25` lists the stress at the corner. Put `DESIGN=after` in front of any of them for the changed design.
