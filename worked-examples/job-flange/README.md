# Job: a bolted pipe flange with a gasket

*Example report, written as for a client. The flange, its loads and its gasket are ours. FieldCraft develop 24a0926a (1 January 2027); no pull request is needed. AI-assisted. It shows a way of working; it does not replace a check by the engineer who signs.*

## Result

**Tightened to 30 kN per bolt the joint holds 40 bar: bolts, flange and pipe are far from yielding. But the pressure nearly opens the gasket at its inner edge, and a simple model hides that.**

| | Tightened | At 40 bar | Limit |
|---|---|---|---|
| Force in a bolt | 30.0 kN | 28.7 kN | 191 MPa in the thread, of 640 |
| Gasket pressure, inner edge | 13 MPa | **1 to 2 MPa** | see below |
| middle | 25 MPa | 20 MPa | |
| outer edge | 39 MPa | 38 MPa | |
| Stress in the pipe beside the flange, 2 mm above the corner | 212 MPa | about 240 MPa | 265 (yield) |
| Stress round the flange | 101 MPa | 119 MPa | 265 |

- **The tightening does the work, not the pressure.** Nine tenths of the stress in the pipe are there before the pipe is filled.
- **The flange turns like a saucer,** by 0.15 degrees. So the gasket is pressed three times harder outside than inside.
- **At a test pressure of 60 bar the gasket opens at the inner edge,** on about an eighth of its width.

**What can be signed:** the bolt force, the stress in flange and pipe, and how the gasket pressure is spread, for a gasket of known stiffness. Hand calculation and two different models agree, as far as the table below says.

**What cannot be signed: whether it leaks.** That hangs on what the gasket maker measured. The old rule (ASME) asks for a mean pressure of twice the pressure inside for a fibre gasket; that is 8 MPa, and we have about 20. The rule and its factor are **from memory, unchecked**. Nor did we check creep of the gasket, which takes a tenth to a third of the tightening with time, heat, bending of the pipe line, or any flange standard.

![The joint under pressure](flange.png)

*A quarter of the upper half. Von Mises stress, blue 0 to red 250 MPa, moved 50 times too far.*

## The part

A flat ring welded to a pipe, tightened against its twin. Both halves are alike, so only the upper one is modelled, down to the middle of the gasket.

| | |
|---|---|
| Pipe | 114.3 × 8 mm |
| Flange | 220 mm outside, 22 mm thick, raised face 158 mm |
| Bolts | 8 × M16 on a circle of 180 mm, holes 18 mm, class 8.8 |
| Gasket | fibre, 115 × 158 × 2 mm |
| Steel | 210,000 MPa, yield 265 MPa (**unchecked**) |
| Gasket stiffness | **500 MPa when it is pressed, 3,000 when it is let go.** Our assumption; makers give curves |

## Step 1: by hand

[`hand.py`](hand.py) treats the flange as a ring that turns as a whole, the pipe as a long thin shell, the gasket as a bed of springs and the bolts as bars (Timoshenko).

| Tightened, 30 kN per bolt | By hand | Round model | Solids |
|---|---|---|---|
| Gasket, inner and outer edge | 13.8 and 37.0 MPa | 11.1 and 40.8 | 12.8 and 39.2 |
| Turn of the flange | 0.0022 | 0.0029 | 0.0026 |
| Bending stress in the pipe, 4 mm above | **283 MPa** | 162 | 149 to 155 |
| 8 mm above | 174 | 94 | 90 |
| 24 mm above | −31 | −24 | −19 |

- **By hand the pipe gets 1.8 times too much.** The ring theory takes the corner between pipe and flange as stiff. With a wall of 8 mm against a flange of 22 it is not. With a pipe of 1 mm on a flange of 44 mm hand and model come together: turn within 6 %, largest bending stress within 20 %. So the hand calculation is on the safe side here.
- **The two models are made differently** and agree within 8 % in the pipe, up to 12 mm above the flange: [`axi.py`](axi.py) is a round body without holes, [`job.py`](job.py) has holes, bolts and nuts.
- **Glued or free?** In the solids the gasket is tied to the flange. In the round model we also let it slide and lift off: as long as it stays pressed the numbers are the same (pressure within 0.7 MPa, pipe within 2 %). With a gasket of 3,000 MPa from the start it lifts off at the inside already when it is tightened, and there the tied model is wrong: it shows a pull of 31 MPa.
- **Mesh:** 201,624 and 315,888 unknowns give the same within 3 %. Right in the corner the stress grows with every finer mesh; we read it 2 mm above.

## Step 2: pressure, and why one stiffness is not enough

A gasket is like a sponge that has been sat on: it springs back only a little. So while the pressure lifts the flange, it is much stiffer than when it was tightened. FieldCraft has no material for that; we have built one and tried it (below).

