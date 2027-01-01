# Where FieldCraft is wrong and does not say so

Every case we know in which today's FieldCraft gives a wrong or misleading number **without a warning**. Checked on develop 816c2382 of 30 December 2026. After the merges of 31 December (f849ffb0) we ran them all again on our merged version: every fix and warning was still there. Cases 65 to 67 were found in the night after. On 1 January cases 5 and 35, and the life in case 64, got a warning; we ran them again on the merged version. Case 68 was found the same night. AI-assisted.

**68 cases on today's version.** We merged our open pull requests that are ready, and one draft that only waits for another of them, into one test version (branch [`claude/all-ready-check`](https://github.com/Wookie1974/fieldcraft/tree/claude/all-ready-check), no code from other contributors), and ran the cases again: **16 are gone there, 35 give a warning, and 17 stay silent.** [Who the 17 wait for](#the-17-that-stay-silent-and-who-they-wait-for) is at the end of the tables. Numbers 52 to 64 were found last; the older cases keep their numbers because the course points to them.

The most likely ones for a structural engineer come first. In most of them the solver is right and the message is missing. The [checklist](README.md) has the habits that catch nearly all of them.

**The six habits that catch most of this page:**

1. Quadratic elements, or *Incompatible modes*, for everything that bends.
2. Compare the reactions and the total mass with your own numbers.
3. Read both faces of a shell, and beams by their section forces.
4. Compare the largest stress with the yield stress yourself.
5. Look at the moved shape at scale 1.
6. Fill in every temperature and every unit.

**Checked:** ● run again today (48 of them) · ○ measured on this same version on 28 to 30 December, not run again · ◌ from an older version or read in the code, not run again.

## Very likely: ordinary static jobs

