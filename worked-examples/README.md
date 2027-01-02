# Worked examples of whole structures

Nine published examples and twenty-three whole jobs in FieldCraft, each compared with a test, an exact solution or a hand calculation.

**New here?** [FieldCraft in two days](course/README.md) is the course: eight sessions, one exercise each. Read [how to read the steps](#how-to-read-the-steps) before the first one.

## How to read the steps

Each line names the tab, the button and the fields. Fields that are not named stay as they are. The app opens in the *Mesh* workspace; "Model workspace" means: press the large button at the top left and choose **Model**.

**How a form works.** These four things cost a newcomer the most time:

1. **Finish it** with the button at its lower end: **Run**, **Create**, **Add** or **Apply**. Until then nothing has happened.
2. **It opens with what was picked last.** *New Set* lists the last face or body in its grey box. *Support* and *Load* may already name a set, and it can be the wrong one. Choose the set yourself, every time.
3. **The *Ids* box keeps the numbers of the last set.** Click in it, press Ctrl+A, then type. If you only click and type, 1 after 1-20 becomes 1-201.
4. **In *New Set* read the grey box before you press *Create*:** *1 node*, *1 face*, *1 body*. If it says something else, the set is wrong, and *Create* still works. **In every other form ignore that box** and read the field *Set* or *Region*: there the box only shows what you clicked last.

**More that helps:**

- **Zero is not empty.** In a support 0 means held, and an empty box means free. U1, U2 and U3 start with 0: delete it where the step says *empty*. UR1, UR2 and UR3 start empty: type 0 where the step says 0. U1, U2, U3 are movements along X, Y, Z; UR1, UR2, UR3 are turns about them.
- **Buttons.** Some words are cut short (*Straight Memb…*), and some buttons sit in the menu under their group's name (*Volume*, *Edit*, *Run*). If you cannot find one, press Ctrl+K and type its name.
- **Picking.** The form *Set* starts with **Faces**, later with what you used last. Press **Faces**, **Bodies**, **Edges** or **Vertices** first; a click on the wrong kind does nothing. Hold Shift to add to what is picked. A face or edge of a *Mesh Block* can be picked only if it was given a name there. Faces or edges with the same name count as one: one click takes them all, and the form says *1 face*.
- **Looking.** A drag with the middle button turns the model, F brings all of it into the picture, and the axis cross looks along an axis: the ball **X** shows the side at the largest x, the ring opposite it the side at the smallest. The little house brings the first view back. Before you click a thin side, press F so that the part fills the picture.
- **Mesh Block.** Press **Add point** once for every corner and keep the order given: the first is corner 1, and *Divisions* 1-2 runs from corner 1 to corner 2. In narrow boxes you may see the unit instead of your number, so read each one aloud while you type. *Face names* and *Curved and named edges* open with their tick box; the second needs
  **+ Add** for each edge. Two-dimensional elements have *(2D)* behind their name.
- **Material:** in the release v0.11.0 the button opens the empty form at once. **Where a step says *Custom*, skip that word.** Later versions open a library first, and *Custom* gives the empty form. **+ Add behaviour** adds *Thermal* or *Plasticity*.
- **Supports and loads:** if the form shows *Target* empty, choose **Set** there first; then the field *Set* appears.
- **Step:** in the first step the supports and loads are ticked already. Leave them; a click takes one out. **In a second step nothing is ticked:** tick its supports and loads yourself. Leave the *Output* boxes empty too: you get movement, reactions, stress and strain.
- **Switches** such as *Nonlinear geometry* or *Incompatible modes*: click the small box. A click on the words does nothing in some forms.
- **Solve** runs at once and the window changes to *Results* by itself.
- **To read a value** of a solid or shell, click the point in the solved picture. The largest value stands in the legend; *Contours* in the *Results* panel changes what is shown. Beams do not answer to a click. The form *Probe* takes a set, typed points or node numbers (**Labels**); for a typed point it takes the nearest node.
- **Its table opens at the top right, squeezed behind the *Results* panel.** Fold that panel with the arrow at its right end. The columns can still be too narrow for the movements ("0.…"); the *Export* tab writes the numbers in full as a CSV file.
- **Tables stay as they were.** After a new solve press *Reactions* or *Probe* again; the old table does not change and is not marked.
- **Warnings** of a solve pass by at the lower edge and stay under **Activity** on the right, behind *Results*. Look there after every solve.

## Which version do you have?

The window says *v0.11.0* in nearly all of them. **The course and every page with a mark at its top are checked on the first one, the official release.** What each page can do there is on [one list](release.md). "Today" and "develop" in the texts mean the third, and "with our pull requests" the fourth.

| Version | How to recognise it |
|---|---|
| **The official release, [v0.11.0](https://github.com/tangency-labs/fieldcraft/releases/tag/v0.11.0) of 16 December 2026. Take this one** | *Material* opens an empty form, without a library |
| The preview ("nightly") of [23 December](https://github.com/tangency-labs/fieldcraft/releases/tag/v0.11.0-nightly.20261223.356.1) | no *Mass Properties* when you search for it (Ctrl+K), and *Fatigue* is grey |
| *Develop*, the version the programmers work on, built from the source | has both. After the solve of the runway beam the first picture says 0 MPa |
| Our test version: develop with the changes we have handed in and that are still being read (branch `claude/all-ready-check`) | after the same solve it shows the movement, and *Evaluate* has a button **Beam Stress**. It still shows a *safety factor* there: **do not use it**, shear and torsion are not in it. Our pull request no longer has one |

## The words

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
| **DOF** | degree of freedom, one way a node can move: 1, 2, 3 along X, Y, Z and 4, 5, 6 turning about them |
| **Reference point, coupling** | one point that stands for a whole face: what is done to the point is passed on to the face |
| **Tie** | two parts glued together, although their meshes do not match |

A number with # in front, such as #2202, is a question or a change on FieldCraft's own list. You can skip it.

## The examples

Seven have a section *Build it in the app*: nine to thirteen numbered steps, what to read at the end, and why each number is what it is. A good order: the runway beam (shortest), the portal frame, the bolted bracket, the heated plate, the stiffened plate (buckling), the panel (yielding), the pin in a hole (contact). The tower and the vessel are too large to type; their pages say how to open them.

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
- **Tests scatter.** Opposite sides of the same machined vessel differ by up to 70 %.

## Before you sign a result

**[FieldCraft today](today.md):** what you can sign, what to check twice, and what not to use it for, on one page, for the official release.

[A one-page checklist](trust/README.md) to go through before you sign a result, here and at work, and [the eight rules](trust/rules.md) behind it, each with a small example. Read
the rules first, and go through the checklist at the end of each example. The bolted bracket and the heated plate show how.

[What stands behind "ready today"](trust/ready.md): the five kinds of job FieldCraft can do now, with at least two proofs for each and where they end.

[What is proven, and what is not](trust/coverage.md): every analysis against every kind of element, with the exact solution or published benchmark that checks it, and the empty cells.

[Does the load arrive as typed?](trust/loads.md) Every way to load and hold a part, on a coarse and uneven mesh.

[The published benchmarks](trust/benchmarks.md) NAFEMS, MacNeal and Harder: which are checked, which we ran, which are missing.

[Which joint should I use?](trust/which-joint.md) Glued, touching, bolted, or a rod that only pulls: when to take which, and what each hides.

[Does a joint pass on what it should?](trust/joints.md) Ties, reference points, contact and connectors, and what proves each.

[Is the number on the screen the right one?](trust/readouts.md) Every place where a result is read, against exact solutions.

[Does the result still belong to the model?](trust/changes.md) What happens to results, supports and loads when something is changed, a CAD file is opened again, or the model is saved and undone.

[A steel beam, column or tube against the Eurocode](steel/README.md): a small sheet beside the program, checked against printed books and tables.

[Pipe elbows](elbow/README.md): five sizes, bent both ways and under pressure, against theory and strain gauges, and how fine the mesh has to be.

[What the program won't tell you](course/silent.md): five finished-looking models that are wrong, two minutes each.

[How fine must the mesh be?](trust/mesh/README.md) An element size to start with for each kind of part, and how well the program could warn by itself.

[Where FieldCraft is wrong and does not say so](trust/silent.md): 76 known cases on one page, with the ten most likely on top, the size of each error and what to do.

## Twenty-three whole jobs

Written as for a client: the result first, a check beside every number, and what the program could not do.

| Job | In one line |
|---|---|
| [Welded lifting bracket](job-bracket/README.md) | Strength, deflection and fatigue to the Eurocodes. One weld decides, at a place no stress picture shows |
| [Stepped shaft with a keyway](job-shaft/README.md) | Bending that turns, torque, critical speed. Strong enough, not stiff enough |
| [Post on a base plate](job-post/README.md) | From a STEP file to bricks. Mostly a list of where a user gets stuck |
| [Steel platform](job-platform/README.md) | Beams on a shell deck, and all in shells. As drawn it sways too much and its corners are overloaded; three changes make it pass. The quick model hides the stress in its columns |
| [Sheet-metal channel](job-channel/README.md) | From a thin solid to shells, checked against a fine solid mesh |
| [Frame under a motor and pump](job-frame/README.md) | All load combinations. On four feet it shakes near the running speed |
| [Lifting lug on a shackle pin](job-lug/README.md) | Contact and yielding, against a measured pin joint. The hole has to be smaller |
| [Hub shrunk on a motor shaft](job-hub/README.md) | Press fit and torque until it slips. The fit on the drawing is too loose |
| [Shelf under a shock](job-shock/README.md) | The shock does 1.7 times what the still load does |
| [Fan on a console](job-fan/README.md) | Out of balance, over a range of speeds. A thicker plate cures it, a weight on a spring does not |
| [Plastic snap-fit hook](job-clip/README.md) | Pushed over an edge until it snaps in. The push is half as large again as the design guide says |
| [Hydraulic cylinder](job-cylinder/README.md) | Pressure, yielding, bursting, life. One overload makes it last |
| [Hot pipe with an elbow](job-pipe/README.md) | Loads on its anchors, and the stress in the elbow against strain gauges |
| [Pressure vessel on two saddles](job-saddle/README.md) | Pressure, weight and a full filling, one nozzle. The saddle is fine, the nozzle is not. Against printed formulas and three measured vessels |
| [Open steel tank](job-tank/README.md) | Full of water, and empty in the wind: the stress is tiny and the wall still buckles |
| [Steel arm between hot tank and cold wall](job-hot-arm/README.md) | Heat and the stress of a part that cannot grow. Bare it holds, insulated it does not |
| [Equipment bracket on a truck](job-truck/README.md) | Random vibration, fatigue, one shock. The life hangs on a damping nobody knows |
| [Bolted pipe flange with a gasket](job-flange/README.md) | From tightening to pressure. The pressure nearly opens the gasket inside, and a simple model hides it |
| [Hanger on two preloaded bolts](job-bolt/README.md) | Contact, friction, yielding, against a measured bolt and hanger. It holds |
| [Column foot that opens on one side](job-foot/README.md) | A base plate on concrete, four anchors, wind. The anchors pull harder than the textbook's stiff plate says, and glued to the concrete they seem to do nothing |
| [Sheet-metal machine cover](job-cover/README.md) | From the STEP file to a report, all in the official release. It swings just where the motor shakes; five longer stiffeners cure it |
| [Motor bracket milled from aluminium](job-motor/README.md) | From the STEP file to a report, all in the official release. It nods at the speed of its motor, and its foot would crack; a thicker wall cures both |
| [Bracket from a messy supplier file](job-cleanup/README.md) | Overlap, gap, duplicate, loose bolt and engraving cleaned up in 25 steps |

**[A report for the client](report/README.md):** an empty template with the checks a reviewer looks for, and three reports filled in.

[What a job takes](effort.md): mesh, forms, time, memory and accuracy of each job, and which one to start from.

[How close is FieldCraft to professional use?](gaps.md) Which kinds of job are ready today, which are not, and the ranked list of what is missing.

[From imported CAD to a good mesh](meshing/README.md): seven steps between opening a STEP file and a mesh you can trust.

[Values from design codes that nobody has looked up yet](code-values.md): 28 values, and which conclusion hangs on each.

## For those who like scripts

Each folder has the scripts that build the model; the meshes are our own, the sources are cited, not copied. Run them inside the folder with `FC` set to the command line tool, for example `FC=path/to/fieldcraft-cli python3 beam.py`. With `SAVE=name.fieldcraft` a script saves its last model, to open in the app.
`steps.json` is the same model as the numbered steps: `fieldcraft-cli run steps.json --results`. Built on develop 816c2382 (December 2026); the jobs and the course were run again on f849ffb0 on 1 January 2027, with the same numbers.
