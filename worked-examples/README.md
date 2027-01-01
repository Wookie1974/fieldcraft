# Worked examples of whole structures

Nine published examples, each modelled from start to finish in FieldCraft and compared with
everything the source gives. They use FieldCraft develop 816c2382 (December 2026). On 1 January 2027 the worked
jobs and the course were run again on f849ffb0: the same numbers. Each folder has
the scripts that build the model. Run them inside the folder with `FC` set to the command line
tool, for example `FC=target/ci/fieldcraft-cli python3 beam.py`. The meshes are our own; the
sources are cited, not copied.

## Before you sign a result

[A one-page checklist](trust/README.md) to go through before you sign a result, here and at work, and [the eight rules](trust/rules.md) behind it, each with a small example. Read
the rules first, and go through the checklist at the end of each example. The bolted bracket and the heated plate show how.

[What is proven, and what is not](trust/coverage.md): every analysis against every kind of element, with the exact solution or published benchmark that checks it, and the empty cells.

[Does the load arrive as typed?](trust/loads.md) Every way to load and hold a part, on a coarse and uneven mesh.

[Does a joint pass on what it should?](trust/joints.md) Ties, reference points, contact and connectors, and what proves each.

[Is the number on the screen the right one?](trust/readouts.md) Every place where a result is read, against exact solutions.

[Does the result still belong to the model?](trust/changes.md) What happens to results, supports and loads when something is changed, a CAD file is opened again, or the model is saved and undone.

[Where FieldCraft is wrong and does not say so](trust/silent.md): 69 known cases on one page, with the ten most likely on top, the size of each error and what to do.

## From imported CAD to a good mesh

[Seven steps](meshing/README.md) between opening a STEP file and a mesh you can trust: check the import, take out small
details, find overlaps, gaps and loose parts, choose bricks, tetrahedra or shells, the element order, fillets and holes,
and the mesh quality. With the parts and numbers from our meshing rounds.

## A two-day course

[FieldCraft in two days](course/README.md): eight sessions for engineers who are new to the program. What each teaches, one exercise, the number that must come out, and one result that looks finished and is wrong.
It uses the examples on this page, and marks what is different with our open pull requests. With [a page for the trainer](course/trainer.md).

## Eighteen whole jobs

[Welded lifting bracket](job-bracket/README.md): one job as a client would get it. Three load cases, strength, deflection
and fatigue to the Eurocodes, a hand calculation beside every number, and what FieldCraft could not do. The strength is
fine; one weld fails in fatigue, at a place no stress picture shows.

[Stepped shaft with a keyway](job-shaft/README.md): bending that turns, steady torque, deflection and critical speed. Strong enough,
not stiff enough. On the way it turned out that the usual textbook chart for the fillet is too low.

[Post on a base plate, from a STEP assembly](job-post/README.md): the meshing route as a client file brings it. Three
parts with small details and touching faces, cleaned up, meshed in bricks and joined; every number agrees with the hand
calculation. Mostly a list of where a user gets stuck on the way.

[Steel platform in thin-walled profiles](job-platform/README.md): the same platform drawn with beams on a shell deck, and wholly in shells.
Strength, sway, frequency and buckling. Strong enough, but it sways too much; and the quick model hides the stress in its columns.

[Sheet-metal channel in shells, from a STEP file](job-channel/README.md): from a thin-walled solid to a midsurface, quad
shells and a solved result, checked by hand and against a fine solid mesh. Two readouts on develop are silently wrong on
the way; our open PRs fix both.

[Frame under a motor and pump](job-frame/README.md): weight, operation, transport and an emergency stop in all their combinations. Strong enough after a small change, but on four feet it shakes near the running speed,
and a thicker tube makes that worse. With a list of the nine things that had to be done outside FieldCraft.

[Lifting lug on a shackle pin](job-lug/README.md): contact and yielding, first against a measured pin joint with strain gauges. The lug is strong enough, and still the hole has to be drilled
smaller. On develop a pin pushed by a force does not solve; with our open pull requests it does.

[Hub shrunk on a motor shaft](job-hub/README.md): press fit and torque until it slips, against the exact solution and a measured fit. The fit on the drawing is too loose. And why the pressure at the hub's end is not a result.

[Shelf under a shock](job-shock/README.md): a half-sine pulse, against the exact mass on a spring. The shock does 1.7 times what the still load does, so the thin shelf yields. The stress picture of the dynamic step is far too low.

[Fan on a console](job-fan/README.md): out of balance, over a range of speeds, against an exact solution. The plate that was fine at one speed shakes 20 times too hard at another; a thicker one cures it, the usual weight on a spring does not.

[Plastic snap-fit hook](job-clip/README.md): pushed over a round edge until it snaps in, after a published worked example. The force to bend it agrees; the push is half as large again as the design guide says, because the hook turns.

[Hydraulic cylinder with a flat bottom](job-cylinder/README.md): pressure, yielding, bursting and life, against the exact solutions for a thick tube. One overload makes it last, and that part of the sum has to be done by hand.