| | What you see | How wrong it was | What to do today | Fix | With our open pull requests | |
|---|---|---|---|---|---|---|
| 1 | Bending with linear bricks (hex8) or flat shells (quad4), the default elements | deflection 70 % of the real one, down to 9 % with one element through a long bar; frequency 20 % too high | order 2, or *Incompatible modes* in the section | PR 2202, #2210 | **warned** | ● |
| 2 | Bending with linear tetrahedra (tet4) | deflection 35 %, four times finer still 89 % | tet10 | PR 2214 | **warned** | ● |
| 3 | The stress in a linear step goes far past yield | 1,004 MPa shown in a steel of 250 | compare with yield, then a nonlinear step | #2203 | still there | ● |
| 4 | Beams are left out of the largest stress and the safety factor | 10.8 MPa shown, 100 MPa in the beam; safety 6.2 shown, 1.3 real in a platform | read the section forces of the beams | PR 1956 warns, also in the legend; PR 2327 gives each beam's stress and factor (1.32 for the columns) | **warned** | ● |
| 5 | A shell's largest stress is that of its top face only | 58 MPa shown, 162 underneath | *Element results* in *Probe*, both faces | PR 1956 (the warning, new on 1 January); #1937, draft PR 1940 (the number) | **warned** | ● |
| 6 | The highest stress sits in a sharp corner, and grows with every finer mesh | 35 MPa, then 114 | model the fillet, or read the stress a little away | #1652, PR 1698 from another contributor; PR 2234 for fatigue | still there | ● |
| 7 | The moment at the clamp of a beam or a shell is missing from the reactions | 0 instead of 16,667 N mm | take it from the element at the clamp | PR 1956 | **gone** | ● |
| 8 | A part that stands on springs shows no reaction at all | 0 of 1,000 N, and a warning about something else | force = stiffness × movement | PR 1995 | **gone** | ● |
| 9 | A force typed in *per node* depends on the mesh | 21,000 N instead of 1,000 | *Total*, and look at the reactions | PR 2279 warns | **warned** | ● |
| 59 | A force given in *total* on picked nodes instead of the face is shared equally, node by node. On a mesh with unequal elements it acts off the centre and bends the part | 204 and −4 MPa on the two sides of a bar pulled with 100; 22 and −3 in a flat (2D) sheet pulled with 10 | pick the face. The app does that by itself; scripts and AI agents that pick nodes by their coordinates fall into it | PR 2279 warns | **warned** | ● |
| 60 | A force given in *total* on an edge, such as the end of a sheet, is shared equally by the edge's nodes | 19 and 1 MPa on the two sides of a sheet pulled with 10, elements 1 to 8 long | an even mesh along the edge, or load a face | #2305, PR 2306 | **gone** | ● |
| 53 | The weight of a machine modelled as a point mass is left out when gravity acts on a picked body | 0.77 N instead of 10.58 | compare the reactions with the total weight. Gravity without a set takes the point masses, but the load form asks for a set (PR 2107); so put the machine's weight on as a force | PR 2279 warns | **warned** | ● |
| 54 | A spring put under a face counts once per node | 1,000 N/mm became 21,000 on one mesh and 65,000 on the next | put it on a reference point coupled to the face | PR 2279 warns | **warned** | ● |
| 55 | A mass put on a face counts once per node | first frequency 309 or 178 Hz instead of about 1,100 | the same | PR 2279 warns | **warned** | ● |
| 63 | A changed STEP file is opened again and meshed again. The change numbered its faces anew, and **the support and the load are on each other's faces** | 30 MPa shown, 51 real, after a small notch. The opening warns once, the solve never | after every changed CAD file look at each support and load, and compare the moment of the reactions too ([table](changes.md)) | #2307, PR 2308 | **warned** | ● |
| 62 | A changed CAD file is opened again and not meshed again: the old shape is solved. A body that is gone from the file stays in the model | 0.093 mm shown, 0.162 real, for a plate that became 20 % longer | mesh all bodies again after opening | #2307, PR 2308 | **warned** | ● |
| 10 | A slender part above its buckling load looks fine in a linear step | a strut at three times its buckling load: 55 MPa, 0.1 mm | always run a buckling step for thin parts | #2203; PR 2160 for the nonlinear step | still there | ● |
| 65 | The stress of a part that bends, after an *implicit dynamic* step: a sudden load, a shock | 2.3 MPa shown, about 20 real, with one good element through a 5 mm shelf; 13 with four. The movement is right | take the stress from a static step, times the ratio of the movements ([job](../job-shock/README.md)) | #2349, PR 2350 warns | **warned** | ● |
| 58 | A thin plate or wall in linear bricks (hex8, the default) buckles far too late | 2.8 times the real load with 16 × 16 × 2 elements, 7.9 times with 8 × 8 × 2. Dangerous: it looks safe | *Incompatible modes* in the section, or order 2; for thin walls shells | PR 2202 | **warned**⁴ | ● |
| 11 | A buckling load from a coarse mesh is too high | 5.4 times the load instead of 3.1, with two elements in each half wave of a tank | four or more per half wave, then a finer mesh | PR 2279 warns | **warned** | ● |
| 12 | A linear step for a part that visibly bends, or a nonlinear one with *Large displacements* off | 399 mm shown, 241 exact; a [snap-fit hook](../job-clip/README.md) that never snaps, 61 N instead of 90 | nonlinear step | #2203 | still there | ● |
| 13 | Two parts have no contact, and one passes through the other | 3 mm deep, reaction 0 | scale 1, seen from the side | #2274 | still there | ● |
| 14 | The support form labels a rotation mm, and reads it in radians | 1 typed for one degree turns the part by 57 | degrees × 0.01745, and look at the moved shape | PR 2111 | **gone**¹ | ○ |
| 15 | Colours of a contour differ from the legend | about one band | read numbers with *Probe*, not by colour | PR 1958 | **gone**¹ | ○ |
| 16 | A merged or imported assembly has overlapping bodies, the same body twice, or parts that touch nothing | the overlap, or the whole second body, counts twice in mass and stiffness | *Check Geometry*, and the mass | PR 1656 | **warned**¹ | ◌ |

## Likely on certain jobs

