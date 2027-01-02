# Job: a hydraulic cylinder with a flat bottom

> **In the official release v0.11.0:** ◐ works with a change. Stress, yielding, bursting and what stays after an overload as written. **The life after an overload (step 3) needs a later version:** *Probe* gives the final state there for every increment. [All pages](../release.md)

*Example report, written as for a client. The cylinder is ours. FieldCraft with all our open pull requests, branch [`claude/all-ready-check`](https://github.com/Wookie1974/fieldcraft/tree/claude/all-ready-check) (1 January 2027).
AI-assisted. It shows a way of working; it does not replace a check by the engineer who signs.*

## Result

**At 350 bar the cylinder runs for ever. At 500 bar it does not, unless it is pumped up once to 750 bar first.** The weak spot is the fillet between wall and bottom, not the wall.

| Pulses from 0 to | Use of the fatigue strength | After one overload of 750 bar |
|---|---|---|
| 350 bar | 0.74 | 0.51 |
| 500 bar | **1.06**, about 400,000 pulses | **0.73** |

**What can be signed:** the stresses, the pressure it cannot hold (1,330 bar) and the stress the overload leaves in the wall. Each agrees with an exact solution.

**What cannot be signed from the program alone:** the life after the overload. FieldCraft's *Fatigue* reads one linear step and cannot add a stress that is already there. It was worked out beside it, from the results of the nonlinear step. Surface and size of the part are
not in the numbers either; the [shaft](../job-shaft/README.md) shows how to add them.

Bore 100 mm, outside 140 mm, bottom 25 mm, fillet 8 mm, held at the flange 300 mm above. Steel S355: yield 345 MPa over 16 mm thickness, strength 510 MPa. Fatigue limit 0.45 × 510 = 230 MPa, mean stress after Goodman. The body is round, so a
section is enough (*Axisymmetric*); quad8 elements.

![Stress at 350 bar near the bottom](stress.png)

## Step 1: 350 bar, in a linear step

| | By hand (Lamé) | FieldCraft |
|---|---|---|
| Wall inside: round the bore, across, along | 107.9, −35.0, 36.5 MPa | 108.1, −35.0, 36.9 MPa |
| Wall inside, von Mises | 123.8 MPa | 123.9 MPa |
| Wall outside, round the bore | 72.9 MPa | 72.8 MPa |
| Force on the flange | 274,889 N | 274,889 N |
| **Fillet, von Mises** | no formula | **235.4 to 235.7 MPa** on three meshes with 8, 16 and 32 elements along the fillet, 239.5 with 4 |

The fillet starts to yield at 513 bar (345 / 235.4 × 350), the wall at 976.

## Step 2: more pressure, until it gives way

A nonlinear step in which the steel yields and does not get harder. That is on the safe side.

| | By hand (Hill) | FieldCraft |
|---|---|---|
| **Pressure the wall cannot hold** | 1,340 bar | **1,333 bar**, two meshes |
| Same, with a bottom of 15 mm | 1,340 | 1,333 |
| Same, with a bottom of 10 mm | the bottom goes first | 946 to 968 |

After one overload of 1,200 bar the bore stays in compression. The wall alone has an exact solution:

![Stress left in the wall](residual.svg)

FieldCraft is within 2.5 MPa of it everywhere. Half of that is real: the exact solution leaves out that the bore grows while it is under pressure.

## Step 3: the life of the fillet

| | Swing (half of it) | Middle | Use |
|---|---|---|---|
| 0 to 500 bar, by hand from step 1 | 168.1 MPa | 168.1 MPa | 1.06 |
| The same, FieldCraft's *Fatigue* | 168.2 | 168.2 | 1.06 |
| 0 to 500 bar after 600 bar | 161 to 168 | 126 to 128 | 0.95 to 0.98 |
| **0 to 500 bar after 750 bar** | 168.1 | **−11** | **0.73** |
| 0 to 500 bar after 900 bar | 168.1 | −127 | 0.73 |

- **The overload does not change the swing, it moves its middle.** At 750 bar the fillet yields by 0.12 %. When the pressure is gone, the rest of the part presses it together.
- **The ordinary pressure test does nothing for the life.** 1.43 times 350 bar is 500 bar, and the fillet only starts to yield at 513.
- **More than 750 bar brings nothing more** in this sum, as a middle below zero is not counted as a help. And 750 bar is still far from the wall's 976.
- A mesh of 4 elements along half of the fillet gives the same for 750 bar, except that the worst place moves to the end of the fillet (0.76).

## Two traps

**The elements FieldCraft starts with say "endless life" at 500 bar.** quad4, four elements along half of the fillet: a safety of 1.05, where 0.94 is right. Nothing was said. [PR 2234](https://github.com/tangency-labs/fieldcraft/pull/2234) now warns:
"the least safety factor is read where the mesh is too coarse for it". It is [case 64](../trust/silent.md).

**With *Nonlinear geometry* off, the step does not stop at the pressure the cylinder cannot hold.** At 1,400 bar it ends as if all were well, and the bore has grown by 140 metres. Look at the movement, or leave the switch on: then it stops at 1,333 bar and says so. It belongs
to [case 12](../trust/silent.md).

## What got in the way

| | |
|---|---|
| *Fatigue* cannot add a stress that is already in the part: an overload, a weld, a shrink fit | worked out by hand from two results of one step. Our branch [`claude/fatigue-between`](https://github.com/Wookie1974/fieldcraft/tree/claude/fatigue-between) has it as a command now: 1.060, 0.731 and 0.732 for the three rows 0 to 500 bar by itself, after 750 and after 900 bar ([`between.py`](between.py)) |
| After unloading, the step warned "loads and reactions differ by 7e-7 (relative 1.0e0)", which is only rounding | found here, cured in [PR 2001](https://github.com/tangency-labs/fieldcraft/pull/2001) |
| The pressure at which the part gives way is the one at which the step stops. It has to be read from an error message | known limit |

## Run it

`python3 linear.py`, `overload.py`, `wall.py`, `life.py`, `more.py`, `picture.py`. Set `FC` to the command line tool, built from the branch above. About five minutes.

Sources: R. Hill, *The Mathematical Theory of Plasticity*, 1950, chapter V (thick tube); G. Lamé's formulas as in Timoshenko and Goodier, *Theory of Elasticity*; EN 10025-2 for S355; 0.45 of the strength for the fatigue limit is the FKM guideline's value for steel; 1.43 is the
test factor of the Pressure Equipment Directive 2014/68/EU, annex I, 7.4.