[Hot pipe with an elbow](job-pipe/README.md): the loads on its anchors and the stress in the elbow, by hand and against strain gauges on a real elbow. A beam model is wrong in the elbow, both ways.

[Open steel tank, full of water and empty in the wind](job-tank/README.md): thin shells and buckling. The stress is tiny, and the wall still buckles without a ring at the top. The foot pulls 15 times
harder than the usual simple calculation says, exactly as shell theory has it.

[Steel arm between a hot tank and a cold wall](job-hot-arm/README.md): heat, radiation and the stress of a part that cannot grow. Bare it holds; insulated it does not. Temperatures and forces
by hand beside every result, and a field left empty that makes the force 59 % too high.

[Equipment bracket on a truck](job-truck/README.md): random vibration from a public standard, fatigue life and one shock. The stress is low, yet 5 mm is not enough: the life at
the bolt holes hangs on a damping nobody knows. Two ways to a result 5 to 10,000 times too low without a warning.

[Hanger on two preloaded bolts](job-bolt/README.md): contact, friction and yielding, step by step against a measured single bolt, a measured hanger and the exact slip load. It holds. On develop it does not solve with friction;
with our open PRs it does. With five results that look finished but are not.

[Bracket from a messy supplier file](job-cleanup/README.md): an overlap, a gap, a duplicate, a loose bolt, a speck, small fillets and an engraved part number, cleaned up inside FieldCraft (with fork prototypes) in 25 steps and solved in hex20. The upright's stress matches the hand calculation within 2 %; what still sends a user back, or makes them hesitate, is listed.

[How close is FieldCraft to professional use?](gaps.md) Which kinds of job are ready today, which with our open pull requests, which not; and the ranked list of what is missing.

[Values from design codes that nobody has looked up yet](code-values.md): 25 values in one table, which conclusion hangs on each, and whether 10 or 20 % would change it. For one sitting with the standards on the desk.

## How to use them

- **Build one by hand.** Seven examples have a section *Build it in the app*: nine to thirteen numbered
  steps with the buttons and fields as the app names them, what to read at the end, and why each number
  is what it is. A good order: the runway beam (shortest), the portal frame, the bolted bracket, the
  heated plate, the stiffened plate (buckling), the panel (yielding), the pin in a hole (contact).
- **Open a finished one.** The tower and the vessel are too large to type. Their section *Open it in the app*
  says how to make the file, what to click and which values to find.
  Any other script saves its model too: run it with `SAVE=name.fieldcraft`. A script that solves several
  models keeps the last one.
- `steps.json` in a folder is the same model as a script: `fieldcraft-cli run steps.json --results`.
  `steps.py` turns it into the numbered steps.

### How to read the steps

Each line names the tab, the button and the fields. Fields that are not named stay as they are. The app opens in the *Mesh* workspace; "Model workspace" means: press the large button at the top left and choose **Model**.

**How a form works.** These four things cost a newcomer the most time:

1. **Finish it** with the button at its lower end: **Run**, **Create**, **Add** or **Apply**. Until then nothing has happened.
2. **It opens with what was picked last.** *New Set* lists the last face or body in its grey box. *Support* and *Load* may already name a set, and it can be the wrong one. Choose the set yourself, every time.
3. **The *Ids* box keeps the numbers of the last set.** Click in it, press Ctrl+A, then type. If you only click and type, 1 after 1-20 becomes 1-201.
4. **Read the grey box before you press the button:** *1 node*, *1 face*, *1 body*. If it says something else, the set is wrong, and *Create* still works.

**More that helps:**

- **Zero is not empty.** In a support 0 means held, and an empty box means free. The boxes start with 0: delete it where the step says *empty*. U1, U2, U3 are movements along X, Y, Z; UR1, UR2, UR3 are turns about them.
- **Buttons.** Some words are cut short (*Straight Memb…*), and some buttons sit in the menu under their group's name (*Volume*, *Edit*, *Run*). If you cannot find one, press Ctrl+K and type its name.
- **Picking.** The form *Set* starts with **Faces**, later with what you used last. Press **Faces**, **Bodies**, **Edges** or **Vertices** first; a click on the wrong kind does nothing. Hold Shift to add to what is picked. A face or edge of a *Mesh Block* can be picked only if it was given a name there.
- **Looking.** A drag with the middle button turns the model, F brings all of it into the picture, the balls and rings of the axis cross look along an axis, and the little house brings the first view back.
- **Mesh Block.** Press **Add point** once for every corner and keep the order given: the first is corner 1, and *Divisions* 1-2 runs from corner 1 to corner 2. In narrow boxes you may see the unit instead of your number, so read each one aloud while you type. *Face names* and *Curved and named edges* open with their tick box; the second needs
  **+ Add** for each edge. Two-dimensional elements have *(2D)* behind their name.