| | What you see | How wrong it was | What to do today | Fix | With our open pull requests | |
|---|---|---|---|---|---|---|
| | **Heat** | | | | | |
| 17 | The temperature at which a part was built is left empty. It is then 0 °C, not 20 | force 127 kN instead of 80 | type 20 °C in every material | #2217, PR 2218 | **warned** | ● |
| 18 | A library steel and a typed-in steel in one model | 28.8 MPa with no load at 20 °C | the same reference temperature everywhere | PR 2218 | **warned** | ● |
| 19 | Stress where two materials or thicknesses meet is an average of both | 0 shown, ±100 MPa real | read each material's own elements | #1942, PR 1956 | **warned**, from 5 % on | ● |
| | **Vibration** | | | | | |
| 61 | *Displacement magnitude* of a harmonic step is the position at one moment, not how far the part swings | 0.19 mm at a resonance with 4.61 | the field *Displacement amplitude*, which the app shows first | PR 1956 | **says so** | ● |
| 20 | A frequency sweep with too few points steps over the peak | 1.7 mm with 20 points, 7.3 with 100 | find the frequencies first, and put points there | PR 2212 | **warned** | ● |
| 21 | A random vibration table typed without its unit, in a millimetre model | 0.002 MPa instead of 17 | write `G²/Hz` behind every value | PR 2100 | **warned** | ● |
| 22 | The table starts above the first natural frequency | 4 MPa instead of 17 | compare the two | PR 2100 | **warned** | ● |
| 23 | The modes found hardly move in the direction shaken | 0 MPa instead of 17 | 90 % of the mass in that direction | PR 2100 | **warned** | ● |
| 24 | Thick shell plates list vibrations that do not exist | right up to the sixth, then all false | look at the moving mass of each mode | PR 2196 | **warned** | ● |
| 25 | Shells drawn off their middle surface, with lumped mass | frequencies up to 6 % too low | consistent mass, the default | PR 1935 | **gone** | ● |
| | **Bolts, contact, yielding** | | | | | |
| 26 | The second step does not list the tightening | plates open, bolt force halved | list it in every step | #2274 | still there | ● |
| 27 | The joint has slipped and the step ends normally | every node slips, the bolts carry the rest | compare slipping and closed nodes | #2274 | still there | ○ |
| 28 | A stress above what the material can carry, at the nodes | 305 MPa in a steel that stops at 250 | read the plastic strain | PR 2225 | **warned** | ● |
| 29 | A part strained past the end of its material curve | 6 times past it, still a normal result | compare the plastic strain with the curve | PR 2225 | **warned** | ● |
| 30 | A shrink fit with linear elements of different size loses its overlap | force 63 %, or 0 | the same divisions on both, or order 2 | #1939, PR 1943 | still there (draft PR 1943) | ● |
| 31 | A tie that ends in the middle of the other part's element passes the force, not the moment | 2.4 of 100 N mm arrive; only a warning about loose nodes | let mesh lines end where the tie ends | #1843 | still there | ● |
| 56 | Both sides of a contact are the same face, picked twice by mistake | every stress 0, reaction 0, and the solve finishes | look at both surfaces in the picture; reaction | PR 2279 warns | **warned** | ● |
| | **Rubber** | | | | | |
| 52 | Rubber, or any Poisson's ratio near 0.5, in ordinary elements | a rubber pad 40 times too stiff; at 0.49 the movement is 4 % off and the stress three times too high | *Hybrid* in the section, with tet10 or hex20 | #2303, PRs 2202 and 2214 | **warned** in linear elements³ | ● |
| | **Shells, beams, tanks** | | | | | |
| 32 | A ribbed plate made into shells: the ribs hang on a few nodes | 46 % too soft | count the junction edges in the reply; mesh in solids | #2193, PR 2200 | **gone**¹ | ○ |
| 33 | A stiffened plate made into shells loses its thickest wall, here the base plate, when no largest thickness is given | 55 % of the part missing | compare the area with the drawing; type *max thickness* | PR 2281 | **warned**¹ | ○ |
| 34 | A quad shell mesh covers bolt holes with flat elements | three of four holes gone at one size | look at every hole in the mesh | PR 1563 | **gone**¹ | ○ |
| 35 | A beam that goes on from one shell node | 12 to 157 times too soft, worse with every finer mesh | a coupling over the whole edge | PR 1941 (no longer a draft) | **warned** | ● |
| 68 | A pipe, a web or a panel in shells (`quad4`) that are longer than wide, bent in their own plane | a [pipe](../job-pipe/stiff.py) with pieces twice as long as its diameter moves 41 % too little, as long as it 14 % | pieces half as long as the diameter, or shorter | PR 2202 (new on 1 January) | **warned** | ● |
| 36 | Water pressure with the level part-way up an element | 0 instead of 50 N, 1,076 instead of 1,250 | a mesh line at the water level | PR 1934 | **gone** | ● |
| 37 | Rolled I sections without their root radius | area and bending 3 to 5 % low, torsion 19 to 29 % | table values as a general section | #2005, PR 2010 | still there (draft PR 2010) | ● |
| 38 | A stiffener drawn as a beam under a plate, without its offset | bends 3 to 4 times too far | draw it in shells | #2259 | still there | ● |
| 39 | S355 from the library | strength 510 MPa; the corrected design standard says 490, the steel standard 470 | 490, or 470 where the National Annex asks for it | PR 2004 | **gone** | ● |
| | **Fatigue** | | | | | |
| 40 | The life in a sharp corner | 5.2 million cycles, then 0.13 with a finer mesh | nominal or hot-spot stress | PR 2234 | **warned** | ● |
| 64 | The stress and the life at a hole or fillet with linear elements, as FieldCraft starts | stress up to 21 % too low, **life up to 14 times too long**: 244 million cycles for 17, with four bricks along a quarter of the hole | order 2, and eight elements along a quarter of the hole ([numbers](coverage.md)) | the life: PR 2234 (new on 1 January); the stress: #1652, PR 1698 from another contributor, on request only | life **warned**, stress still there | ● |
| 41 | Loads that do not go up and down together, such as a turning shaft with steady torque | the wrong place is named | by hand | #1723, PR 1893 | still there | ○ |

