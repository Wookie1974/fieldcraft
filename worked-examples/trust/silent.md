# Where FieldCraft is wrong and does not say so

> **In the official release v0.11.0:** ◐ works with a change. The cases with a script were run again and are the same. Those about fatigue, and case 43, can't happen there. **Two more can,** both named on the page. [All pages](../release.md)

Every case we know in which today's FieldCraft gives a wrong or misleading number **without a warning**: 76 of them. In most the solver is right and only the message is missing. FieldCraft develop, January 2027. AI-assisted.

**In the official release v0.11.0 there are two more.** Both are cured in the newest version.

- **A set made of typed node or element numbers** stands for other places after the part is meshed again. Click faces and bodies instead; those sets follow the mesh.
- **The form *Probe* ignores its field *Frame* in a nonlinear step** and gives the final state for every increment: 100 MPa at a quarter of the load, where 25 is right. The picture, its legend and *Path* are right. A click on the model gives the final state too, but says so: *Solved final state*.

The last column says what our [test version](../README.md#which-version-do-you-have) does, with the changes we have handed in: **right** in 17 cases, it **warns** in 42, and 17 stay **silent**: [how to catch those yourself](rules.md#what-it-still-does-not-tell-you). Counted again on the evening of 1 January, with our 78 ready changes on that day's FieldCraft; the warning for 38 came that night, those for 75 and 76 on 2 January. The cases keep their numbers, because other pages point to them. Words like hex8 or tie: [the words](../README.md#the-words).

## The ten you will meet first

On today's version, by how often such a model is built and how wrong it gets. Our own judgement.

| | What goes wrong | Cases |
|---|---|---|
| 1 | Anything that bends, in the elements the program starts with: too stiff, and the stress too low | 1, 2 |
| 2 | A linear step past yield: 1,004 MPa in a steel of 250 | 3 |
| 3 | The largest stress leaves out the beams and the underside of shells | 4, 5 |
| 4 | The stress or the life in a sharp corner, or on a coarse mesh at a hole or in an elbow | 6, 40, 64, 73 |
| 5 | A slender part past its buckling load looks fine; in hex8 a buckling step says it holds 2.8 times as much as it does | 10, 58 |
| 6 | A force, mass or spring that counts once for every node | 9, 54, 55 |
| 7 | A part that bends far, in a linear step | 12 |
| 8 | Two parts with no contact between them, glued where they only touch, or the same part twice | 13, 74, 16 |
| 9 | A temperature field left empty | 17, 18, 76 |
| 10 | A changed CAD file: the old shape is solved, or support and load change places | 62, 63 |

## Six habits that catch most of them

1. Quadratic elements, or *Incompatible modes*, for everything that bends.
2. Compare the reactions and the total mass with your own numbers.
3. Read both faces of a shell, and work out the stress of beams from their bending moment.
4. Compare the largest stress with the yield stress yourself.
5. Look at the moved shape at scale 1.
6. Fill in every temperature and every unit.

## Ordinary static jobs

| | What you see | How wrong it was | What to do | With our pull requests |
|---|---|---|---|---|
| 1 | Bending with linear bricks (hex8) or flat shells (quad4), the default elements | deflection 70 % of the real one, down to 9 % with one element through a long bar; frequency 20 % too high | order 2, or *Incompatible modes* in the section | warns |
| 2 | Bending with linear tetrahedra (tet4) | deflection 35 %, four times finer still 89 % | tet10 | warns |
| 3 | The stress in a linear step goes far past yield | 1,004 MPa shown in a steel of 250 | compare with yield, then a nonlinear step | silent |
| 4 | Beams are left out of the largest stress and the safety factor | 10.8 MPa shown, 100 MPa in the beam; safety 6.2 shown, 1.3 real in the columns of a platform | work the beam's stress out by hand from its bending moment | warns |
| 5 | A shell's largest stress is that of its top face only | 58 MPa shown, 162 underneath | both faces by the command line ([rule 7](rules.md#7-read-both-faces-of-a-shell)); with our pull requests in *Probe*, field *Elements*, and in the legend (PR 2012) | warns |
| 6 | The highest stress sits in a sharp corner, and grows with every finer mesh | 35 MPa, then 114 | model the fillet, or read the stress a little away | silent |
| 7 | The moment at the clamp of a beam or a shell is missing from the reactions | 0 instead of 16,667 N mm | take it from the element at the clamp | right |
| 8 | A part that stands on springs shows no reaction at all | 0 of 1,000 N, and a warning about something else | force = stiffness × movement | silent; our draft PR 1995 cures it |
| 9 | A force typed in *per node* depends on the mesh | 21,000 N instead of 1,000 | *Total*, and look at the reactions | warns |
| 10 | A slender part above its buckling load looks fine in a linear step | a strut at three times its buckling load: 55 MPa, 0.1 mm | always run a buckling step for thin parts | silent |
| 11 | A buckling load from a coarse mesh is too high | 5.4 times the load instead of 3.1, with two elements in each half wave of a tank | four or more per half wave, then a finer mesh | warns |
| 12 | A linear step for a part that visibly bends, or a nonlinear one with *Nonlinear geometry* off | 399 mm shown, 241 exact; a [snap-fit hook](../job-clip/README.md) that never snaps, 61 N instead of 90 | nonlinear step | silent |
| 13 | Two parts have no contact, and one passes through the other | 3 mm deep, reaction 0 | scale 1, seen from the side | silent |
| 14 | The support form labels a rotation mm, and reads it in radians | 1 typed for one degree turns the part by 57 | degrees × 0.01745, and look at the moved shape | right |
| 15 | Colours of a contour differ from the legend | about one band | read numbers with *Probe*, not by colour | right |
| 16 | A merged or imported assembly has overlapping bodies, the same body twice, or parts that touch nothing | the overlap, or the whole second body, counts twice in mass and stiffness | *Check Geometry*, and the mass | warns |
| 53 | The weight of a machine modelled as a point mass is left out when gravity acts on a picked body | 0.77 N instead of 10.58 | compare the reactions with the total weight. Put the machine's weight on as a force | warns |
| 54 | A spring put under a face counts once per node | 1,000 N/mm became 21,000 on one mesh and 65,000 on the next | put it on a reference point coupled to the face | warns |
| 55 | A mass put on a face counts once per node | first frequency 309 or 178 Hz instead of about 1,100 | the same | warns |
| 58 | A thin plate or wall in linear bricks (hex8, the default) buckles far too late | 2.8 times the real load with 16 × 16 × 2 elements, 7.9 times with 8 × 8 × 2. Dangerous: it looks safe | *Incompatible modes* in the section, or order 2; for thin walls shells | warns |
| 59 | A force given in *total* on picked nodes instead of the face is shared equally, node by node. On a mesh with unequal elements it acts off the centre and bends the part | 204 and −4 MPa on the two sides of a bar pulled with 100; 22 and −3 in a flat (2D) sheet pulled with 10 | pick the face. The app does that by itself; scripts and AI agents that pick nodes by their coordinates fall into it | warns |
| 60 | A force given in *total* on an edge, such as the end of a sheet, is shared equally by the edge's nodes | 19 and 1 MPa on the two sides of a sheet pulled with 10, elements 1 to 8 long | an even mesh along the edge, or load a face | right |
| 62 | A changed CAD file is opened again and not meshed again: the old shape is solved. A body that is gone from the file stays in the model | 0.093 mm shown, 0.162 real, for a plate that became 20 % longer | mesh all bodies again after opening | warns |
| 63 | A changed STEP file is opened again and meshed again. The change numbered its faces anew, and **the support and the load are on each other's faces** | 30 MPa shown, 51 real, after a small notch. The opening warns once, the solve never | after every changed CAD file look at each support and load, and compare the moment of the reactions too ([table](changes.md)) | warns |
| 65 | The stress of a part that bends, after an *implicit dynamic* step: a sudden load, a shock | 2.3 MPa shown, about 20 real, with one good element through a 5 mm shelf; 13 with four. The movement is right | take the stress from a static step, times the ratio of the movements ([job](../job-shock/README.md)) | warns |
| 70 | The table of *Reactions* and the values of a clicked node, left open while the model is changed and solved again | the load was halved and solved again: still 1,000 N and 0.836 mm beside a picture with 0.418. No mark | press *Reactions* again, click the node again, after every solve | right (PR 2361): marked as old, and sums over a new mesh are refused |
| 71 | Two bodies meshed apart and **tied** where they touch, when one overhangs the other: a cap on a narrower post, a flange, a lid. *Auto Hex* makes such ties by itself | the post's foot holds 485 N m of a 608 N m moment, 20 % short, and its bending stress with it; a plain block test 11.5 % short ([script](silent12.py)). The force is right | compare the moment of the reactions with the loads' own. Make the smaller surface the tie's secondary one: then it is exact | warns (PR 2279); the same cause as 31; the fix is #1843, from its reporter; on our fork *Auto Hex* ties the smaller surface as secondary |
| 72 | A mass or a load on a reference point, *kinematically* coupled to a face that shares an edge with a **clamped** face, in a mesh read from a file and not lying along the axes | the point can no longer turn about that edge: lowest frequency 10,938 Hz instead of 4,970, a turn of 0 instead of 0.0023 ([script](random/vib.py)) | let the coupled face stop short of the clamped one, or turn the part along the axes | right (PR 2386) |
| 73 | The stress in a pipe elbow in shells, with a mesh that looks fine | with 16 elements round the pipe 3.4 shown for 4.6, and 19 to 38 % too little round the pipe in five sizes; with 24 still 10 to 20 % | 48 round the pipe and 36 along 90 degrees ([elbows](../elbow/README.md)). For other parts: [how fine must the mesh be](mesh/README.md) | silent |
| 74 | Two parts that only touch, **glued** with a *Tie*, or meshed in one piece. *Partitioned Mesh* and *Auto Hex* join touching bodies by themselves | the anchors of a [column foot](../job-foot/README.md) carry 6 kN instead of 279: the concrete pulls the plate down. A vessel glued to its saddle shows half the stress at the saddle's end | look at the stress across the joint: where it is positive, real parts would open. Then use contact ([which joint?](which-joint.md)) | silent |

## Certain jobs

| | What you see | How wrong it was | What to do | With our pull requests |
|---|---|---|---|---|
| | **Heat** | | | |
| 17 | The temperature at which a part was built is left empty. It is then 0 °C, not 20 | force 127 kN instead of 80 | type 20 °C in every material | warns |
| 18 | A library steel and a typed-in steel in one model | 28.8 MPa with no load at 20 °C | the same *Stress-free temperature* everywhere | warns |
| 75 | A temperature that follows a curve over time (an *Amplitude*), in °C or °F. The curve multiplies kelvins: half of 100 °C is −87 °C | 13.4 °C instead of 36.6 in [a NAFEMS test](benchmarks.md) | set the unit to K for such a step, or give the curve as T(t) / T with both in kelvin | warns |
| 76 | The start temperature of a heat step over time is left empty. The whole part then starts at 0 °C, not 20 | up to 20 degrees too cold, most at the start | type it in | warns |
| 19 | Stress where two materials or thicknesses meet is an average of both | 0 shown, ±100 MPa real | read each material's own elements | warns |
| | **Vibration** | | | |
| 20 | A frequency sweep with too few points steps over the peak | 1.7 mm with 20 points, 7.3 with 100 | find the frequencies first, and put points there | warns |
| 21 | A random vibration table typed without its unit, in a millimetre model | 0.002 MPa instead of 17 | write `G²/Hz` behind every value | warns |
| 22 | The table starts above the first natural frequency | 4 MPa instead of 17 | compare the two | warns |
| 23 | The modes found hardly move in the direction shaken | 0 MPa instead of 17 | 90 % of the mass in that direction | warns |
| 24 | Thick shell plates list vibrations that do not exist | right up to the sixth, then all false | look at the moving mass of each mode | warns |
| 25 | Shells drawn off their middle surface, with lumped mass | frequencies up to 6 % too low | consistent mass, the default | right |
| 61 | *Displacement magnitude* of a harmonic step is the position at one moment, not how far the part swings | 0.19 mm at a resonance with 4.61 | the field *Displacement amplitude*, which the app shows first | warns |
| | **Bolts, contact, yielding** | | | |
| 26 | The second step does not list the tightening | plates open, bolt force halved | list it in every step | silent |
| 27 | The joint has slipped and the step ends normally | every node slips, the bolts carry the rest | compare slipping and closed nodes | silent |
| 28 | A stress above what the material can carry, at the nodes | 305 MPa in a steel that stops at 250 | read the plastic strain | warns |
| 29 | A part strained past the end of its material curve | 6 times past it, still a normal result | compare the plastic strain with the curve | warns |
| 30 | A shrink fit with linear elements of different size loses its overlap | force 63 %, or 0 | the same divisions on both, or order 2 | silent |
| 31 | A tie that ends in the middle of the other part's element passes the force, not the moment | 2.4 of 100 N mm arrive; only a warning about loose nodes | let mesh lines end where the tie ends, or make the smaller surface the secondary one | warns (PR 2279, since 1 January); the same cause as 71 |
| 56 | Both sides of a contact are the same face, picked twice by mistake | every stress 0, reaction 0, and the solve finishes | look at both surfaces in the picture; reaction | warns |
| | **Rubber** | | | |
| 52 | Rubber, or any Poisson's ratio near 0.5, in ordinary elements | a rubber pad 40 times too stiff; at 0.49 the movement is 4 % off and the stress three times too high | *Hybrid* in the section, with tet10 or hex20 | warns |
| | **Shells, beams, tanks** | | | |
| 32 | A ribbed plate made into shells: the ribs hang on a few nodes | 46 % too soft | count the junction edges in the reply; mesh in solids | right |
| 33 | A stiffened plate made into shells loses its thickest wall, here the base plate, when no largest thickness is given | 55 % of the part missing | compare the area with the drawing; type *max thickness* | warns |
| 34 | A quad shell mesh covers bolt holes with flat elements | three of four holes gone at one size | look at every hole in the mesh | right |
| 35 | A beam that goes on from one shell node | 12 to 157 times too soft, worse with every finer mesh | a coupling over the whole edge | warns |
| 36 | Water pressure with the level part-way up an element | 0 instead of 50 N, 1,076 instead of 1,250 | a mesh line at the water level | right |
| 37 | Rolled I sections without their root radius | area and bending 3 to 5 % low, torsion 19 to 29 % | table values as a general section | silent |
| 38 | A stiffener drawn as a beam under a plate, without its offset | bends 3 to 4 times too far, and looks twice as highly stressed: 239 MPa for 117 in the [platform](../job-platform/README.md) | draw it in shells | warns |
| 39 | S355 from the library | strength 510 MPa; the corrected design standard says 490, the steel standard 470 | 490, or 470 where the National Annex asks for it | right |
| 68 | A pipe, a web or a panel in shells (`quad4`) that are longer than wide, bent in their own plane | a [pipe](../job-pipe/stiff.py) with pieces twice as long as its diameter moves 41 % too little, as long as it 14 % | pieces half as long as the diameter, or shorter | warns |
| 69 | A post (a beam) that stands on a plate by one node, and is twisted | its foot turns 600 times too far on an 8 × 8 plate, four times more with each finer mesh. Bending and pressing it are right | a coupling over the foot's real width | warns |
| | **Fatigue** | | | |
| 40 | The life in a sharp corner | 5.2 million cycles, then 0.13 with a finer mesh | nominal or hot-spot stress | warns |
| 41 | Loads that do not go up and down together, such as a turning shaft with steady torque | the wrong place is named | by hand | silent |
| 64 | The stress and the life at a hole or fillet with linear elements, as FieldCraft starts | stress up to 21 % too low, **life up to 14 times too long**: 244 million cycles for 17, with four bricks along a quarter of the hole | order 2, and eight elements along a quarter of the hole ([numbers](coverage.md)) | warns about the life, not the stress |

## Rare

| | What you see | How wrong it was | What to do | With our pull requests |
|---|---|---|---|---|
| 42 | A result exported in millimetres and read back | 1,000 times too large | give the unit when importing | right |
| 43 | A bent beam in an explicit step | 1.0 MPa shown, 20 or more real | section forces | right |
| 44 | Large assemblies: faces on the two sides of a thin plate tied together | 2,070 ties where 747 faces touch | check the number of ties | right |
| 45 | *Tet Mesh* joins parts that are a hair apart, or overlap a little, as if they touched | a gap of 0.1 mm or an overlap of 0.2 mm closed at size 4, not at size 3 | *Check Geometry* first | warns |
| 46 | *Octree* on bodies that touch: the mesh is open between them | not joined at all | *Partitioned Mesh* | warns |
| 47 | Curved tet10 elements on a coarse mesh | 0.3 % at 22.5° per element, up to 2 % at 45° | four or more elements per quarter circle | silent |
| 48 | A strongly twisted strip of flat shells | bends 3 % too far on a published test strip, even with the finest mesh | finer mesh, or solids | silent |
| 49 | The largest plastic strain names an element as a node | right value, wrong place | read it as an element | right |
| 50 | Files for LS-DYNA: a metal goes on hardening past its table | that solver then shows more stress | add a flat last point | right |
| 51 | Files for Nastran: the pressure on a pyramid does not name its face | two faces look alike | avoid pyramids at loaded faces | right |
| 57 | A picture saved after the model was changed shows the old result with the new load arrows | whatever was changed | solve again before *Save Image*. Tables refuse in this state | warns |
| 66 | Temperatures or stresses copied from another step (*Map Initial Field*), and then a **finer mesh**. They sit on node numbers, and the new mesh uses the same numbers for other places | a bar that cools moves 0.0075 mm instead of 0.0600. With a coarser mesh the program warns | copy them again after every new mesh | silent |
| 67 | The same copy, when the step it came from was changed and solved again | the old temperatures stay: 0.060 mm instead of 0.120 | copy them again | silent |

**52:** in linear elements, and only when more than 5 % of the movement is lost. *Hybrid* is right in all of them. **58:** hex8 only; with tet4 a column buckles at 1.6 times its load, still without a word.

Calculation times, refused models and forms that are hard to read are not here; see [the gaps](../gaps.md). Which change cures which case, and how each was checked: [for those who work on the program](silent-status.md).
