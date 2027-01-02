# Job: a hanger held by two preloaded bolts

> **In the official release v0.11.0:** ✘ needs a later version. As on develop: without friction only. The job needs PR 2140, 2153, 2169 and 2183. [All pages](../release.md)

*Example report, written as for a client. The loads and limits are ours; the shape is that of a published test piece. FieldCraft develop 816c2382 (December 2026), and where it
says so, the same with 52 of our open pull requests. AI-assisted. It shows a way of working; it does not replace a check by the engineer who signs.*

## Result

**The hanger holds, and it does not slip.** Its weakest point is the flange, which bends open around the bolts. It is used to 87 % by the simple rule of the design code. A test of the same piece carried 1.7 times that rule.

| Check, design load 60 kN down and 30 kN sideways | Value | Limit | Use |
|---|---|---|---|
| Flange, bending open | 60 kN | 69 kN | **0.87** |
| Bolt: its share of the load and of the prying | 51 kN | 113 kN | 0.45 |
| Slip between the flanges, while pulled | 30 kN | 38 kN | 0.78 |

**The slip check rests on a friction of 0.3,** which needs blasted or specially coated faces. The client has to confirm them. With plain painted faces (0.2 or less) it would slip.

**Corrected on 30 December:** the bolt and slip limits stood here without the code's factor of 1.25, as 141 and 48 kN. The bolt row also compared the whole force in the bolt, 117 kN with the tightening in it, with a limit that is not meant for
that. With the factor it would have read 1.04. The code counts the load and the prying only: 30 kN and at most 21 kN.

**Not finished:** fatigue, the welds, and a bolt that is not in the middle of its hole.

![The hanger lifted by 3 mm](hanger.png)

*A quarter of the hanger, lifted by 3 mm; at the design load it is about 0.4 mm. Colours: plastic strain, blue 0 to red 5 %. The flange opens at the web and bends beside the weld and beside the bolt.
The moved shape is true to scale.*

## The hanger and its loads

Two T pieces of welded plate, bolted back to back. Web 10 mm, flange 9.6 mm thick and 160 mm wide, 90 mm long, welds with a throat of 7 mm. Two M16 bolts of class 10.9, 100 mm apart, tightened
to 110 kN each. The flange yields at 310 MPa.

This is specimen T-10-16-100 of a published test series, so the model can be compared with a measurement.

## Where each reference value comes from

