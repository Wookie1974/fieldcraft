# The eight rules, with an example for each

This page explains the boxes of the [checklist](README.md). Each is one rule, one small example with real numbers, and what FieldCraft tells you
by itself. A solve that finishes is not yet a right answer: **in every example below FieldCraft
develop 816c2382 (December 2026) gives a normal-looking result and no warning.**

`checks.py` builds and solves every example. Run it in this folder with `FC` set to the command
line tool: `FC=target/ci/fieldcraft-cli python3 checks.py`, or `python3 checks.py 5` for one rule.

**The short version, for the wall:**

1. Does anything bend? Then use quadratic elements, or incompatible modes. **Is any part of rubber, or its Poisson's ratio above 0.45? Then turn on *Hybrid* in its section,** with hex20 or tet10.
2. More layers do not repair a poor element.
3. Halve the element size once. Does the number you need still change?
4. Do the reactions add up to the load you meant?
5. Is the highest stress in a sharp corner? Then it is not a real number.
6. Do all materials have the same reference temperature?
7. Is it a shell? Read both faces.
8. Is the stress past yield, or can you see the part bend without magnifying it? Then a linear step is
   not enough.

**Every case we know where the program is wrong and says nothing** is on [one page](silent.md), the most likely first, with what to do today.

**What has been proven, for which elements** ([the whole table](coverage.md), with the check behind every cell):

| You want | Rely on | Not on |
|---|---|---|
| Deflection, stress, contact, large bending of a solid part | hex20, tet10; hex8 with *Incompatible modes* | tet4, wedge6, hex8 as it starts |
| Natural frequencies | the same; shells; beams | the same |
| Buckling | hex20, tet10, shells | **hex8 as it starts: a thin plate buckles at 2.8 times its real load.** tet4: 1.6 times. Beams are refused |
| Stress from heating | hex20, tet10, plane and axisymmetric sections | shells and beams: they do not strain with temperature yet |
| Yielding | hex20, tet10 | shells and beams: not possible yet |
| Vibration after a shock or under shaking | hex20, tet10, shells, beams; hex8 with *Incompatible modes* | tet4, wedge6, hex8 as it starts; **the stress shown by an *implicit dynamic* step** ([far too low](silent.md) where something bends) |
| A load that arrives as typed ([table](loads.md)) | a face, a reference point, *Remote load* | a total force on an edge or on picked nodes, anything *per node* |
| A result that reads as solved ([table](readouts.md)) | legend, *Probe*, paths, tables, exports | the largest stress of shells, and where two materials or thicknesses meet |
| Fatigue life | the formula is checked; the stress is that of the static step | a sharp corner, a weld |