| What 40 bar change | Gasket as soft as before | **Six times stiffer when let go** | By hand, stiff |
|---|---|---|---|
| Force in a bolt | +0.4 kN | **−1.3 kN** | −2.4 kN |
| Gasket, inner edge | −6.2 MPa | **−12.1 MPa** | −12.8 |
| middle | −4.2 | −5.6 | −6.5 |
| outer edge | −2.1 | −0.7 | −0.9 |
| **Left at the inner edge** | **6.6 MPa** | **0.7 MPa** | 1.0 |

**With one soft value the model shows ten times more pressure at the inner edge than is left.** Nothing looks wrong, and no warning could know.

**How we did it today:** two linear steps, added by hand. The tightening with the soft gasket ([`job.py`](job.py)), then what the pressure changes, with the stiff one and the bolt ends held where they were ([`release.py`](release.py)). That is allowed as long as the gasket stays pressed everywhere.

### The same in one run, with a real gasket material

Our trial branch `claude/gasket` has a material that is soft when pressed, stiff when let go and never pulls. It is not handed in. [`law.py`](law.py) tightens and then fills the pipe, in one model:

| What the pressure changes | Two added steps | One run with the gasket material |
|---|---|---|
| 20 bar: force in a bolt | −0.64 kN | −0.64 kN |
| gasket at a bolt, inner / middle / outer edge | −6.0 / −2.8 / −0.4 MPa | −6.0 / −2.8 / −0.4 MPa |
| 40 bar: force in a bolt | −1.28 kN | −1.28 kN |
| gasket at a bolt, inner / middle / outer edge | −12.1 / −5.6 / −0.7 MPa | −11.7 / −5.6 / −0.7 MPa |
| **40 bar: left at the inner edge** | 0.6 to 0.8 MPa | **1.2 MPa at a bolt, 2.1 between** |

- **First proof, one pressed piece:** pressed, let go and pressed further three times, it follows its own two curves exactly, in six kinds of elements ([script](../questions/gasket/piece.py)).
- **Second proof, where it opens:** a stiff block on the gasket, tipped until a quarter is open. The closure at both edges is within 1.3 % of the exact solution ([script](../questions/gasket/lift.py)).
- **Here:** at 20 bar, where the gasket stays pressed, both ways agree everywhere. At 40 bar they differ only at the very edge. We take it that the gasket has begun to let go there: the two steps let it pull a little at such spots, the material does not. Either way next to nothing is left at the inner edge.
- **It is slow:** every share of the pressure is solved several times, about 10 minutes for 40 bar against two for the two steps. Switch the line search on and put the pressure on in tenths; otherwise the solver jumps back and forth where the gasket lets go.

## Recipe

1. Model half the joint, to the middle of the gasket. A quarter or an eighth is enough.
2. **Tighten by moving the bolt's cut end,** not by a force: a first step with 0.1 mm gives the force; scale it. Keep the same movement in the pressure step. A force would stay the same when the pressure comes, and a real bolt does not do that.
3. Pressure on **every** wet face: the bore, the flange inside the gasket, the gasket's own edge, and the pull in the pipe's wall, p r² / (R² − r²).
4. To have a face inside the gasket, cut it half a millimetre deep in the CAD file. A face cannot be split by a circle in FieldCraft.
5. Tie the gasket to the flange and look whether it stays pressed everywhere. If not, the numbers near the open part are too low.
6. Two stiffnesses for the gasket, as in step 2.

## What got in the way

| | |
|---|---|
| No gasket material: soft when pressed, stiff when let go, with the maker's curve | our trial branch `claude/gasket` has one, not handed in; nobody has an issue for it yet |
| A second step was refused when glued parts meet a symmetry plane | our fix, [PR 2386](https://github.com/tangency-labs/fieldcraft/pull/2386) |
| No tightening of a bolt to a force | PR 1736 of another contributor |
| The solids with a gasket that can slide and lift off: over the default limit of 400 million matrix entries at 200,000 unknowns. With the limit doubled it was still in its first step after 14 minutes, with 9 GB, on a busy computer. We stopped it there | the round model answers that question |
| *Partition* cuts by a plane only, not by a circle | worked round in the CAD file |
| No check to a flange standard (EN 1591, ASME) | by hand |

## Run it

`python3 hand.py`, `axi.py`, `job.py tie 8`, `release.py`, `picture.py`. `law.py straight 16` needs a tool built from `claude/gasket`. Set `FC` to the command line tool. About five minutes. `job.py tie 5` is the finer mesh; it needs `MFE=8e8` and 10 GB. `part.py` makes the STEP file again and needs SolidCraft.
