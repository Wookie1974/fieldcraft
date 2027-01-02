# Job: a coupling hub shrunk on a motor shaft

> **In the official release v0.11.0:** ◐ works with a change. The press fit as written. The torque until it slips needs PR 2140 and 2153. [All pages](../release.md)

*Example report, written as for a client. The parts and the loads are ours. FieldCraft develop f849ffb0 (31 December 2026), and where it says so our branch
[`claude/all-ready-check`](https://github.com/Wookie1974/fieldcraft/tree/claude/all-ready-check) with all our open pull requests. AI-assisted. It shows a way of working; it does not replace a check by the engineer who signs.*

## Result

**The fit H7/s6 on the drawing is a little too loose. Take H7/t6.** With the loosest parts the hub would slip at 1.10 kN m; 0.8 kN m with a factor of 1.5 asks for 1.20.

| Shaft 60 mm, hub 110 mm, 60 mm long | Needed | H7/s6 (drawing) | **H7/t6** | H7/u6 |
|---|---|---|---|---|
| Loosest parts: the hub slips at | 1.20 kN m | **1.10 kN m** | 1.86 | 3.09 |
| Tightest parts: von Mises stress in the bore | below 355 MPa | 209 MPa | 249 | 313 |

**And let the shaft get 4 mm thinner right outside the hub.** If it stays 60 mm, the pressure at the hub's end has no limit in theory, and that is where such shafts crack. With the step it is 1.4 times the pressure in the middle.

**What can be signed:** the torque at which the hub slips, for a friction of 0.14, and the stress in the middle of the hub. By hand and in the full model they agree within 1 %.

**What cannot be signed yet:** the friction itself, and fatigue of the shaft at the hub's end. At 0.8 kN m the first 25 mm of the hub already creep by up to 3 thousandths of a mm at every start. That wears the shaft
(fretting) and needs its own check.

| Value | Source |
|---|---|
| Limits of 60 mm: H7 0 to +30, s6 +53 to +72, t6 +66 to +85, u6 +87 to +106 thousandths | ISO 286-2, from memory, **unchecked** |
| Loss when the rough peaks are pressed flat: 0.4 (Rz + Rz), here 4 thousandths | DIN 7190-1:2017, from its published summary. The 2001 edition had 0.8, which would cost another 4. **Unchecked** |
| Friction 0.14, joined warm and dry | a usual handbook value, **unchecked**; the tests below found 0.17 to 0.22 |
| Yield stress 355 MPa, factor 1.5 | ours |

## Step 1: is the pressure right? The exact solution

For a shaft exactly as long as the hub, Lamé's formula for thick rings is exact. An interference of 0.05 mm:

| | Exact | FieldCraft, elements 2 mm | 0.125 mm |
|---|---|---|---|
| Pressure | 61.47 MPa | 61.46 | 61.45 |
| Hoop stress in the bore | 113.5 MPa | 116.5 | 113.6 |
| Von Mises stress in the bore | 153.8 MPa | 150.4 | 153.5 |

**How the interference is put in.** FieldCraft has no press fit yet (#1780, PR 1799 by maxwxyz). A cold hub does the same. Give the hub's material an expansion of zero along the shaft, `[α, 0, α]` in a slice with y along the shaft; otherwise the
hub also gets shorter and drags on the shaft.

## Step 2: the peak at the end of the hub is not a result

A real shaft goes on beyond the hub, and stiffens it there. With the same interference:

| Elements at the hub's end | Pressure in the middle | at the end | compared with the line above |
|---|---|---|---|
| 2 mm | 60.7 MPa | 113 MPa | |
| 1 mm | 60.6 | 132 | × 1.164 |
| 0.5 mm | 60.6 | 152 | × 1.151 |
| 0.25 mm | 60.6 | 177 | × 1.163 |
| 0.125 mm | 60.7 | 206 | × 1.167 |

![Pressure along the hub](pressure.svg)

- **It never settles.** Each finer mesh gives more. Theory says so too: near a square edge the pressure grows as the distance to the power of −0.226, so half the element size must multiply it by 1.170. `hand.py` derives that number without a mesh. The
  model does exactly what the theory of a perfectly sharp edge demands, and no real edge is perfectly sharp.
- **So do not report a number for the end.** What can be reported: from 6 mm inwards the pressure is within 3 % of the formula, and the average is 2 % above it. The hub slips no earlier than the formula says.
- **What helps in the real part:** with a shaft 2 mm thinner outside the hub the end settles at 99 MPa, with 4 mm at 86. Those are results, since two finer meshes no longer change them. The corner of that step needs a radius of its own.

## Step 3: a measured shrink fit

McMillan, Hendry, Woolley and Pavier, [*Measurement of Partial Slip at the Interface of a Shrink Fit Assembly under Axial Load*](https://doi.org/10.1007/s11340-017-0359-y), Experimental Mechanics 58 (2018), open access. They pulled a 40 mm
shaft out of a 100 mm hub and measured through small holes how far the two surfaces had slipped. Their friction, from separate tests: 0.17 to 0.22.

| Pull | 20 mm deep: measured | FieldCraft, 0.17 to 0.22 | 40 mm deep: measured | FieldCraft |
|---|---|---|---|---|
| 40 kN | 3.4 to 3.9 | 5.3 to 2.8 | 0 | 1.0 to 0 |
| 60 kN | 9.8 to 10.8 | 9.9 to 6.2 | 2.9 to 4.6 | 3.8 to 0.9 |
| 80 kN | 13.4 to 17.7 | 15.8 to 10.8 | 4.9 to 10.2 | 7.9 to 3.6 |
| 100 kN | 17.7 to 20.2 | 22.8 to 16.6 | 8.2 to 11.7 | 13.2 to 7.6 |
| 120 kN | 19.8 | **31.2 to 23.6** | 10.0 | **19.8 to 12.9** |
| Comes out at | **180 kN** | **135 to 167 kN** | | |

*Slip in thousandths of a millimetre.*

![Measured and calculated slip](slip.svg)

- **Up to 100 kN the model lies in the scatter of the tests.** At 120 kN the real fit slips less, and it holds more in the end. The authors found the same and suspect that friction rises while the surfaces rub. A model with one fixed friction cannot
  show that. It is on the safe side for the load that holds.
- **The simple formula is not on the safe side here:** 148 to 192 kN. Pulling makes the shaft thinner and loosens the fit. A torque does not do that, so for our hub the formula is right.

## Step 4: the torque, in the full model

H7/t6 with the loosest parts, 0.0319 mm, friction 0.14. The shaft's end is turned step by step.

| Torque | The hub slips over: model | by hand | Slip at the hub's end |
|---|---|---|---|
| 0.50 kN m | 15 mm | 16 mm | 1.1 thousandths |
| 0.80 kN m (service) | 23 mm | 26 mm | 2.8 |
| 1.21 kN m | 30 mm | 39 mm | 6.4 |
| 1.66 kN m | all 60 mm | 54 mm | 12.6 |
| **1.867 kN m: turns freely** | | **1.863 kN m** | |

By hand every ring of the hub carries friction times pressure, from the driven end inwards. 6,900 nodes, 6 minutes.

## Today's version and ours

| | develop | with our open pull requests |
|---|---|---|
| The fit alone, no friction, in a slice | yes | the same numbers |
| The measured fit, with friction | **refused**: "the tangent stiffness is singular" | 2 seconds |
| The full model with the torque | **refused**: "the residual grows" | 6 minutes |

PR 2140 and PR 2153 make the difference. It is the same gap as in the [bolts](../job-bolt/README.md) and the [lug](../job-lug/README.md).

## What got in the way

| | |
|---|---|
| No press fit as an input; a temperature stands in, and the real temperature can then not be used | #1780, PR 1799 |
| Contact in a slice takes `quad4` and `tri3` only. The message says so. Fine meshes make up for it | known limit |
| A slice cannot turn: nonlinear steps refuse axisymmetric elements with twist. So the torque needs the full model | known limit, the message says so |
| Nothing says that the peak at the hub's end is not a result | as in every program; [rule 5](../trust/rules.md) |

No silent error turned up.

## Run it

`python3 hand.py`, `edge.py`, `paper.py`, `twist.py 0.0319 0.14 0.0024`, `picture.py`. Set `FC` to the command line tool; the last three need the branch above.
