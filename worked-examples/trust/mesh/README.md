# How fine must the mesh be?

> **In the official release v0.11.0:** ◐ works with a change. Not run again on the release, but nothing in it is newer. The warning at its end is a trial of ours. [All pages](../../release.md)

A mesh that is too coarse nearly always shows **too little** stress. The part looks safer than it is, the picture looks right, and today's FieldCraft says nothing. 1 January 2027. AI-assisted.

**Two steps find nearly all of it:** start with the element size below, then halve it once. If the stress you need moves by less than you can accept, the first mesh was good enough ([rule 3](../rules.md#3-halve-the-element-size-once)).

## Start with this size

Measured on parts whose stress is known, from a formula or from a far finer mesh. The stress was then at most about 5 % too low, or as written. Only the place of the largest stress needs this mesh; the rest may be coarser.

| Where the largest stress is | Second order (hex20, tet10, quad8, tri6) | First order (hex8, quad4; **not** tet4) | What a coarse mesh shows |
|---|---|---|---|
| **Hole or fillet** | 4 to 6 elements along a quarter circle: **16 to 24 round a whole hole** | 16 along a quarter circle | quad4 with 4: 11 to 32 % too little. **Six hex20 round a whole hole: about 20 % too little** ([more](#six-elements-round-a-hole)) |
| **Bar or plate that bends, in solids** | 1 through the thickness, each at most twice as long as the part is thick | *Incompatible modes*, 2 through the thickness, as long as high (7 %) | hex8 as it starts, 1 through the thickness: 15 to 28 % too little. tet4: 66 to 78 % |
| **Pipe elbow** | solids, 48 round the pipe | shells, 48 round the pipe and 36 along 90 degrees | [16 round the pipe](../../elbow/README.md): 19 to 38 % too little in shells |
| **Foot of a tank or pipe wall, clamped** | not measured | shells, length up the wall at most √(radius × wall) / 25 (6 %) | length √(radius × wall) / 4: 27 % too little. Eight times as long: no better |
| **Flat plate under pressure, clamped at the rim** | not measured | shells, 50 across the plate (8 %) | 16 across: 23 to 27 % too little |
| **Thick tube, pressure inside** | 4 through the wall (9 % where the outer radius is four times the inner) | 8 through the wall (13 %) | 1 through the wall: 10 to 66 % too little, second order too |
| **Sharp inner corner, one pushed or held node** | no mesh is fine enough | no mesh is fine enough | the stress rises with every finer mesh ([rule 5](../rules.md#5-a-sharp-inner-corner-has-no-real-peak-stress)) |

- **Two meshes that agree can both be wrong.** At the foot of a tank shells of 200, 100 and 50 mm show 26, 29 and 32 % too little: the bend at the foot is narrower than all three. Know how wide the place is before you choose the size. At a clamped foot it is about √(radius × wall).
- Stresses a few per cent too **high** also happen, mostly with second-order triangles and two elements along a quarter of a hole: up to 18 %.

## Six elements round a hole

A hole with six hex20 round it looks round, because their sides are curved. The stress is still wrong. In a [block full of pinholes](https://github.com/tangency-labs/fieldcraft/pull/1556) it was 240 MPa instead of 300. A plate with one small hole, pulled, where the exact answer is three times the pull:

| Elements round the whole hole | hex20 or the like, too little by | hex8, too little by |
|---|---|---|
| 6 | 11 to 28 % | |
| 8 | 7 to 21 % | 23 to 34 % |
| 12 | 3 to 12 % | 13 to 20 % |
| **16** | **2 to 8 %** | 7 to 12 % |
| **24** | **1 to 4 %** | 2 to 4 % |
| 32 | 1 to 3 % | 0 to 1 % |

- **For 5 %: 16 round the hole if a corner of an element sits where the stress is largest, else 24.** The smaller number in each pair is with a corner there, the larger with the middle of a side.
- These elements are about as long outwards as they are wide. Twice as long outwards costs 2 to 15 % more, so a fine ring of long elements is not enough.
- The hex8 here are pulled, not bent. With bending, take the 16 along a quarter from the table above.
- [`round.py`](round.py) prints all of it in a minute.

## Can the program warn? A trial

It can look at how far neighbouring elements disagree about the stress where they meet. In a fine mesh they agree. Our trial version does that after every linear static solve (fork branch [`claude/mesh-error`](https://github.com/Wookie1974/fieldcraft/tree/claude/mesh-error), not handed in). It adds the disagreement to the stress at every node, twice for most elements and four times for second-order ones other than tet10, and warns when that could make the largest stress more than 10 % higher:

> the mesh is coarse for the largest stress, at node 5444: neighbouring elements disagree so much there that it may be about 18 % higher. Halve the element size there, and solve again until the stress stays

The measure is that of Zienkiewicz and Zhu (1987). The factors two and four and the limit are our choice, from these same parts and 400 random ones. The two random rows below are from others.

| | Stress more than 10 % off | of them warned | Stress within 5 % | of them warned needlessly |
|---|---|---|---|---|
| Parts with known stress (holes, fillets, shafts, tanks, thin sections, elbows) | 144 | **141** | 135 | **59** |
| 600 random parts with a formula | 353 | **342** | 181 | **46** |
| 600 more, made after everything was fixed | 368 | **354** | 176 | **54** |
| Together | 865 | **97 %** | 492 | **32 %** |

**How to read it.** Silence can nearly be trusted. A warning says *check*, not *wrong*: on a good mesh one in three is needless, and most of those come with linear bricks, wedges and triangles, and in shells. The percentage is no measurement of the error. It costs no time: less than a second for 660,000 unknowns.

**One element through a thick wall** has no neighbour to disagree with, so it is counted from the mesh: an element at the largest stress with two opposite free sides. That alone is no fault. A thin plate or a bar in hex20 is right with one, and a plain count would blame 33 good solves. So it speaks only where the two sides differ more than 1.22 times in size. There the mean of both sides would be 10 % too low in a tube under pressure, by Lamé's formula. It found all 28 such misses, with up to 66 % of the stress missing, and blamed 3 good meshes, of quad8. It does not see walls of triangles or tetrahedra.

**Where it stays silent and should not:** mostly just under the limit, at a hole with 4 to 12 linear elements along its quarter, or with 2 to 8 through a thick wall: 10 to 32 % missing.

**With a limit of 20 % instead of 10** it would warn needlessly for 18 % of the good ones, and find only 76 % of the wrong ones (first two rows, without the count through the wall).

**Sharp corners** get words of their own ("the exact stress there is infinite"): 17 of 20 solves of a bracket without a fillet, and the other three, coarse meshes, were told that the mesh is coarse. No part without a corner was told that it has one. A single pushed or held node has its own words too.

In the jobs: the [bracket](../../job-bracket/README.md) is told of its corner. The [hot pipe](../../job-pipe/README.md) is warned at 93 MPa ("may be about 71 % higher") and less with each finer mesh, down to 18 % at 112 MPa.

**Not tried:** plastic steps, large movements, vibration, contact, beams, and stresses other than the largest one.

## Run it again

With a tool built from that branch:

```
FC=path/to/fieldcraft-cli python3 known.py list    # the parts, every solve; about 6 minutes
FC=path/to/fieldcraft-cli python3 rnd.py 2600 2000 # random parts 2000 to 2599, and 4600 4000 for the second row; 2 minutes
```

`bank.py` holds the parts. The STEP files are our own, made with SolidCraft.
