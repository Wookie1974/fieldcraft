# Does the load arrive as typed?

> **In the official release v0.11.0:** ✔ works as written. The same numbers. One exception: a pressure on a shell that was picked by its face is refused; pick the element faces. [All pages](../release.md)

Every way to load and to hold a part, tried on a coarse mesh whose elements differ in size by up to eight times: a block of 100 × 20 × 10 mm and a sheet of the same size, held at one end. Compared at the support: is the force what was typed, and does it act where it should? Checked with hex8, hex20, tet10 and quad4 shells on 31 December 2026, on develop 816c2382 with our open pull requests. `loads.py` runs it again. AI-assisted.

**In one sentence:** pick faces, reference points or *Remote load*, and the load arrives exactly. Two ways need care: a total force on an **edge** or on **picked nodes**, and anything given **per node**.

| Load | Force | Where it acts | Take care |
|---|---|---|---|
| Pressure on a face | exact | exact | |
| Pressure on a shell | exact | exact, and on the side that was named | **The set needs a *side*** (inside, outside, towards a point or an axis). Without one it is refused, and the message says so. New since 31 December. Tried on a ball, a pipe and the six faces of a box, in quad4 and tri3 |
| Traction (force per area) | exact | exact | |
| **Total** force on a face | exact | exact, shared by area | |
| **Total** force on an edge | exact | **up to 3 mm off the middle of a 20 mm edge.** A sheet pulled with 10 MPa reads 19 on one side and 1 on the other | says nothing on develop. [PR 2306](https://github.com/tangency-labs/fieldcraft/pull/2306) shares it by length. Until then: a pressure on the face behind the edge, or an even mesh along it |
| **Total** force on picked nodes | exact | off the centre of their face when elements differ in size | PR 2279 warns. Pick the face |
| Force *per node* | as many times as there are nodes | | PR 2279 warns. Use *Total* |
| Force on a corner | exact | exact | the stress right there has no limit |
| Moment on a face of a solid | refused, with the way out | | use a reference point coupled to the face |
| Moment on an edge of a shell | exact | exact | on develop the support shows no moment (PR 1956) |
| Remote load | exact | exact, with its moment | on a straight edge of a shell no moment about the edge itself: refused with the reason |
| Reference point with a coupling | exact | exact | *distributing* on a straight edge is refused with the reason |
| Gravity, force per volume | exact | exact | point masses only without a set (PR 2279 warns) |
| Pressure of a liquid | exact when all of the face is under water | exact | part-way up an element: PR 1934 |
| Bearing load in a hole | exact | within 0.04 mm of the axis with hex8, 0.0003 with hex20 and tet10 | |

| Support | Reaction | Take care |
|---|---|---|
| Fixed, symmetry, frictionless | exact, and an evenly pulled block stays evenly stressed | |
| An end that is moved | force as by hand, 4,200 N | |
| Spring on a face | counts once at every node: 16 to 49 times too stiff | PR 2279 warns. Put it on a reference point coupled to the face |