## Rare

| | What you see | How wrong it was | What to do today | Fix | With our open pull requests | |
|---|---|---|---|---|---|---|
| 42 | A result exported in millimetres and read back | 1,000 times too large | give the unit when importing | PR 2132 | **gone** | ● |
| 43 | A bent beam in an explicit step | 1.0 MPa shown, 20 or more real | section forces | PR 2127 | **gone** | ● |
| 66 | Temperatures or stresses copied from another step (*Map Initial Field*), and then a **finer mesh**. They sit on node numbers, and the new mesh uses the same numbers for other places | a bar that cools moves 0.0075 mm instead of 0.0600. With a coarser mesh the program warns | copy them again after every new mesh | #1714, PR 1715 from another contributor | still there | ● |
| 67 | The same copy, when the step it came from was changed and solved again | the old temperatures stay: 0.060 mm instead of 0.120 | copy them again | asked on #1714 | still there | ● |
| 44 | Large assemblies: faces on the two sides of a thin plate tied together | 2,070 ties where 747 faces touch | check the number of ties | PR 2050 | **gone**¹ | ○ |
| 45 | *Tet Mesh* joins parts that are a hair apart, or overlap a little, as if they touched | a gap of 0.1 mm or an overlap of 0.2 mm closed at size 4, not at size 3 | *Check Geometry* first | PR 2290 | **warned**¹ | ○ |
| 46 | *Octree* on bodies that touch: the mesh is open between them | not joined at all | *Partitioned Mesh* | PR 1997 | **warned**¹ | ○ |
| 47 | Curved tet10 elements on a coarse mesh | 0.3 % at 22.5° per element, up to 2 % at 45° | four or more elements per quarter circle | #1908 | still there | ● |
| 48 | A strongly twisted strip of flat shells | bends 3 % too far on a published test strip, even with the finest mesh | finer mesh, or solids | #1077 | still there | ● |
| 49 | The largest plastic strain names an element as a node | right value, wrong place | read it as an element | PR 1948 | **gone** | ● |
| 50 | Files for LS-DYNA: a metal goes on hardening past its table | that solver then shows more stress | add a flat last point | PR 1945 | **gone** | ● |
| 51 | Files for Nastran: the pressure on a pyramid does not name its face | two faces look alike | avoid pyramids at loaded faces | PR 1953 | **gone** | ● |
| 57 | A picture saved after the model was changed shows the old result with the new load arrows | whatever was changed | solve again before *Save Image*. Tables refuse in this state | #2304, PR 1956 | **warned** | ● |

¹ shown by the pull request's own tests in the merged version, not by a model of this page.

³ hex8, quad4 and tet4, when more than 5 % of the movement is lost. At a Poisson's ratio of 0.49 the movement is only 4 % off and the stress three times, and there it stays silent; so do quadratic elements very near 0.5, which move right and have wrong stresses. *Hybrid* is right in all of them.

