# The published benchmarks: which ones does FieldCraft pass?

> **In the official release v0.11.0:** ✔ works as written. LE4 to R0031/3 and the heat tests were run on it, with the same numbers. Its own list: 630 of 640 values met. [All pages](../release.md)

The well-known test problems of structural analysis, one by one: what the project checks on every change, what open pull requests add, what we ran ourselves, and what is missing. 2 January 2027, develop 24a0926a. AI-assisted.

**In one sentence:** of the 72 problems in the main lists, 23 are checked on every change, 10 more wait in open pull requests or in an issue, and 29 we ran ourselves. All but two come out right. Three more are old tests squared. Seven are left: shells and frames that move far, for which FieldCraft has no element yet, and cracks and creep.

**Flat shells are 3 % too soft in one of them,** Raasch's hook: a wide strip that is bent and twisted together. Bricks are right. It is a known fault ([#1077](https://github.com/tangency-labs/fieldcraft/issues/1077)), and it fades with the square of the thickness: +3.2, +0.9 and 0.0 % for 2, 1 and 0.5 in.

**One was wrong without a word:** heat over time (T3) with temperatures in °C. A curve on a temperature counts from −273 °C: 13 °C where 36.6 is right. Issue [#2424](https://github.com/tangency-labs/fieldcraft/issues/2424), a warning is in PR 2218. Until then, use K for such a step.

**In nine tests the published target itself is off,** by 0.3 to 7 %. We found that by comparing with an exact solution. So a small difference from a benchmark is no proof of a fault, and a match is no proof of the last digit.

## The list

**yes**: checked on every change, in `tests/oracle` · **PR**: in an open pull request · **ours**: run on 2 January, on the fork branch [`claude/published-benchmarks`](https://github.com/Wookie1974/fieldcraft/tree/claude/published-benchmarks) · **—**: not checked

| Problem | | Result, or what is in the way |
|---|---|---|
| **NAFEMS, linear elastic** | | |
| LE1 elliptic membrane, LE10 thick plate | yes | |
| LE2 curved shell, LE3 half sphere, LE5 Z beam, LE7 pressure vessel | yes | |
| LE6 skew plate | yes | 2 % off, known: the target is for a plate without shear |
| LE11 cylinder, cone and sphere, heated | yes | also as a solid, in our tests |
| LE4 hyperbolic shell | ours | −50.00 and 50.04 of −50 and 50 MPa |
| LE8 vessel with a dished end | ours | 87.9 MPa. **The target, 94.5, is 7 % high:** our own shell solution gives 87.9, the vessel as a solid 86.7 |
| LE9 branched shell | ours | −315 to −317 of −319.9 MPa; exact −318.6 for a shell that does not shear |
| **NAFEMS, heat** | | |
| T1 hot spot | ours | 50.6 of 50 MPa; 50.5 is right for a plate of this size |
| T2 radiation | ours | 927.0 of 927 K |
| T3 heat over time | ours | 36.60 of 36.60 °C in K; **13.4 in °C** |
| T4 convection | ours | 18.27 of 18.3 °C; exact 18.25 |
| **NAFEMS, natural frequencies** | | |
| FV2 double cross, FV32 tapered membrane | yes | |
| FV4 masses off the axis, FV5 deep beam | PR | 1951, ours, within 0.15 % |
| FV12, FV16 thin plates | PR | ready, issue #1517 asks how to treat targets that are up to 1 % high |
| FV15, FV22 slanted plates, thin and thick | ours | within 1 % of 11 targets, with 64 × 64 shells |
| FV41 free tube, FV42 hollow sphere | ours | within 0.05 %, but for one target that is 0.25 % low |
| FV52 solid plate on its edges | no test | **has no answer:** a solid held along a line gives way more with every finer mesh. The published values belong to one mesh, which we meet |
| **NAFEMS, forced vibration** | | |
| 5T beam, sudden load | yes | |
| 5H, 13H harmonic; 13T plate, sudden load; Test 51 | PR | 1951, ours; 13T against the exact solution |
| 21 thick plate | ours | eight frequencies within 1 % |
| 21H harmonic | ours | 59.9 mm; exact 60.0. The target, 58.33, counts one mode only |
| 21T sudden load | ours | 4.58 mm; exact 4.60, target 4.524 |
| 5R, 13R, 21R random | as 5H, 13H, 21H | they ask for the peak of the spectrum, and that is the harmonic answer squared: 58.33² = 3,402, published 3,402. *Random Vibration* gives the mean, not this peak |
| **NAFEMS, nonlinear** | | |
| NL1 yielding, stretched two ways | ours | within 1.3 %; the targets are up to 1 % high. Needs 50 increments per stretch: with one it is 18 % off |
| NL2 thick tube past yield | yes, alike | `plastic-thick-cylinder`, against theory |
| NL3 bar on springs | ours | all six loads equal to the last printed digit, with a bar of bricks on reference points |
| NL4 the same, falling back | ours | five of six points equal; of the sixth, the published rise of 41.95 is 3 % low, 43.39 by hand |
| NL5, NL6 beam rolled up and bent far | PR | 1683 with beams; with solids `nl-elastica-cantilever` is in |
| NL7 Lee's frame | ours | snaps at 18.56; published 18.552, exact 18.558. In bricks |
| 3DNLG-1 Z-shaped strip | ours | 143.20 to 143.27 mm in bricks; exact 143.15 without stretching |
| 3DNLG-4 narrow beam, sideways | ours | buckling load only: +0.2 % of theory with the finest shells. The textbook formula alone is 2.1 % low, because it forgets that the clamp stops warping |
| 3DNLG-5 curved bar | ours | all three movements within 0.1 % of the exact rod equations |
| 3DNLG-6 plate in shear | ours | buckling load only, on a plate of our own: 9.29 to 9.36, exact 9.325; clamped 14.64 to 14.80, exact 14.642 |
| 3DNLG-2, 3, 7, 8, 9, 10: shells and frames that move far | — | after PRs 1682 and 1683. **Their published targets are no proof:** the guide says NAFEMS computed them with a commercial program. So we use exact solutions, also for 1, 4, 5 and 6 |
| **NAFEMS, composites** | | |
| R0031/1 strip | ours | every ply a layer of bricks: −1.058 of −1.06 mm, 692 of 684 MPa, 4.2 of 4.1 MPa in shear |
| R0031/3 sandwich | ours | −0.1222 of −0.123 in, stresses within 1 %, in the middle of the face. Layered shells: #887 |
| R0031/2 wound tube | ours | 7 of 8 targets within 0.8 %; the eighth is 3 % too high |
| **NAFEMS, cracks and creep** | — | FieldCraft has neither |
| **MacNeal and Harder** | | |
| Patch, straight, curved and twisted beam, roof, half sphere, thick tube | yes | six known misses, each with its cause |
| Rectangular plates | ours | within 0.5 %; one target is 1.6 % low |
| **Others** | | |
| Pinched cylinder, Cook's membrane (large strain), Hertz, sliding cylinders | yes | |
| Raasch's hook | ours | bricks 5.02 of 5.020 in; **flat shells 5.18, 3 % too soft**, #1077 |
| Cook's membrane, small strain | ours | 23.96 to 23.97 of 23.96 with every second-order element and with `quad4` |
| Roller on a block (NAFEMS R0094, first test) | ours | 3,572 to 3,575 of 3,585 MPa with small movements. With large ones 2.8 % less: Hertz's formula is for small strains, and the gap falls in step with the pressure |
| The other contact tests of NAFEMS (R0081, R0094) | not checkable | no open source with their targets; searched three times. Not counted in the 72 |

## What the elements can do

From the problems we ran. How fine the mesh has to be for 1 %:

| | First order | Second order |
|---|---|---|
| Hot spot, stress beside it | `quad4` 8 along an eighth of the circle: 1 %. `tri3`: 4 % low | 8 |
| Heat over time | `hex8` 20 along the bar; `tet4` more than 20 | 5 to 10 |
| Free tube, five frequencies | `quad4` 64 along it; with *Incompatible modes* 16 | 16 |
| Slanted plates, five or six frequencies | `quad4` and `tri3` 64 along a side; 16 is up to 8 % high | not there yet |
| Very thin plates, deflection | `quad4` 8 to 16 along half the width; `tri3` 16 and more, up to 5 % low | not there yet |
| Wound tube, hoop stress | `quad4` more than 4 through a layer | 2 |

Nothing locked, not even at a thickness of 1/20,000 of the width. Today's version and our merged one give the same numbers to the last digit.

## Targets that are off

| Test | Published | Exact, or converged | How we know |
|---|---|---|---|
| R0031/2, winding at 25 mm, warm | 1,096 MPa | 1,062.4 | our own solution through both walls; it meets the seven others |
| FV42, fourth frequency | 2,111.7 Hz | 2,117.0 | closed formula of the hollow sphere; it meets the four others |
| MacNeal–Harder, clamped 2 × 10 plate, even load | 2.56 in | 2.604 | the clamped strip, q a⁴ / 384 D |
| NL1, last two stretches with hardening | 4.230 and 5.673 MPa | 4.189 and 5.623 | our own small steps of the same law |
| T1 | 50 MPa | 50.5 | the target is for an endless plate |
| FV15, as FV12 and FV16 | up to 1 % high | | see #1517 |

Added with the second round:

| Test | Published | Exact | How we know |
|---|---|---|---|
| LE8, hoop stress at D | 94.5 MPa | 87.9 | our own thin shell on the curved meridian, settled; as a solid 86.7. Or the drawing differs from the shape NAFEMS used: it says 36°, the arcs meet at 36.87° |
| 21H, amplitude | 58.33 mm | 60.01 | the series of the Mindlin plate. 58.33 is the static deflection / (2 × 0.02), the estimate with one mode |
| 21T, largest deflection | 4.524 mm | 4.601 | the same series |
| R0031/3, stresses | 34,449 and 13,350 psi | the same | but in the middle of the face. On its surface 35,581 and 13,895. The guide doesn't say where |

Added with the third round:

| Test | Published | Exact | How we know |
|---|---|---|---|
| NL4, last point, rise of the sprung end | 41.95 | 43.39 | two equations by hand; all other 17 values agree |
| Square plate in shear, clamped | 14.71 (quoted from memory) | 14.642 | our own series, settled to five digits |
| 3DNLG-1, first load | 80.42 mm | 79.43 as a bar, 75.60 as a wide plate | our own elastica; bricks with the same material give 78.4. Printed values of a program, not a target |

## Where the targets come from

- **NAFEMS:** the problems and targets as printed in the openly readable [Abaqus Benchmarks Guide, chapter 4](https://ceae-server.colorado.edu/v2016/books/bmk/ch04.html), which names the NAFEMS report for each. We took the problem and the target from it, and no result of any program. The NAFEMS reports themselves cost money; we have not seen them.
- **Third round:** Cook's 23.96 from papers that quote it; the roller from Hertz, its size from [an open description](https://doc.comsol.com/6.3/doc/com.comsol.help.models.sme.cylinder_roller_contact/models.sme.cylinder_roller_contact.pdf); plates in shear from our own series (`ritz.py`). Cook's source papers themselves we have not seen. Raasch's 5.020 is a converged solid printed in the guide; Knight's paper of 1997 we have not seen.
- **MacNeal and Harder 1985:** [an open scan](https://x2go-cdm.ing.unimo.it/_shared/Irons_patch_test/macneal1985proposed.pdf). **From memory and still to be read there:** the eight deflections of the rectangular plates. Four of them we summed again from Navier's series, and they are right.
- **What the project has already:** each case names its source in [`docs/oracle.md`](https://github.com/tangency-labs/fieldcraft/blob/develop/docs/oracle.md).

## Run it again

`c1.py` (heat and hot spot), `c2.py FV42 FV41 FV52 FV15`, `c3.py NL1 R2 MH` in [`bench`](bench): every element, two to four meshes, about three minutes. `c4.py` (shells of revolution), `c5.py` (thick plate), `c6.py` (laminates), `revshell.py` (our own shell of revolution, plain Python) and `le8solid.py` are the second round. Third round: `c7.py RAASCH RTHIN COOK LTB LTBL SHEAR`, `c8.py` (roller), `c9.py LEE BEND ZED NL3 NL4`, and our own exact solutions in plain Python with numpy: `lee.py` (frame), `rod.py` (bent and twisted bar), `ltb.py` (sideways buckling), `ritz.py` (plate in shear). `make.py`, `make2.py` and `make3.py` write the cases of the branch.
