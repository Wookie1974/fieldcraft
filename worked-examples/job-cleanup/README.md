# Job: a bracket from a messy supplier file

> **In the official release v0.11.0:** ✘ needs a later version. Needs our trials *Fit Bodies* and *Remove Details*. [All pages](../release.md)

*Example job, written as for a client. The parts and the load are ours. FieldCraft develop 816c2382 with our open
pull requests and the fork prototypes named below (fork branch `claude/cleanup-census`, December 2026). AI-assisted.
It shows a way of working; it does not replace a check by the engineer who signs.*

This job is about cleaning up an assembly as it might arrive from a supplier. The question is whether a user can get
from the STEP file to a trustworthy result without going back to CAD.

## Result

**Yes, with the prototypes, in 25 steps and about 23 seconds of computing.** Every problem in the file was found,
and all but one were fixed inside FieldCraft. The two parts nobody needs were left out of the mesh. On develop today,
four of the seven problems are not found at all, and two of them would have changed the answer without a word.

The upright's bending stress agrees with *M·c/I* within 2 % where it is a plain plate, from 15 mm above the rib
up to 10 mm under the top. Nearer the rib the rib carries part of the moment, so the hand formula is no longer the
right one (6 % less at 10 mm, 10 % at 5 mm).

| Height above the foot's underside | FieldCraft σzz | *M·c/I* | Difference |
|---|---|---|---|
| 70 mm (10 mm under the top) | 13.26 MPa | 13.28 MPa | −0.2 % |
| 65 mm | 17.59 MPa | 17.95 MPa | −2.0 % |
| 60 mm (10 mm above the rib) | 22.65 MPa | 24.05 MPa | −5.8 % |
| 55 mm (5 mm above the rib) | 25.79 MPa | 28.72 MPa | −10.2 % |

The hand formula treats the upright as a cantilever plate 100 mm wide and 10 mm thick, with I = 8,333 mm⁴ and
2 kN at its top. The values are means over the nodes of the outer face, 20 mm or more from the rib. The largest
von Mises stress, 207 MPa, sits at the rib's sharp top end against the upright. It is a re-entrant corner, so it
grows as the mesh gets finer. Read it with a fillet or a weld detail in the model, not from this mesh.

![Von Mises stress](bracket.png)

*Von Mises stress, blue 0 to red 207 MPa. The bolt and the speck show grey because they were left out of the mesh.
There is no colour scale: Save Image gets one with PR 1675 and our prototype on the fork.*

## The file

One STEP file, [bracket-assembly.step](bracket-assembly.step), made in SolidCraft. It has six bodies and seven
problems:

| Problem | As in the file |
|---|---|
| The bracket's foot sinks into the base | 0.15 mm overlap (900 mm³) |
| The rib floats above the foot | 0.1 mm gap |
| The bracket is in the file twice | `Bracket copy`, identical |
| A bolt hangs in its hole, its head off the base | 0.5 mm radial clearance, head 0.05 mm up |
| A speck left over from modelling | a 0.4 mm cube |
| The upright's top edges are rounded | 0.5 mm fillets |
| A part number is engraved in the base | four marks 0.3 mm deep |

**Load:** the base is held on its underside (bolted down), and 2 kN pulls the bracket's top sideways. **Material:** S355, E = 210 GPa, ν = 0.3.

## The steps

| # | Step | Command | Seconds | What FieldCraft says |
|---|---|---|---|---|
| 1 | Units | `model.units` | 0.0 | mm, N, MPa |
| 2 | Import | `geometry.open` | 0.1 | six bodies |
| 3 | Check Geometry | `geometry.check` | 0.5 | three overlaps: the bracket with its copy (the whole bracket, 129,989 mm³), the bracket with the base (900 mm³), the copy with the base |
| 4 | Fit Bodies: bracket to base | `geometry.bodies.fit` | 0.2 | the overlap is cut out of the bracket: −900 mm³ |
| 5 | Fit Bodies: rib to bracket | `geometry.bodies.fit` | 0.1 | the rib's bottom face moves 0.1 mm: +32 mm³ |
| 6 | Find Small Details: base | `geometry.defeature.details` | 0.2 | four engravings |
| 7 | Remove Details | `geometry.defeature.remove` | 0.5 | filled: the base has 10 faces, not 30 |
| 8 | Recognise features: bracket | `geometry.defeature.recognise` | 0.2 | two 0.5 mm fillets, *not proposed* |
| 9 | Remove them, below 1 mm | `geometry.defeature.remove` | 0.4 | taken off: +5.4 mm³ each |
| 10 | Check again | `geometry.check` | 0.4 | two overlaps left, both of the copy (it stays in the file); the bracket and the base no longer overlap |
| 11 | Partitioned Mesh of the base, bracket and rib | `mesh.cells` | 3.1 | all three in hex20, by extrusion, tied to each other; no gap or overlap left at the ties (before the fits, the ties reported 0.15 mm overlap and 0.1 mm gap) |
| 12–14 | Material, a set of the three parts, section | | 0.0 | |
| 15–17 | Sets: base underside, bracket top, probe | | 0.0 | picked in the app |
| 18–20 | Support, load, step | | 0.0 | |
| 21 | Check Model | `model.check` | 0.0 | clean |
| 22 | Solve | `solve.static` | 16.1 | 121,791 unknowns; reactions balance the 2 kN |
| 23–25 | Probe, contour, picture | | 0.4 | |

**Time:** about 23 seconds of computing. The rest is the user's own work: picking faces, filling in forms and
reading the replies. I estimate 20 to 30 minutes for someone who knows the program. That is a guess, not a measurement.

## Where a user still leaves FieldCraft, or hesitates

1. **A duplicate or stray part cannot be taken out of the design.** *Leave Out* works on meshes and sets. The copy,
   the bolt and the speck stay in the design, so Check Geometry keeps listing the copy's overlaps after the fix
   (step 10), and the result picture still draws the bolt and the speck. The way round is to name the bodies to
   mesh (step 11). No issue yet: a "suppress body" for the analysis would close it.
2. **Small fillets are found but not proposed.** Recognise lists the 0.5 mm fillets as *not proposed*, so Remove
   Details does nothing until a size limit is given (`below`, step 9). The default limit comes from the element
   size, which the user has not chosen yet at this point.
3. **On develop, without the prototypes:** the overlap, the gap and the duplicate go unseen (#1516, PR 1656 finds
   the overlaps; the gap is #2028). Closing the gap or cutting the overlap means going back to CAD (Fit Bodies is a
   fork prototype). Removing the engraving means taking out its 20 faces one by one (#1903, Remove Details is a
   fork prototype). The mesher may close the gap and merge the overlap on its own at one element size and not at
   the next, without a word (#2289, PR 2290).
4. **Remove Details undid the fits.** The job found this: the prototype rebuilt the design from its timeline without them. It is fixed on the fork branch, so the order of the clean-up steps no longer matters.
5. **The peak stress sits in a sharp corner** (the rib's top end). No tool says so. Our fatigue-in-corners PR 2234
   warns for fatigue; for a static peak the engineer has to know.

## Reproduce

The test `job_messy_bracket` in `crates/engine/src/cmd/cleanup_census.rs` on the fork branch `claude/cleanup-census`
builds the file, runs every step and prints what each one says.
