# The eight rules, with an example for each

> **In the official release v0.11.0:** ✔ works as written. Every number but the fatigue lives of rule 5, which need a later version. [All pages](../release.md)

This page explains the boxes of the [checklist](README.md). Each rule has one small example with real numbers. A solve that finishes is not yet a right answer: **in every example below today's FieldCraft gives a normal-looking result and no warning,** unless the text says so. Most of the missing warnings are in our pull requests. AI-assisted.

New to the words hex8, tet10, tie? [The words](../README.md#the-words).

**For the wall:**

1. Does anything bend? Then use quadratic elements, or incompatible modes. **Is any part of rubber, or its Poisson's ratio above 0.45? Then turn on *Hybrid* in its section,** with hex20 or tet10.
2. More layers do not repair a poor element.
3. Halve the element size once. Does the number you need still change?
4. Do the reactions add up to the load you meant?
5. Is the highest stress in a sharp corner? Then it is not a real number.
6. Do all materials have the same stress-free temperature?
7. Is it a shell? Read both faces.
8. Is the stress past yield, or can you see the part bend without magnifying it? Then a linear step is
   not enough.

For a nonlinear step there are [six more questions](#nonlinear-steps-six-more-questions).

Two pages to look things up: [what is proven for which element](coverage.md), and [where the program is wrong and says nothing](silent.md).

---

## 1. Choose elements that can bend

**Rule.** For solids use *Quadratic* elements (hex20, tet10). If you stay with *Linear* hexahedra (hex8), turn on
*Incompatible modes*. Do not use linear tetrahedra (tet4) for anything that bends.

**Where.** *Order* in the mesher's form, which starts on Linear. *Incompatible modes* under *Formulation* in the Section form.

**Example.** A steel bar 200 × 10 × 10 mm, held at one end, pushed down at the other. It is half as thick as the bar of the [course](../course/README.md#the-bar), so the poor elements lose even more here. The right answer is
known from beam theory.

| Elements | Unknowns | Share of the real deflection |
|---|---|---|
| hex8 (linear, as it starts) | 567 | 70 % |
| hex8 with incompatible modes | 567 | 99 % |
| hex20 (quadratic) | 1,863 | 99 % |
| tet4 (linear, as it starts) | 567 | **35 %** |
| tet4, four times finer | 19,683 | 89 % |
| tet10 (quadratic) | 3,075 | 99 % |

The stresses are too low as well, so the part looks safer than it is. The shape looks right in every case. A natural frequency goes wrong the other way: the first one of this bar comes out
20 % too high with hex8, and within 1 % with incompatible modes.

**Incompatible modes have limits.** They help little when the elements are strongly skewed, and rubber squeezed
by more than about 20 % can stop the solve. Use quadratic elements there.

**Rubber, seals, anything that keeps its volume.** Near a Poisson's ratio of 0.5 ordinary elements cannot give way. *Hybrid* lets the program work out the pressure inside the rubber on its own. Turn on *Hybrid* under *Formulation* in the Section form; hex8, hex20, tet10, quad4, quad8 and tri6 take it. A rubber pad
50 × 50 × 10 mm between two plates, E = 3 MPa, Poisson's ratio 0.4999, pressed by 0.1 mm:

| Elements | Force |
|---|---|
| hex8, as it starts | **14,238 N** |
| hex8 with incompatible modes | 414 N |
| hex20 | 400 N |
| hex8 hybrid / hex20 hybrid / tet10 hybrid | 397 / 361 / 331 N |

Look at the stress, not at the movement: at 0.49 the movement of a thick pipe is 4 % off and its hoop stress three times too high.

*No warning today. With our pull requests the solve says how much is lost at least.*

## 2. More layers do not repair a poor element

**Rule.** With elements that can bend, one layer through a thin wall is enough for the deflection. With those that
cannot, three layers do not help.

**Example.** A thin plate, 200 × 40 × 4 mm, bent the same way, 40 elements along it.

| Layers through the thickness | hex8 | hex8 with incompatible modes |
|---|---|---|
| 1 | 55 % | 98 % |
| 2 | 59 % | 98 % |
| 3 | 60 % | 98 % |

What hurts hex8 is that the elements are long for their height. More layers do not shorten them.

## 3. Halve the element size once

**Rule.** Solve, halve the element size, solve again. If the number you need moves by less than you can accept,
the first mesh was good enough. If not, halve again. Compare the number you will use, not only the deflection:
stress needs a finer mesh.

**Example.** A plate with a hole of 20 mm, pulled with 100 MPa. Quadratic elements.

| Elements around a quarter of the hole | Largest stress | Change |
|---|---|---|
| 4 | 312.6 MPa | |
| 8 | 309.6 MPa | −1.0 % |
| 16 | 308.7 MPa | −0.3 % |
| 32 | 308.6 MPa | 0.0 % |

For a hole in an endless plate the exact value is 300 MPa; this plate is ten holes wide, so a little more is right.
Four elements were already within 1.3 %.

**When it still creeps.** Look at the changes themselves. If each is about half the one before, what is still
missing is about as large as the last change. The [heated plate](../heated-plate/README.md) has such a place, the
middle of its short edge:

| Elements along the plate | Stress across, psi | Change |
|---|---|---|
| 18 | 11,589 | |
| 36 | 11,865 | +276 |
| 72 | 12,003 | +138 |
| 144 | 12,073 | +70 |
| 288 | 12,108 | +35 |

After the second mesh you can already say: about 11,865 + 276 = 12,141. The finest mesh is heading for 12,143.
If the changes do not shrink, you are in rule 5.

**How fine to start.** [A table for each kind of part](mesh/README.md#start-with-this-size): hole, fillet, elbow, tank foot, plate, thick tube. At a narrow bend, such as the foot of a tank, two coarse meshes can agree and both be wrong.

*You do this by hand today.*

## 4. Compare the reactions with the load you meant

**Rule.** After every solve, read the *Reactions* and compare them with the load on your sheet of paper. It takes
ten seconds and finds wrong units, a load on too many faces, and a load that acts at every node.

**Where.** Results workspace, Evaluate tab, **Reactions**.

**Example.** A load of 1,000 N on the end of a bar, here the one of the course, 200 × 20 × 20 mm. The Load form has a field *Distribution*:

| Distribution | Reaction | Deflection |
|---|---|---|
| Total | 1,000 N | 0.95 mm |
| Per node | **21,000 N** | 20.01 mm |

*Per node* gives each of the 21 nodes of that face the full 1,000 N. Nothing is wrong with the solve: it did what the form said.

**A half model takes half the load.** If a symmetry plane stands for the other half, the load is cut in two as well. A beam on
two supports, 400 mm long, 1,000 N in the middle, modelled as its left half:

| Load entered | Reaction at the one support | Middle sinks | Beam theory |
|---|---|---|---|
| 1,000 N | **1,000 N** | 0.960 mm | 0.480 mm |
| 500 N | 500 N | 0.480 mm | 0.480 mm |

On paper each support carries 500 N, so the reaction shows the mistake at once. With a quarter model it is a quarter.

**Parts on springs or bushings.** Today their forces are missing from the reactions, so a part that stands only on
springs shows zero. The [bolted bracket](../bracket/README.md) does. Work the spring forces out yourself: stiffness times
the movement of the node.

**A part that nothing pushes** has zero reactions, and that is right. The heated plate is one.

**What it does not find.** The reactions always balance the load that was *entered*. They say nothing about
the stress, and the 35 % bar of rule 1 has perfect reactions.

*The program compares the reactions with the load that was entered, and warns if they differ. It cannot know the load you meant.*

## 5. A sharp inner corner has no real peak stress

**Rule.** If the highest stress sits in a sharp inner corner, at a point load or at the edge of a support, look
at whether it settles (rule 3). If it keeps climbing, do not use it. Model the real radius of the corner, or read
the stress a little away from it.

**Example.** An L-shaped bracket, 100 × 100 × 10 mm with legs 40 mm wide, held at the top, loaded on the arm.
Quadratic elements. The inner corner is sharp.

| Element size | Largest stress | Fatigue life, load up and down | Deflection of the arm |
|---|---|---|---|
| 20 mm | 35 MPa | 5.2 million cycles | 0.0664 mm |
| 10 mm | 42 MPa | 2.4 million | 0.0677 mm |
| 5 mm | 60 MPa | 0.88 million | 0.0683 mm |
| 2.5 mm | 83 MPa | 0.33 million | 0.0685 mm |
| 1.25 mm | **114 MPa** | **0.13 million** | 0.0687 mm |

From 10 mm on, each halving adds about 40 %, and there is no end to it: the exact solution has infinite stress there. The
deflection is settled all along. So the model is fine, and only that one number is useless.

**A fatigue life there is worse.** It is one number that looks like the answer, and it falls to about 40 % with each halving.
Model the fillet, or give *Fatigue* a set without the corner. A weld needs a rule for welds: the
[lifting bracket](../job-bracket/README.md) shows one.

*The life in this table needs the* Fatigue *of later versions; the release v0.11.0 has none. No warning today. With our pull requests* Fatigue *says when the shortest life is read in a sharp corner.*

## 6. Give every material the same reference temperature

**Rule.** When temperatures act in the model, type in the *Stress-free temperature* of every material. It is
the temperature at which the part has no thermal stress, usually the one it was put together at.

**Where.** Material form, **+ Add behaviour**, *Thermal*. (In the release v0.11.0 it is called *Reference temperature*.)

**Example.** Two steel bars bonded along their length. One steel has 20 °C, as the material library sets it. The other
was typed in and the field left empty, which means 0 °C. The whole part is at 20 °C and nothing loads it.

| Stress-free temperatures | Largest stress |
|---|---|
| 20 °C and left empty | **28.8 MPa** |
| 20 °C and 20 °C | 0.0 MPa |

**With one material only** it can hide even better. In the heated plate, leaving the field empty changes no stress at
all, because the plate is free to grow. But it moves 0.0350 in instead of 0.0240, 46 % too far. If the part were
held, the stress would be wrong as well.

*No warning today. With our pull requests there is one, with both temperatures.*

## 7. Read both faces of a shell

**Rule.** A shell has a top and an underside, and they carry different stress as soon as it bends. The
largest value FieldCraft reports, and the colours, are those of the **top** face only. Which face is the
top depends on the order of the element's nodes, not on what you see from above.

**Where.** With our pull requests: Evaluate tab, **Probe**, field *Elements*: type the number of an element at the place you care about. The panel
*Probe Results* lists its top, middle and bottom. On today's version the app cannot show the underside in a readable way, and the switch for it ends
in an error. Use the command line: `checks.py` shows how, in `rule7`.

**Example.** A plate 120 × 30 × 3 mm, held at one end, pulled along and pushed up a little at the other. By hand, the
pull gives 50 MPa and the bending 100 MPa: −50 on top and 150 underneath.

| | Stress |
|---|---|
| Largest von Mises stress reported | **58 MPa** |
| At the held end, top | −66 MPa |
| At the held end, underneath | 162 MPa |

(At the held end the plate cannot narrow, so the values differ a little from the hand calculation.)

*No warning today. With our pull requests the solve says when the face that is not shown has the larger stress.*

**Where a thin sheet meets a thick one,** the stress at the shared nodes is the average of the two, so the joint itself
reads too low (about 40 % in a sheet that goes from 4 to 8 mm). Probe the elements of the thin side.

## 8. Know when a linear step is not enough

**Rule.** A linear step assumes that the material never yields and that the part hardly moves. Check both after the
solve:
- **Yield:** compare the largest stress with the yield strength. Past it, use a *Nonlinear static* step with *Plasticity*.
- **Movement:** if the part turns or bends visibly without magnifying it, use a *Nonlinear static* step.
- **Slender parts under pressure along them** can buckle long before they yield. A static step never shows it. Add a *Buckling* step.

**Example, yield.** The bar of rule 1 in a steel that yields at 250 MPa, loaded until the bending stress is four times that. The linear
step reports 1,004 MPa. In reality the bar has collapsed: a solid square bar gives way for good at 1.5 times the load at which it begins to yield.

**Example, end of the material curve.** *Plasticity* takes a table of stress against plastic strain. After its last point FieldCraft
holds the stress constant. A bar whose table ends at 0.05 with 360 MPa, stretched by 30 %, reports 360 MPa and a plastic
strain of **0.298**, six times past the data. Compare the largest plastic strain with the last point of your table.

**Example, movement.** A steel strip 400 mm long, 10 mm wide and 2 mm thick, pushed down at its end. The exact values are those of
Bisshopp and Drucker (1945).

| Load | Linear step | Nonlinear step | Exact |
|---|---|---|---|
| 8.75 N | 133 mm | 120 mm | 121 mm |
| 17.5 N | 266 mm | 197 mm | 198 mm |
| 26.25 N | **399 mm** | 240 mm | 241 mm |

At 26.25 N the linear step moves the end down by the whole length of the strip.

*No warning today, except that a linear step says it uses the elastic constants only when the material has* Plasticity. *With our pull requests the end of a material curve is warned about; yield and large movements still are not.*

---

## Nonlinear steps: six more questions

A nonlinear step that ends without an error has found a balance. That is all it says. The numbers are from the [hanger on two bolts](../job-bolt/README.md); `traps.py` there shows the first four and the last.

| | Ask | Where to look | What we saw |
|---|---|---|---|
| 1 | **Is all the load there?** | load factor of the last increment, and the reactions | A load path that ended at 0.4: complete, with 4,000 N of the 10,000 entered |
| 2 | **Are the bolts still tight?** A step keeps only the loads it lists itself | the contact force under the bolt head, in every step | The second step did not list the tightening. The plates stood open |
| 3 | **Does anything pass through?** Contact acts only where you defined it | the moved shape at scale 1, from the side | One part 3 mm inside the other, reaction 0 |
| 4 | **Does the joint still hold?** | slipping nodes against closed nodes of each contact | All 40 nodes slipped, and the step ended normally: the bolts carried the rest by bending |
| 5 | **Is the stress possible?** Past yield, read the plastic strain. The stress shown at the nodes is extrapolated | largest plastic strain; compare the stress with the material's curve | 305 MPa in a steel that cannot carry more than 250 |
| 6 | **Why did it stop?** "Did not converge" can be the true answer: the part cannot carry more | compare the load factor with a limit load by hand | A beam past its plastic limit ended with "100 increments reached the step's cap". **With contact it is often no answer:** a thin strip lifting off a bed stopped at no load at all. With `max_iterations` 100 instead of 16 half of 100 such strips solve, and [all of them with our #2065](../questions/shell-contact/README.md#what-we-met-on-the-way) |

**And check the large displacements switch, by solving both ways.** Do not guess what it changes. The hanger is 13 % too weak at 6 mm, and we first blamed the small displacements. Solved with large ones it gave the same load.

**Before the first run:** compare the volume or the mass of each part with a hand calculation. A wrongly joined node in our own script showed up only there.

*Today the program says nothing on 1 to 5.*

---

## What it still does not tell you

Our changes cure or name most of the silent errors. These 17 stay, and nobody warns you: catch them yourself. The numbers are those of [the list](silent.md). The first five are worth trying once, [two minutes each](../course/silent.md).

| | What happens | How to catch it |
|---|---|---|
| 3 | A linear step goes far past yield | Write the yield stress on your sheet before you solve. A higher number in the legend is no result |
| 10 | A slender part is long past its buckling load | Anything thin and pressed gets a buckling step. Its factor must be well above 1 |
| 12 | A part bends far in a linear step | Look at scale 1. If you see it bend, or it got longer, take *Nonlinear geometry* |
| 6 | The largest stress sits in a sharp corner | Look where *Max* sits. In a sharp inner corner, at a single node or the edge of a support it is no result |
| 13 | Two parts pass through each other | The force that goes in must come out. Look from the side at scale 1 |
| 74 | Parts that only touch are glued, and the bolts or anchors beside them carry nothing | Look at the stress across the joint. Positive means real parts would open ([which joint?](which-joint.md)) |
| 73 | A mesh that looks fine is too coarse | Start with [the size for your kind of part](mesh/README.md#start-with-this-size), then halve it once |
| 8 | Springs show no reaction | Force = stiffness × movement, added up by hand |
| 26 | The bolts are tightened in step 1, and step 2 forgets it | Open every step and see that the tightening is ticked. Read the bolt force at the end of each |
| 27 | The joint has slipped | Compare the sideways force with friction × clamping force. As large as that, and it has slipped |
| 30 | A shrink fit loses its overlap between flat facets | Second-order elements. The pressure must be near the one by hand (Lamé) |
| 37 | An I section without its root radius | Compare its area with the steel table. 3 to 5 % too small is this |
| 41 | Loads that do not rise and fall together | One *Fatigue* result knows one step. For a turning shaft with steady torque add the two up by hand ([how](../job-shaft/README.md)) |
| 47 | Curved tet10 elements, few round the circle | Four or more along a quarter circle |
| 48 | A strongly twisted strip in flat shells | Up to 3 % too soft. If that matters, solids |
| 66 | Temperatures copied from a step, then a finer mesh | After every new mesh: heat step, copy, stress step, in this order |
| 67 | The heat step is solved again, the copy stays old | The same order again, always all three |

## When the model and a measurement differ

This will happen, and neither is right just because of what it is. Go through the possible causes one at a time, changing only one thing in each run:

1. **The mesh:** half the element size at that place.
2. **The solver:** a similar shape that has an exact solution.
3. **The part:** is it the same shape, held and loaded the same way, of a material with the same Poisson's ratio?
4. **The reading:** the same point, the same stress, divided by the same nominal stress?
5. **The measurement:** do neighbouring points agree with each other?

**Example.** At the end of a [keyway in a shaft](../job-shaft/README.md#the-keyways-edge) FieldCraft gave 2.7 times the nominal stress, a published
measurement 3.4. Half the element size changed nothing. A grooved bar came out within 0.2 % of its exact solution. The test piece was plastic with another
Poisson's ratio, worth 5 to 12 %, and the measured point stood out from its neighbours by 10 %. That explains part of the difference. The rest stays
open, so the report says so and designs with the higher number.

---

## What FieldCraft does check for you today

These were tried too, and it catches them:
- a part that is not held: the solve is refused and names a node and a direction
- a stiffness or a density that is implausible for its unit: the check asks you to look at the unit
- a tie whose nodes find no partner: the solve names how many stay loose
- a transient heat step whose mesh and time step give impossible temperatures: the solve says which

`checks.py` builds and solves every example of this page: run it in this folder with `FC` set to the command line tool, `FC=path/to/fieldcraft-cli python3 checks.py`, or `python3 checks.py 5` for one rule. Last run on develop f849ffb0 and on our test version.
