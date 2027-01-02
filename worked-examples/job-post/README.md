# Job: a post on a base plate, from a STEP assembly

> **In the official release v0.11.0:** ✔ works as written. Same numbers. [All pages](../release.md)

*Example report, written as for a client. The parts and the load are ours. FieldCraft develop 816c2382 (December
2026). AI-assisted. It shows a way of working; it does not replace a check by the engineer who signs.*

This job is about the meshing route more than the verdict: an imported STEP file of three parts with small
details and touching faces, taken through check, cleanup, connection, a brick mesh and a solve, and every
number compared with a hand calculation.

## Result

**The post is strong and stiff enough.** It bends 0.32 mm at the top under 2 kN sideways; the stress is at most
49 MPa, at its foot.

| Check | Value | Limit | Use |
|---|---|---|---|
| Bending stress at the foot of the tube, by hand | 49.4 MPa | 355 MPa | 0.14 |
| Deflection at the top of the tube | 0.316 mm | 2.0 mm (height / 150) | 0.16 |

![Von Mises stress](post.png)

*Von Mises stress, blue 0 to red 50 MPa, deflection drawn 200 times too large. The picture has no colour scale:
FieldCraft's Save Image draws none yet (PR 1675).*

## The parts and the load

Three bodies in one STEP file, made in SolidCraft from [part.json](part.json):

- **Plate:** 200 × 120 × 15 mm, four 13 mm bolt holes, a 1 mm chamfer round its top edge.
- **Post:** a square tube 50 × 50 × 5 mm, 300 mm high, standing on the plate, with a 3 mm vent hole near the top.
- **Cap:** 60 × 60 × 8 mm on top of the tube, its top edge rounded 0.5 mm.

S355 steel. The plate is held over its whole underside, as if grouted to a stiff floor. 2 kN pushes on the side
of the cap, along x.

**Assumed, to be confirmed by the client:** the load and its height; the plate fully held; the tube welded all
round to the plate and the cap.

**Not checked:** the welds themselves, the bolts and the floor, fatigue, impact.

## The route, step by step