**And for a nonlinear step, six more** ([below](#nonlinear-steps-six-more-questions)): is all the load there, are the bolts still tight, does anything pass through, does the joint still hold, is the stress possible, and
why did it stop?

---

## 1. Choose elements that can bend

**Rule.** For solids use *Quadratic* elements (hex20, tet10). If you stay with *Linear* hexahedra (hex8), turn on
*Incompatible modes*. Do not use linear tetrahedra (tet4) for anything that bends.

**Where.** *Order* in the mesher's form, which starts on Linear. *Incompatible modes* under *Formulation* in the Section form.

**Example.** A steel bar 200 × 10 × 10 mm, held at one end, pushed down at the other. The right answer is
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

**Rubber, seals, anything that keeps its volume.** Near a Poisson's ratio of 0.5 ordinary elements cannot give way, and nothing is said. Turn on *Hybrid* under *Formulation* in the Section form; hex8, hex20, tet10, quad4, quad8 and tri6 take it. A rubber pad
50 × 50 × 10 mm between two plates, E = 3 MPa, Poisson's ratio 0.4999, pressed by 0.1 mm:

| Elements | Force |
|---|---|
| hex8, as it starts | **14,238 N** |
| hex8 with incompatible modes | 414 N |
| hex20 | 400 N |
| hex8 hybrid / hex20 hybrid / tet10 hybrid | 397 / 361 / 331 N |

Look at the stress, not at the movement: at 0.49 the movement of a thick pipe is 4 % off and its hoop stress three times too high. #2303 asks for a warning.

**FieldCraft today:** no warning. #2202 (hex8, quad4) and #2214 (tet4) make a linear static step say how much is
lost at least, and #2202 a frequency step as well. #2210 asks whether the better elements should be the default.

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

**FieldCraft today:** no warning. #2202 warns here too.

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

**FieldCraft today:** you do this by hand. #1698, from another contributor, adds a command that does it and says
whether the stress settles.

## 4. Compare the reactions with the load you meant

**Rule.** After every solve, read the *Reactions* and compare them with the load on your sheet of paper. It takes
ten seconds and finds wrong units, a load on too many faces, and a load that acts at every node.

**Where.** Results workspace, Evaluate tab, **Reactions**.

**Example.** A load of 1,000 N on the end of a bar. The Load form has a field *Distribution*:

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
the movement of the node. #1995 lists them with the reactions.

**A part that nothing pushes** has zero reactions, and that is right. The heated plate is one.

**What it does not find.** The reactions always balance the load that was *entered*. They say nothing about
the stress, and the 35 % bar of rule 1 has perfect reactions.

**FieldCraft today:** it compares the reactions with the entered load by itself, and warns if they differ. It cannot know the load you meant.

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

**FieldCraft today:** no warning. #1698 is meant to recognise a climbing stress. #2234 makes *Fatigue* say when the
shortest life is read in a sharp corner.

## 6. Give every material the same reference temperature

**Rule.** When temperatures act in the model, type in the *Reference temperature* of every material. It is
the temperature at which the part has no thermal stress, usually the one it was put together at.

**Where.** *Thermal* in the Material form.

**Example.** Two steel bars bonded along their length. One steel has 20 °C, as the material library sets it. The other
was typed in and the field left empty, which means 0 °C. The whole part is at 20 °C and nothing loads it.

| Reference temperatures | Largest stress |
|---|---|
| 20 °C and left empty | **28.8 MPa** |
| 20 °C and 20 °C | 0.0 MPa |

**With one material only** it can hide even better. In the heated plate, leaving the field empty changes no stress at
all, because the plate is free to grow. But it moves 0.0350 in instead of 0.0240, 46 % too far. If the part were
held, the stress would be wrong as well.

**FieldCraft today:** no warning. #2218 adds one, with both temperatures. #2217 asks whether both defaults should be 20 °C.

## 7. Read both faces of a shell

**Rule.** A shell has a top and an underside, and they carry different stress as soon as it bends. The
largest value FieldCraft reports, and the colours, are those of the **top** face only. Which face is the
top depends on the order of the element's nodes, not on what you see from above.

**Where.** Evaluate tab, **Probe**, field *Elements*: type the number of an element at the place you care about. The panel
*Probe Results* lists its top, middle and bottom. **This works from #2111 on.** Until then the form has a switch there that ends
in an error, and the app cannot show the underside in a readable way. Use the command line: `checks.py` shows how, in `rule7`.

**Example.** A plate 120 × 30 × 3 mm, held at one end, pulled along and pushed up a little at the other. By hand, the
pull gives 50 MPa and the bending 100 MPa: −50 on top and 150 underneath.

| | Stress |
|---|---|
| Largest von Mises stress reported | **58 MPa** |
| At the held end, top | −66 MPa |
| At the held end, underneath | 162 MPa |

(At the held end the plate cannot narrow, so the values differ a little from the hand calculation.)

**FieldCraft today:** no warning. #1940 makes the solve report the larger face, and #1937 asks whether the colours should
show it too. #2111 lets the Probe form read it. #2105 does it for fatigue.

**Where a thin sheet meets a thick one,** the stress at the shared nodes is the average of the two, so the joint itself
reads too low (about 40 % in a sheet that goes from 4 to 8 mm). Probe the elements of the thin side. See #1942.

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

**Example, movement.** A strip 400 mm long and 2 mm thick, pushed down at its end. The exact values are those of
Bisshopp and Drucker (1945).

| Load | Linear step | Nonlinear step | Exact |
|---|---|---|---|
| 1 | 133 mm | 120 mm | 121 mm |
| 2 | 266 mm | 197 mm | 198 mm |
| 3 | **399 mm** | 240 mm | 241 mm |

At load 3 the linear step moves the end down by the whole length of the strip.

**FieldCraft today:** no warning. If the material has plasticity, a linear step says that it uses the elastic constants only,
whether or not anything yields. #2203 proposes both warnings. Past the end of a material curve there is no warning either; #2225 adds one.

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
| 6 | **Why did it stop?** "Did not converge" can be the true answer: the part cannot carry more | compare the load factor with a limit load by hand | A beam past its plastic limit ended with "100 increments reached the step's cap" |

**And check the large displacements switch, by solving both ways.** Do not guess what it changes. The hanger is 13 % too weak at 6 mm, and we first blamed the small displacements. Solved with large ones it gave the same load.

**Before the first run:** compare the volume or the mass of each part with a hand calculation. A wrongly joined node in our own script showed up only there.

**FieldCraft today:** it says nothing on 1 to 5. #2225 adds a warning for 5. #2274 asks about 2, 3 and 4.

---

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

The numbers were checked with `checks.py` on 816c2382. When one of the pull requests above is merged, the line
"FieldCraft today" changes.
