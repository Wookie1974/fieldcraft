# Before you sign a result

> **In the official release v0.11.0:** ✔ works as written. The mass is read as a weight, because *Mass Properties* came later. [All pages](../release.md)

One page to print and tick. It takes about ten minutes for a finished model. Leave a box open only if you can say why. For the official release v0.11.0 and later; [which version do you have?](../README.md#which-version-do-you-have) AI-assisted.

**Model:** ________________  **Load case:** ________________  **By:** ________________  **Date:** ____________

## The part

- [ ] The **mass** of the whole model is the one I worked out by hand. *Finds a missing part, a part there twice, and a wrong unit.* → In v0.11.0 [as a weight](../runway/README.md#build-it-in-the-app): a step with a *Gravity* load, and its reactions. Later: Steps tab, *Run* menu, *Mass Properties*. Every material needs its density
- [ ] The **CAD file has not changed** since the mesh was made. If it has: opened again, meshed again, and **every support and load looked at again** ([table](changes.md)).
- [ ] **No set is made of typed node or element numbers** if the part was meshed again after that. In v0.11.0 the numbers then stand for other places, and nothing says so. Sets picked on faces and bodies follow the new mesh.
- [ ] The program's own check has **no error, and I have read every warning**, of the check and of the solve. → Steps tab, *Check*; after a solve the warnings stay under *Activity* on the right, behind *Results*
- [ ] Everything that bends is in **quadratic elements** (tet10, hex20), in hex8 with *Incompatible modes*, or in shells. hex8 as the program starts with it and tet4 are too stiff ([rule 1](rules.md#1-choose-elements-that-can-bend)). My analysis has a tick for this element in the [table](coverage.md).
- [ ] Materials: the numbers come from a certificate or a standard, the *Stress-free temperature* is filled in, and rubber has *Hybrid* on ([rules 1 and 6](rules.md#6-give-every-material-the-same-reference-temperature)).

## Loads and supports

- [ ] The **sum of the reactions** is the load on my sheet of paper, in all three directions. → Results workspace, Evaluate tab, *Reactions* ([rule 4](rules.md#4-compare-the-reactions-with-the-load-you-meant)).
- [ ] No force, mass or spring says *per node*, unless I meant every node ([table](loads.md)).
- [ ] Supports hold only what the real part holds. Half a model has half the load.
- [ ] Every step lists **all** its loads, the bolt tightening too.
- [ ] Temperatures or stresses copied from another step were **copied after the last mesh** ([table](changes.md)).
- [ ] Every part is **held by a joint I can name**, and each tie ends where an element ends ([table](joints.md)). Nothing is **glued that only touches** ([which joint?](which-joint.md)).

## The result

- [ ] The **moved shape at scale 1**, seen from the side, looks like the real part. → *Results* panel, *Deformed*, *Scale* **1**. Nothing passes through anything, nothing hangs in the air.
- [ ] **One number by hand** agrees: a deflection, a nominal stress or a frequency.
- [ ] With **half the element size** the number I need changes by less than I can accept ([rule 3](rules.md#3-halve-the-element-size-once)), and I started with the size for [my kind of part](mesh/README.md#start-with-this-size). ______ % 
- [ ] The highest stress is **not in a sharp corner**, at a point load or at the edge of a support ([rule 5](rules.md#5-a-sharp-inner-corner-has-no-real-peak-stress)).
- [ ] Shells: **both faces** read. Beams: their stress is not in the picture. Today work it out by hand from the bending moment; with our pull requests, Evaluate tab, *Beam Forces* and *Beam Stress*, which has force and bending only: **add shear and torsion yourself**. Where two materials or thicknesses meet: each side's own elements ([table](readouts.md)).
- [ ] The result is **not marked (stale)** in the *Browser*, and every picture and table in the report was made after the last solve ([table](changes.md)).

## The limits

- [ ] The stress is below **yield**, or the step is nonlinear with plasticity ([rule 8](rules.md#8-know-when-a-linear-step-is-not-enough)).
- [ ] The part moves little, or the step is nonlinear with *Nonlinear geometry* on (large movements).
- [ ] Anything thin or slender under pressure has a **buckling** step.
- [ ] Anything that shakes: the natural frequencies are known, and the sweep has points at each of them.
- [ ] Nonlinear: the load factor reached 1, and the [six more questions](rules.md#nonlinear-steps-six-more-questions) are answered.

## The element names

hex8 and hex20 are bricks, tet4 and tet10 are four-sided pyramids, quad4 and quad8 are flat pieces for sheets and shells. The number counts the nodes, the points at which the program calculates. **The larger number can bend; the smaller one is too stiff** (quad4 only when it bends in its own plane, like the web of a beam). *Incompatible modes* is a switch that lets hex8 and quad4 bend after all. More words: [the words](../README.md#the-words).

## The five tables behind it

| | Answers | In one line |
|---|---|---|
| [Loads](loads.md) | Does the load arrive as I typed it? | Yes on a face, a reference point and *Remote load* |
| [Coverage](coverage.md) | Is this analysis proven for this element? | Yes for hex20 and tet10 nearly everywhere; look first for shells and beams |
| [Published benchmarks](benchmarks.md) | Which of the well-known test problems does it pass? | 43 of 44 that are checked or that we ran; 28 not checked |
| [Which joint](which-joint.md) | Glued, touching, bolted, or a rod that only pulls? | One page for a training |
| [Joints](joints.md) | Does a joint pass on what it should? | Yes for ties between solids and for reference points on a face |
| [Read-outs](readouts.md) | Is the number on the screen the one that was solved? | Yes, the same everywhere; look twice at shells and joints |
| [Changes](changes.md) | Does the result still belong to the model? | Yes, or it says so; the exception is a changed CAD file |

The boxes are explained, with an example each, in [the eight rules](rules.md). Every case we know in which the program is wrong and says nothing is in [the list of silent errors](silent.md).