| Step | Command (app label) | What happened |
|---|---|---|
| 1 | Open Design | Three bodies, no import notes. |
| 2 | Check Geometry, size 5 mm | 4 short edges and 8 sliver faces: the cap's 0.5 mm round and the plate's 1 mm chamfer. No gaps or overlaps between the parts. |
| 3 | Propose Defeaturing on each body | **0 candidates on all three.** A STEP file has no feature tree, so the round and the chamfer cannot be removed as features (gap 1). |
| 4 | Absorb Faces, from the check | The 8 slivers are absorbed into their neighbours for meshing. The B-rep is unchanged. |
| 5 | Find Bonds | Both contacts are found (900 mm² each, the tube's section), but bonds are for the grid solve only. The mesh solvers refuse them (gap 6). |
| 6 | Partitioned Mesh, *Auto*, 5 mm, quadratic | All three in bricks: the plate and the cap swept, the post extruded. Cap and post are **merged** node for node; plate and post are **tied** automatically, because their faces do not match. Worst scaled Jacobian 0.33, in the post. |
| 7 | Material, Section, Fixed support on the underside, Force on the cap's side face | The force is put on the *face*, so FieldCraft splits it by area (gap 9). |
| 8 | Check Model, Solve | No warnings. |

## The model and the hand check

The tube is a cantilever: I = (50⁴ − 40⁴) / 12 = 307,500 mm⁴, Z = I / 25 = 12,300 mm³. The load acts at the cap's
mid-height, 304 mm above the plate. Stress at height z: σ = F (304 − z) / Z. Deflection at the top (300 mm): bending
F x² (3L − x) / (6 E I) = 0.2843 mm, plus shear F x / (G A) with the two walls along the load, A = 450 mm²: 0.0165 mm.
The hand value treats the tube as held rigidly at the plate. The plate gives a little: FieldCraft's tube foot turns
4.1 × 10⁻⁵ rad, which adds 0.012 mm at the top. That is added to the hand column in the last row.

| | 5 mm, hex20 | 3.5 mm, hex20 | By hand |
|---|---|---|---|
| Unknowns | 141,657 | 299,421 | |
| Stress at z = 50 mm, outer face | 41.25 MPa | 41.17 MPa (at 50.6 mm) | 41.30 / 41.21 MPa |
| Stress at z = 100 mm | 33.17 MPa | 33.27 MPa (at 99.4 mm) | 33.17 / 33.27 MPa |
| Stress at z = 150 mm | 25.04 MPa | 25.04 MPa | 25.04 MPa |
| Stress at z = 200 mm | 16.91 MPa | 16.82 MPa (at 200.6 mm) | 16.91 / 16.82 MPa |
| Top of the tube moves | 0.3153 mm | 0.3157 mm | 0.3008 rigid foot, **0.3130 / 0.3136** with the plate's give |
| Support force, moment about the floor | 2,000 N, 638,048 N mm | the same | 2,000 N, 638,000 N mm |

Stresses agree to the last digit, the deflection to 0.7 %, the supports exactly. The second mesh has no node layer
at the round heights, so it is read at the nearest layer and the hand value is worked out there.

**With the linear elements the Partitioned Mesh form starts on** (hex8, 34,539 unknowns): stress 1.2 % high,
deflection 0.5 % low. Fine here because the thin walls carry the bending as membrane stress. In a part that bends
through its own thickness, plain hex8 is far too stiff (#2201, PR 2202).

**Trap we fell into first:** the load was first put on a *node set* picked by coordinates, which left out the nodes on
the cap's rounded top edge. A force on nodes is shared equally between them (the form says so), so the load acted
1.2 mm lower and every stress came out 0.6 % low. Picked as the cap's face, with the absorbed round in it, the force is
split by area and acts at 304 mm.

## The eight rules

Applied from [Before you trust a result](../trust/rules.md):

1. **Elements that bend:** hex20.
2. **Layers:** hex20 through the 5 mm walls; the results do not move between the 5 and 3.5 mm meshes.
3. **Half the size:** 5 and 3.5 mm agree to 0.3 %; a 2.5 mm mesh needs 1.45 billion factor entries, more than this
   32 GB machine should be given (see [How big can my model be?](../meshing/README.md#how-big-can-my-model-be)).
4. **Reactions:** 2,000 N and 638,048 N mm, equal to the load.
5. **Sharp corner:** at the tube's foot, where the tie meets the plate. Not read; the stress there grows with every finer mesh.
6. **Reference temperature:** no temperatures.
7. **Shell faces:** no shells.
8. **Yield and movement:** 49 MPa, 0.32 mm on 300 mm. A linear step is enough.

## Where a user gets stuck, misled or needs a workaround

The most important first.

| | What happens | Covered by |
|---|---|---|
| 1 | **Small details of a STEP file cannot be removed.** Propose Defeaturing finds nothing without a feature tree; only Absorb Faces (for meshing only) helps | #1903, our drafts PR 1914, 1933, 1936, 1949 |
| 2 | **A finer brick mesh is refused by the solver's memory limit**: the 2.5 mm mesh needs 1.45 billion factor entries, 3.6 times the default. The 5 mm mesh solves with the default (108 million); for the 3.5 mm mesh *Max factor entries* was raised to 1.2 billion, under Advanced, which a user does not know to look for | #883, #411; the meshing guide's size section |
| 3 | **Absorb Faces from the check says "run geometry.check first"** after a check at a finer size that found nothing. The check *was* run; it just found nothing to absorb | no issue |
| 4 | **The report picture has no colour scale**: Save Image draws the contour without its legend | #935, PR 1675 |
| 5 | **The tie's symbols cover the whole top of the plate**, not the 900 mm² the tube stands on. It looks as if the whole plate were glued to something | no issue |
| 6 | **Find Bonds finds the parts that touch, but its bonds only work in the grid solve.** For a mesh, Partitioned Mesh joins the parts itself (merged or tied), and says so in its reply. Only the Bond command's help mentions that a tie joins meshes | no issue |
| 7 | **Bolts with preload** instead of a fully held plate | #882, PR 1736, #1784, PR 1864 |
| 8 | **The weld at the foot of the tube**: throat stress and fatigue | #2145, PR 2146; #1785, PR 1817 |
| 9 | **A force on a node set is shared equally** between the nodes. On quadratic elements, or a set that misses nodes, its line of action moves. The form says so, but a face set is the safe choice | documented; no issue |

Nothing in this job was silently wrong: every number FieldCraft gave agrees with the hand calculation.

## Run it

`python3 hand.py` prints the hand calculation. `FC=target/ci/fieldcraft-cli python3 job.py` solves the two meshes and
prints both beside the hand values (`ORDER=1` for hex8). `picture.py` draws the picture. The STEP file is made from
`part.json` by SolidCraft.