| Value | Source |
|---|---|
| Bolt's share of an outside load | measured: Williams, Anley, Nash and Gray, [*Analysis of externally loaded bolted joints*](https://strathprints.strath.ac.uk/id/eprint/6209), Figures 4, 6 and 7 |
| Bolt force once the joint is open | equilibrium, exact: the bolt carries the whole load |
| Slip load | Coulomb: friction × clamping force, exact |
| Load curve of the hanger, its shape and its material | measured: Neutelers, Corman and Demonceau, [*Experimental and numerical investigation of T-stub plastic resistance*](https://orbi.uliege.be/handle/2268/330075), Nordic Steel 2024, Tables 1 to 3 and Figure 2 (test by Mărginean) |
| Plastic limit by hand, 69 and 83 kN | EN 1993-1-8, mode 1, both methods, as quoted there (Equations 2 and 3); **unchecked**, we did not have the standard itself open |
| Limits of bolt and slip | 0.9 × 1,000 × 157 / 1.25 and 0.3 × 160 kN / 1.25: EN 1993-1-8, from memory, **unchecked** ([list](../code-values.md)) |

The same paper shows a curve from another program. We did not use it.

## Step 1: what does the bolt take?

One bolt clamps two thick rings, and they are pulled apart. Everybody learns that the bolt takes a fixed share of the pull. The textbook formula (pressure cone of 30°) gives 15 % here, so at 0.8 the bolt force
would rise by 12 %.

| Pull, as a share of the tightening | Bolt force, measured | FieldCraft, friction 0.3 |
|---|---|---|
| 0.4 | + 0.75 % | + 0.63 % |
| 0.6 | + 1.24 % | + 1.04 % |
| 0.8 | + 2.1 % | + 1.6 % |
| 1.1 (open) | not measured | + 9.1 %, exactly the outside load |

- **The bolt hardly notices the load until the joint opens.** Then it takes all of it.
- A second test series with lower tightening gave a little more: + 1.3 % at 0.4, + 2.2 % at 0.6 and + 2.8 % at 0.7. The model is below both. It has no thread and perfectly flat faces.
- Halving the element size three times changed these shares by less than 0.05 of a percent of the bolt force.

## Step 2: pull until it yields

| Lifted, mm | Load measured, kN | FieldCraft, friction 0.3, kN | One bolt, kN |
|---|---|---|---|
| 0.5 | 66 to 80 | 78 | 122 |
| 0.75 | 95 | 96 | 129 |
| 1 | 110 | 106 | 135 |
| 1.5 | 119 | 113 | 142 |
| 2 | 123 | 117 | 146 |
| 3 | 131 | 120 | 151 |
| 4 | 137 | 122 | 153 |
| 6 | 145 | 126 | 156 |

- **Up to 1.5 mm the model is within 5 %**, with the finer mesh within 7 %. There the flange is already bending plastically.
- **After that it is too low, by 13 % at 6 mm.** The error is on the safe side. See the next section.
- **The bolt force grows although nobody pulls the bolt.** The flange works like a lever and pries on it: 156 kN in the bolt for 63 kN of outside load. That is why the bolt must be checked with its own force.
- **A mesh one and a half times finer** lowers the load by 2 to 3 % (103 kN at 1 mm, 119 at 4 mm). The bolt was not refined.
- The load was read from the contact forces. At 1 mm it was compared with the reactions at the web: the same, 105.46 kN.

### Why is it too low at 6 mm?

We changed one thing at a time. We did not adjust anything until it fitted.

| Change | 1 mm | 3 mm | 6 mm |
|---|---|---|---|
| **Measured** | **110** | **131** | **145** |
| As above | 106 | 120 | 126 |
| Large displacements (experimental build) | 107 | 121 | 126 |
| Friction 0.2 / 0.5 instead of 0.3 | 104 / 108 | 118 / 123 | 124 / 130 |
| Tightened 20 % less | 104 | 120 | 126 |
| Bolt steel as the paper gives it | 106 | 120 | 127 |
| Web and weld of the web's own, stronger steel | 107 | 122 | 128 |
| Washers under head and nut, 30 mm wide | 110 | 125 | 132 |
| Flange 10.0 mm thick instead of 9.6 | 113 | 128 | 135 |
| Flange steel 10 % stronger | 112 | 130 | 137 |
| **Washers, web steel and bolt steel together** | **112** | **128** | **136** |
| The same with the finer mesh | 109 | 124 | 132 |

- **About a third to a half of the gap was our model.** We had left out the washers, and we had given the web and the bolts too simple a steel. With them the load is 6 % too low at 6 mm, or 9 % with the finer mesh.
- **The rest cannot be settled from the published data.** The true friction, the tightening and the washers of this specimen are not given, nor is the scatter between specimens. Friction and a few tenths of a
  millimetre of flange are each worth 3 to 9 kN.
- **The flange's steel is not the reason.** The paper shows the measured tensile test. Read from the picture, its stress agrees with our curve within 5 %.
- **Two wrong guesses on the way:** small displacements (the first version of this report), and the hardening of the steel. A flange that hardens at once would give 141 kN and look like the answer, but the tensile test shows a yield plateau.
- **By hand:** the plastic limit of the design code, with the stress the steel has reached at 6 mm (about 390 MPa) instead of the yield stress, gives 88 kN with the simple method and 104 with the better one. The model is above both.

The web's yield stress is not in the paper; 400 MPa is our assumption. The width of the washers is that of the standard for these bolts. The other tables in this report use the first model. `why.py` runs these rows.

## Step 3: push sideways until it slips

| | Friction between the flanges, per bolt | Friction × clamping force |
|---|---|---|
| Moved 0.2 mm | 20.6 kN | 33.7 kN, 24 of 40 nodes slip already |
| Moved 0.6 mm | **33.33 kN** | **33.36 kN**, all slip |
| The same while it is lifted 0.35 mm (about 55 kN) | **25.59 kN** | **25.60 kN**, all slip |

It slips from the edges inwards, long before the joint as a whole gives way. A pull takes clamping force away and lowers the slip load.

## What FieldCraft could and could not do

| | develop | with 52 of our open pull requests |
|---|---|---|
| Single bolt, no friction | 3 of 4 meshes | 4 of 4 |
| Single bolt, friction 0.3 and 0.8 | **0 of 8**, stops at load 0 | 8 of 8 |
| Hanger, no friction, large displacements | yes, if the two flanges have different meshes | the same |
| Hanger, friction, small displacements | **no**, stops at load 0 | yes |
| Hanger, friction, large displacements | no | **no**, stops below 1 % of the tightening; only our two experimental builds solve it, see issue #2168 |
| Tightening a bolt to a force | no such load | no such load; PR 1736 from another contributor adds one, not tried here |

So **on develop this job cannot be done**: without friction there is no slip load. With our pull requests it can, with small displacements.

**How we tightened the bolts:** by cooling the shank. A real coefficient of expansion would need cooling below absolute zero, which FieldCraft rightly refuses, so we typed in one ten times too large. The bolt force has to be
read from the contact under the head and the temperature corrected until it is 110 kN.

## Results that looked finished but were not

`traps.py` shows five on small models. On develop none of the first four says a word.

| | What happens | What to look at |
|---|---|---|
| 1 | The load path ends at 0.4. The step is complete, with 4,000 N of the 10,000 entered | load factor, reactions |
| 2 | The second step does not list the tightening. It fades away, and the plates stand open | bolt force in every step |
| 3 | Two parts have no contact between them. One goes 3 mm into the other, reaction 0 | the picture, true to scale |
| 4 | Steel that yields at 250 MPa shows 305 MPa. In the bolts here: 1,207 MPa at a yield stress of 900 | plastic strain, not stress |
| 5 | A load above the plastic limit ends with "100 increments reached the step's cap", as if more increments would help | is the load above what the part can carry? |

And one from the hanger itself: **pushed with 80 kN, more than it can hold by friction, it still gives a normal result.** Every contact node slips, and the bolts carry the rest by bending. Nothing says that the joint has slipped.

Number 4 now has a warning in our PR 2225. Numbers 2 and 3 and the slipped joint are in issue #2274. Number 1 is what was asked for, so only a check helps.

Contact did what it should: where it was defined, the parts overlapped by 0.00004 mm at most.

**A mistake of ours:** the script for the sideways model had joined one corner of the hole to a far corner of the plate. It solved without complaint. Comparing the volume of each part with a hand calculation found it (2 % too much), and
all sideways runs were repeated. The slip result had hardly changed, which shows how little a good-looking number proves.

## The checks before trusting it

From [Before you trust a result](../trust/rules.md), with the five for nonlinear runs:

1. **Elements that bend:** hex8 with incompatible modes, three and more layers in the flange.
2. **Finer mesh:** see step 2.
3. **Reactions:** equal to the load read from the contacts, see step 2.
4. **Sharp corner:** the weld toe is one, so no stress is read there; the load curve does not depend on it.
5. **All the load there:** load factor 1 in every step used.
6. **Material curve:** ends at a plastic strain of 0.23, the largest here is 0.11.
7. **Movement:** the flange opens by more than half its thickness from 5 mm on, so the last rows had to be checked with large displacements. An experimental build did that: the same load within 2 %. See step 2.

## Run it

`python3 share.py` runs the single bolt, `job.py pull slip both` the hanger, `job.py develop` what develop can do, `traps.py` the five traps, `why.py` the comparison with the test. Set `FC` to the command line tool.
For everything with friction it has to be a build with PRs 2140, 2153, 2169 and 2183; ours is the branch `claude/all-ready-check`.
