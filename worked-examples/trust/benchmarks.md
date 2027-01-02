# The published benchmarks: which ones does FieldCraft pass?

The well-known test problems of structural analysis, one by one: what the project checks on every change, what open pull requests add, what we ran ourselves, and what is missing. 2 January 2027, develop 24a0926a. AI-assisted.

**In one sentence:** of the 72 problems in the main lists, 23 are checked on every change, 10 more wait in open pull requests or in an issue, and 11 we ran now. All but one come out right. The other 28 need something FieldCraft can't do yet, or nobody has run them.

**One was wrong without a word:** heat over time (T3) with temperatures in °C. A curve on a temperature counts from −273 °C: 13 °C where 36.6 is right. Issue [#2424](https://github.com/tangency-labs/fieldcraft/issues/2424), a warning is in PR 2218. Until then, use K for such a step.

**In six tests the published target itself is off,** by 0.3 to 3 %. We found that by comparing with an exact solution. So a small difference from a benchmark is no proof of a fault, and a match is no proof of the last digit.

## The list

**yes**: checked on every change, in `tests/oracle` · **PR**: in an open pull request · **ours**: run on 2 January, on the fork branch [`claude/published-benchmarks`](https://github.com/Wookie1974/fieldcraft/tree/claude/published-benchmarks) · **—**: not checked

| Problem | | Result, or what is in the way |
|---|---|---|
| **NAFEMS, linear elastic** | | |
| LE1 elliptic membrane, LE10 thick plate | yes | |
| LE2 curved shell, LE3 half sphere, LE5 Z beam, LE7 pressure vessel | yes | |
| LE6 skew plate | yes | 2 % off, known: the target is for a plate without shear |
| LE11 cylinder, cone and sphere, heated | yes | also as a solid, in our tests |
| LE4 hyperbolic shell, LE8 and LE9 shells of revolution | — | possible: shells of revolution exist. Others miss LE8 by 4 to 6 % |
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
| 5R, 13R random; 21, 21H, 21T, 21R thick plate | — | possible |
| **NAFEMS, nonlinear** | | |
| NL1 yielding, stretched two ways | ours | within 1.3 %; the targets are up to 1 % high. Needs 50 increments per stretch: with one it is 18 % off |
| NL2 thick tube past yield | yes, alike | `plastic-thick-cylinder`, against theory |
| NL3, NL4 snap-through of bars | — | bars that move far: PR 1677 |
| NL5, NL6 beam rolled up and bent far | PR | 1683 with beams; with solids `nl-elastica-cantilever` is in |
| NL7 Lee's frame; 3DNLG-1 to 10, shells that move far | — | after PRs 1682 and 1683 |
| **NAFEMS, composites** | | |
| R0031/1 strip, R0031/3 sandwich | — | layered shells: #887. As a stack of solids possible |
| R0031/2 wound tube | ours | 7 of 8 targets within 0.8 %; the eighth is 3 % too high |
| **NAFEMS, cracks and creep** | — | FieldCraft has neither |
| **MacNeal and Harder** | | |
| Patch, straight, curved and twisted beam, roof, half sphere, thick tube | yes | six known misses, each with its cause |
| Rectangular plates | ours | within 0.5 %; one target is 1.6 % low |
| **Others** | | |
| Pinched cylinder, Cook's membrane (large strain), Hertz, sliding cylinders | yes | |
| Raasch's hook; Cook's membrane, small strain; contact benchmarks of NAFEMS (R0081, R0094) | — | Raasch needs shells that can turn about their normal, see #1077. For the contact tests we found no open source with the targets |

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

## Where the targets come from

- **NAFEMS:** the problems and targets as printed in the openly readable [Abaqus Benchmarks Guide, chapter 4](https://ceae-server.colorado.edu/v2016/books/bmk/ch04.html), which names the NAFEMS report for each. We took the problem and the target from it, and no result of any program. The NAFEMS reports themselves cost money; we have not seen them.
- **MacNeal and Harder 1985:** [an open scan](https://x2go-cdm.ing.unimo.it/_shared/Irons_patch_test/macneal1985proposed.pdf). **From memory and still to be read there:** the eight deflections of the rectangular plates. Four of them we summed again from Navier's series, and they are right.
- **What the project has already:** each case names its source in [`docs/oracle.md`](https://github.com/tangency-labs/fieldcraft/blob/develop/docs/oracle.md).

## Run it again

`c1.py` (heat and hot spot), `c2.py FV42 FV41 FV52 FV15`, `c3.py NL1 R2 MH` in [`bench`](bench): every element, two to four meshes, about three minutes. `make.py` writes the cases of the branch.
