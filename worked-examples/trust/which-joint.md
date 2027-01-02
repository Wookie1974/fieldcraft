# Which joint should I use?

> **In the official release v0.11.0:** ◐ works with a change. Glued, touching and a spring that only pulls on one side work. The rod that only pulls by itself needs PR 2065. [All pages](../release.md)

Four ways to hold two parts together, on one page, for a training or beside the screen. All numbers are from our own jobs. FieldCraft in January 2027. AI-assisted.

**In one sentence:** *glued* is the easy one and hides what the joint has to hold, so use it only where the parts really are one piece; where they can open, let them touch.

| | Use it when | What it gets wrong | How wrong it was |
|---|---|---|---|
| **Glued:** a *Tie*, or a mesh that runs through both parts | a weld or glue seen from far; two meshes of one part; faces that stay pressed everywhere | it also **pulls**, for ever, whatever the stress. Bolts and anchors beside it seem to do nothing. It never slips | [column foot](../job-foot/README.md): the anchors carry **6 kN instead of 279**. [Vessel on a saddle](../job-saddle/README.md#step-2b-the-vessel-only-lies-on-its-saddle): **half** the stress at the saddle's end |
| **Touching:** *Contact* | the parts can lift off or slip: a base plate, a saddle, a flange that may open, a pin | only where you defined it: elsewhere parts pass through each other. It needs a *nonlinear static* step, and something that holds the parts until they touch | two parts without contact: **3 mm inside each other**, reaction 0 |
| **Bolted:** contact between the plates, and a bolt that is tightened first | the joint holds by being pressed together | the tightening must be listed **in every step**. A joint that has slipped looks like any other result | [hanger](../job-bolt/README.md): with the tightening left out the plates stood open |
| **A rod that only pulls:** an anchor, a tie rod, a rope | it can go slack | a plain spring also **pushes** | see below |

## Three questions before you glue

1. **Would the real parts stay together if you turned them upside down?** If not, they only touch.
2. **Is the joint pressed everywhere, in every load case?** Then glued and touching give the same. In the [flange](../job-flange/README.md) the gasket's pressure differed by 0.7 MPa at most.
3. **What carries the pull?** If it is bolts or anchors, they must be in the model, and the faces must be able to open. Otherwise the faces carry it.

**Parts are often glued without anybody asking for it.** *Partitioned Mesh* and *Auto Hex* join bodies that touch, node for node or with a tie. Look at the list of joints in the reply, and take out those that only touch.

**To find it in a result:** look at the stress *across* the glued face (*Stress ZZ* for a level one). Where it is positive the face is being pulled. A base plate, a flange or a saddle cannot do that.

## Which one is more careful?

Neither. Glued makes the part itself look better and takes the load off the bolts. Touching gives higher stress in the parts and the right force in the bolts. So there is no safe side to guess from: model what is there.

## A rod that only pulls, today

FieldCraft has no such rod yet. Another contributor has handed one in ([PR 1796](https://github.com/tangency-labs/fieldcraft/pull/1796): a connector with a stop on one side only). Until then, in a *nonlinear static* step:

1. Draw a **small nut** on top of the plate, as a body of its own. It must not share nodes with the plate.
2. **Contact** between the nut's underside and the plate.
3. A **reference point** on the nut, coupled *kinematic* to all of it. Hold it sideways and against turning about the rod.
4. A **spring** from that point to the ground, along the rod. Stiffness: E × cross-section / length that stretches.
5. Two very soft turning springs on the point, so that the nut can tilt with the plate.

When the plate rises it pushes the nut, and the spring pulls back. When the plate sinks the nut stays where it is, and the spring carries nothing.

| Checked against the exact answer ([`rod.py`](rod.py)) | Result |
|---|---|
| One rod, pulled, and pushed slack | exact in all digits shown |
| Pulled, pushed slack, and pulled again | the same as the first time |
| A stiff plate on four such rods and four springs, lifted and turned; two rods go slack | rods within 1 %, slack ones 0. The rest is the width of the nut |
| The column foot with all four anchors, elements of the report (hex20) | 279.4 kN and, with the space under the plate filled, 248.3. With springs only where it pulls: 279.3 and 248.1. The two others carry 0 |

- **Read the force** as stiffness × movement of the point. It is missing from the reaction sums until our PR 1995.
- **Not possible this way:** tightening the rod first.
- On today's version one of these cases stops, two rods slack at once under a push. Our PR 2153 cures it.

**To try it with a group:** [a short session on joints](../course/joints.md), with both models to open.

More on each joint, and what proves it: [Does a joint pass on what it should?](joints.md) When contact doesn't solve: [six questions](rules.md#nonlinear-steps-six-more-questions).