- **Material** opens the library. **Custom** gives the empty form, and **+ Add behaviour** adds *Thermal* or *Plasticity* to it.
- **Supports and loads:** if the form shows *Target* empty, choose **Set** there first; then the field *Set* appears.
- **Step:** leave the *Output* boxes empty; you get movement, reactions, stress and strain.
- **To read a value** of a solid or shell, click the point in the solved picture. The largest value stands in the legend; *Contours* in the *Results* panel changes what is shown. Beams do not answer to a click. The form *Probe* takes a set, typed coordinates or node numbers (**Labels**); its answer opens at the top right.
- **Warnings** of a solve pass by at the lower edge and stay under **Activity** on the right, behind *Results*. Look there after every solve.

### Which version do you have?

The window says *v0.11.0* in all of them. The pages are written for the first two; **"with our pull requests"** marks what differs in the third.

| Version | How to recognise it |
|---|---|
| The newest download, of [23 December](https://github.com/tangency-labs/fieldcraft/releases/tag/v0.11.0-nightly.20261223.356.1) | no *Mass Properties* when you search for it (Ctrl+K), and *Fatigue* is grey |
| *Develop*, the version the programmers work on, built from the source | has both. After the solve of the runway beam the first picture says 0 MPa |
| Our test version: develop with the changes we have handed in and that are still being read (branch `claude/all-ready-check`) | after the same solve it shows the movement, and *Evaluate* has a button **Beam Stress** |

### Ten words

| | |
|---|---|
| **Node, element** | The mesh is made of small blocks, the elements. Their corners are the nodes. Everything is worked out at the nodes |
| **hex8, hex20** | bricks with 8 nodes (corners only) or 20 (also in the middle of every edge) |
| **tet4, tet10** | four-sided pyramids (tetrahedra) with 4 or 10 nodes |
| **quad4, quad8** | flat four-sided pieces for sheets and shells, with 4 or 8 nodes |
| **Linear, quadratic** | Linear elements have nodes at the corners only, and their edges stay straight. So they are too stiff when something bends. Quadratic ones, with the larger number, can bend |
| **Incompatible modes** | a switch that lets hex8 and quad4 bend after all |
| **Hybrid** | a switch for rubber, which keeps its volume when it is squeezed |
| **Set** | a name for a place: a face, a body, a few nodes |
| **Reference point, coupling** | one point that stands for a whole face: what is done to the point is passed on to the face |
| **Tie** | two parts glued together, although their meshes do not match |

A number with # in front, such as #2202, is a question or a change on FieldCraft's own list. You can skip it.

### The examples

| Example | Source | Models | Result |
|---|---|---|---|
| [Portal frame](portal/README.md) | Steel Buildings in Europe, Single-Storey Part 4, Appendix D | beams, shells | thrust 122 to 124 kN; the book has 116 kN |
| [Crane runway beam](runway/README.md) | New Steel Construction, March 2015, pp. 26–27 | beams, shells, solids | the three agree within 2 % on deflection |
| [Bolted bracket](bracket/README.md) | Brandt, AISC Engineering Journal, 2nd quarter 1982, Example 2 | springs, shells, solids | exact under the paper's assumption |
| [Stiffened plate](plate/README.md) | NACA TN 1825 (1949) | shells, solids | buckling stress within 0.2 % |
| [Vessel with nozzle](vessel/README.md) | ORNL-4553 (1972), strain gauge test | shells, solids | 13 load cases against the gauges |
| [Twenty-storey building](tower/README.md) | Benchmark building, Spencer et al., 1999 | beams | sideways frequencies and earthquake response within about 1 % |
| [Heated plate](heated-plate/README.md) | NACA TN 2769 (1952), strain gauge test | plane stress, solids | as close to the gauges as the report's theory |
| [Pin in a hole](lug/README.md) | NASA TP-1862 (1981) | plane stress with contact | 24 cases; within 5 % except under the pin, where NASA is too low |
| [Panel to full yield](panel/README.md) | NACA TN 1705 (1948), strain gauge test | solids with plasticity | collapse load within 0.2 %; strains 6 to 12 % below the test |

What a learner can take from them:

- **Two models that agree say more than one.** Shells and solids are built differently, so an
  agreement within 1 or 2 % is a real check.
- **A hand calculation has assumptions too.** In the first five, three are the source's:
  shear left out of a deflection, a rigid plate, a haunch weaker than drawn.
- **Choose elements that can bend.** The simplest elements (hex8, quad4, tet4, tri3) are too stiff in
  bending, and FieldCraft's meshers offer hex8 first. A steel cantilever of 20 x 2 x 2 hex8 shows 70 %
  of its real deflection, with tet4 35 %. The stresses are too low as well, so the part looks safer than it is.
  Use hex20, quad8 or tet10, or turn on *Incompatible modes* in the section for hex8 and quad4: then
  the same cantilever shows 99 %. The solids in these examples are all hex20 for this reason; the pin in
  a hole uses quad4 with incompatible modes.
- **Tests scatter.** Opposite sides of the same machined vessel differ by up to 70 %.