⁴ hex8 only. With tet4 a column buckles at 1.6 times its load, still without a word.

## The 17 that stay silent, and who they wait for

| Waits for | Cases |
|---|---|
| An answer from the maintainers; we build nothing before it | 3, 10 and 12, a linear step past yield, past buckling or far moved (#2203); 13, 26 and 27, parts without contact, forgotten tightening, a joint that slips (#2274); 38, beam offsets (#2259, finished on a fork branch); 47, curved tet10 (#1908); 48, twisted flat shells (#1077) |
| A word on a draft of ours that is finished | 30, shrink fits with straight facets (PR 1943); 37, root radius of I sections (PR 2010) |
| Other contributors | 6 and 64, stress in a sharp corner and on a coarse mesh (#1652, PR 1698; the life in both is warned of by PR 2234); 31, a tie that loses the moment (#1843, its reporter has a patch); 41, loads that do not go up and down together (PR 1893); 66 and 67, copied temperatures that no longer fit (#1714, PR 1715) |

None of these fits as a small warning into a pull request of ours that is already open. Those that did are in: 5, 17, 19, 35, 46, 52, 57, 61 and the life in 64.

**Which of them an ordinary job meets first.** Our own judgement, by how often such a model is built and how wrong it gets:

| | Case | Why there |
|---|---|---|
| 1 | 3, a linear step past yield | every strength check; nothing says it |
| 2 | 12, a step that bends far | thin parts, plastics, and yielding: with *Large displacements* off a [cylinder](../job-cylinder/README.md) past its bursting pressure ends normally, its bore 140 metres wider |
| 3 | 10, past buckling | every slender part under pressure |
| 4 | 6 and 64, stress in a corner or on a coarse mesh | nearly every part has one; the number is read as the part's |
| 5 | 13, no contact between two parts | every assembly; seen at scale 1 |
| 6 | 31, a tie that loses the moment | brackets on plates, when the meshes do not fit |
| 7 | 26 and 27, forgotten tightening, a joint that slips | bolted joints |
| 8 | 38, a stiffener drawn as a beam | stiffened plates in frames |
| 9 | 37, root radius of I sections | every rolled beam, but 3 to 5 % in bending; only torsion is far off |
| 10 | 30, shrink fits | only with linear elements |
| 11 | 41, loads out of step | turning shafts |
| 12 | 66 and 67, copied temperatures | heat first, then stress, and a new mesh in between |
| 13 | 47 and 48, curved tet10, twisted flat shells | small, and gone with a finer mesh or solids |

## Taken off the list

- **Fatigue life of a shell:** the number is still that of the top face, but the program says so. PR 2105 makes it right.
- **Sets of old node numbers after a new mesh:** the solve is now refused with a clear message.
- **A load path that ends below 1:** the step does what it was told. Compare the reactions with the full load.
- **Loads that cancel:** the other way round, a right result with a false warning. PR 2001.

Calculation times, refused models and forms that are hard to read are not here; see [the gaps](../gaps.md).

## Run it again

Set `FC` to the command line tool. `silent3.py` has numbers 52 to 56, `silent4.py` 17 and 57, `silent5.py` 58, `silent6.py` 59, `silent7.py` 60, `silent8.py` 62 and 63, `notch/notch.py` 64, `silent9.py` 65, `silent10.py` 66 and 67. `silent.py` has the beams, springs, buckling, water, sweep, thick and offset shells, two bonded layers, the beam on one shell node, the re-import and the explicit beam. `silent2.py` has the shrink fit, the tie, the twisted strip, the curved tet10, both solver files, the plastic strain, the direction of shaking and the stiffener. `checks.py` has the elements,
yield, both faces of a shell, the sharp corner, the load per node, the large movement, the reference temperature and the material curve. The `traps.py` of the [bolt](../job-bolt/README.md) and [truck](../job-truck/README.md)
jobs, and `job.py traps` of the [hot arm](../job-hot-arm/README.md) and the [tank](../job-tank/README.md) have the rest of the ● rows; the strength of S355 was read in the program's own data file.
When a pull request is merged, run its row again and take it off.
