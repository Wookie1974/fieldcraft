# Does a joint pass on what it should?

> **In the official release v0.11.0:** ✔ works as written. The measurements of ties and couplings give the same numbers. [All pages](../release.md)

How two parts, or a part and a point, can be held together, and what proves it. FieldCraft develop 816c2382, 31 December 2026. AI-assisted.

**In one sentence:** a *Tie* between solids and a *reference point coupled to a face* are proven in bending, twisting, vibration and buckling with every good solid element; look twice at a tie that ends in the middle of an element, and at any part that nothing holds.

| Joint | Proven for | Take care |
|---|---|---|
| **Tie** (glue, weld seen from far) between solids | bending, twisting, vibration, buckling, heat, and stress that passes evenly, with meshes that do not match | the tie must end where an element ends, or the moment is lost (#1843). The solve says how many nodes found no partner. A tie holds in every direction for ever, whatever the stress: [when not to use it](which-joint.md) |
| Tie between shells, or a shell's edge and a solid | not possible yet, refused | PR 1894 by another contributor |
| **Reference point coupled to a face**, *kinematic* | force, moment, twisting, vibration with a mass, an arm beyond the face | it makes the face rigid: the stress next to it is not real |
| the same, *distributing* | the same | leaves the face soft; not on a straight edge, refused with the reason |
| **Contact** without and with friction | Hertz, sliding blocks, a pressed patch, press fits ([coverage](coverage.md)) | nonlinear step only. Joints that hold by friction need PRs 2140 to 2183 |
| Hinge, slider, ball, cylinder and plane *connectors* | force, moment and the free direction, by statics, on develop | between points, not faces |
| *Bushing* and spring | stiffness and frequency, on develop | on a face it counts at every node: PR 2279 warns. Its force is missing from the reactions until PR 1995 |
| A rod or anchor that only pulls | not there yet: PR 1796 of another contributor | until then a nut on a spring that only touches the plate: [exact](which-joint.md#a-rod-that-only-pulls-today) |
| Preloaded bolt | [bolt job](../job-bolt/README.md): force and opening by hand | tightening must be listed in every step |
| Cyclic sector | the whole disc, on develop | linear static only |

## A pin in a hole, pushed by a force

Today's version refuses it: "the model can move without straining". A round pin in a larger hole touches along one line, and that does not count as contact yet (PR 2153). The way round, with the numbers in the [lug job](../job-lug/README.md#todays-version-and-ours):

1. **Step A**, *Static, nonlinear*: a support of type *Displacement* moves the middle of the pin by **0.01 mm** towards the plate. Not the force yet.
2. **Step B**, *Static, nonlinear*, *Continues from* **A**: the force, and all supports **except** the one that moved the pin.
3. **Mesh:** at least 100 elements round half the hole, and small ones towards it. Then the pressure is within 3 % of the exact one, and the stress beside the pin within 1 %.
4. **Put the real play into the model.** Half a millimetre on a 35 mm pin doubles the pressure.
5. **Check:** the reaction of the plate is the force.

With friction **and** yielding it stops before the full load (PR 2140). Leave the friction out then, and say so.

**How sure is it?** The exact solution above is for a pin in a very wide plate. Of five lugs measured in 1974, FieldCraft meets four within 12 %. **The fifth, a pin of half the hole's size, was measured at 23.2 ksi where FieldCraft has 14.9, 36 % less, and nobody knows why** ([what we looked at](../job-lug/README.md#step-1b-a-pin-in-a-wide-plate-exact)). So do not read the 12 % as covering a pin with very much play.

## A bar glued from two halves

A clamped steel bar of 200 × 10 × 10 mm is cut in the middle and tied, one half with 4 × 4 elements across, the other with 3 × 3. It should behave like one bar. All numbers are over the exact value: Timoshenko's
cantilever, Saint-Venant's twist, the first frequency, Euler's load. [`ties.py`](ties.py)

| One half (main) + other half | Bends | Twists | Vibrates | Buckles |
|---|---|---|---|---|
| tet10, no joint | 0.995 | 0.996 | 1.001 | 1.003 |
| hex20, no joint | 0.995 | 0.999 | 1.001 | 1.003 |
| hex8 with IM, no joint | 0.993 | 0.950 | 1.003 | 1.004 |
| tet10 + tet10 | 0.995 | 0.993 | 1.001 | 1.003 |
| tet10 + hex20 | 0.995 | 0.996 | 1.001 | 1.003 |
| tet10 + hex8 | 0.995 | 0.956 | 1.001 | 1.003 |
| hex20 + tet10 | 0.995 | 0.994 | 1.001 | 1.003 |
| hex20 + hex20 | 0.995 | 0.998 | 1.001 | 1.003 |
| hex20 + hex8 | 0.995 | 0.958 | 1.001 | 1.003 |
| hex8 + tet10 | 0.993 | 0.970 | 1.003 | 1.004 |
| hex8 + hex20 | 0.993 | 0.974 | 1.003 | 1.004 |
| hex8 + hex8 | 0.993 | 0.934 | 1.003 | 1.004 |

**The joint costs nothing.** What is missing is missing without a joint too: a bar held at one end cannot narrow there, which is worth half a per cent, and hex8 with three or four elements across is 5 to 7 % too stiff in twisting.

## A mass and an arm on a reference point

The same bar with a mass as heavy as itself at a reference point on its end, and then with a force 50 mm beyond its end. [`couplings.py`](couplings.py)

| | First frequency, over the exact one | Way of the point, over the exact one |
|---|---|---|
| tet10, *kinematic* and *distributing* | 1.001 | 0.996 |
| hex20, both | 1.001 | 0.996 |
| hex8 with IM, both | 1.002 | 0.994 |

Nothing in these two tables was wrong without a word. The cases that are: [13, 26, 27, 30 and 31 of the silent errors](silent.md).
