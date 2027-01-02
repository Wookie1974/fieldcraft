# The silent errors: who cures which

For those who work on FieldCraft. The cases themselves are on [the page for users](silent.md). The scripts were all run again on the evening of 1 January 2027, on our merged version; develop 24a0926a gives what it gave before. The one exception is the octree of three touching parts, which takes more than ten minutes on both and was stopped. AI-assisted.

The merged version is the branch [`claude/all-ready-check`](https://github.com/Wookie1974/fieldcraft/tree/claude/all-ready-check): the 78 of our open pull requests that are ready, on develop 24a0926a. No draft is in it any more, so case 8 is open again there, and no code from other contributors. All 6,322 tests pass on it, and 689 of the 699 reference values; the other ten are known failures of develop. The heavy tests pass as well, except a collection of parts that differs from its stored values on develop too; those of the `lbm` flow solver were not run.

**Checked:** ● run again (48 of them) · ○ measured on this same version on 28 to 30 December, not run again · ◌ from an older version or read in the code, not run again.

| | Case | Fix | In the merged version | |
|---|---|---|---|---|
| 1 | Bending with linear bricks (hex8) or flat shells (quad4), the default elements | PR 2202, #2210 | **warned** | ● |
| 2 | Bending with linear tetrahedra (tet4) | PR 2214 | **warned** | ● |
| 3 | The stress in a linear step goes far past yield | #2203 | still there | ● |
| 4 | Beams are left out of the largest stress and the safety factor | PR 1956 warns, also in the legend; PR 2327 gives each beam's stress from force and bending, without a safety factor since 1 January, because shear and torsion are not in it; PR 2377 of another contributor adds them | **warned** | ● |
| 5 | A shell's largest stress is that of its top face only | PR 1956 (the warning, new on 1 January); PR 2012 says it in the legend; #1937, draft PR 1940 (the number) | **warned** | ● |
| 6 | The highest stress sits in a sharp corner, and grows with every finer mesh | #1652, PR 1698 from another contributor; PR 2234 for fatigue | still there | ● |
| 7 | The moment at the clamp of a beam or a shell is missing from the reactions | PR 1956 | **gone** | ● |
| 8 | A part that stands on springs shows no reaction at all | draft PR 1995, after PR 1956 | still there | ● |
| 9 | A force typed in *per node* depends on the mesh | PR 2279 warns | **warned** | ● |
| 10 | A slender part above its buckling load looks fine in a linear step | #2203; PR 2160 for the nonlinear step | still there | ● |
| 11 | A buckling load from a coarse mesh is too high | PR 2279 warns | **warned** | ● |
| 12 | A linear step for a part that visibly bends, or a nonlinear one with *Nonlinear geometry* off | #2203 | still there | ● |
| 13 | Two parts have no contact, and one passes through the other | #2274 | still there | ● |
| 14 | The support form labels a rotation mm, and reads it in radians | PR 2111 | **gone**¹ | ○ |
| 15 | Colours of a contour differ from the legend | PR 1958 | **gone**¹ | ○ |
| 16 | A merged or imported assembly has overlapping bodies, the same body twice, or parts that touch nothing | PR 1656 | **warned**¹ | ◌ |
| 17 | The temperature at which a part was built is left empty. It is then 0 °C, not 20 | #2217, PR 2218 | **warned** | ● |
| 18 | A library steel and a typed-in steel in one model | PR 2218 | **warned** | ● |
| 19 | Stress where two materials or thicknesses meet is an average of both | #1942, PR 1956 | **warned**, from 5 % on | ● |
| 20 | A frequency sweep with too few points steps over the peak | PR 2212 | **warned** | ● |
| 21 | A random vibration table typed without its unit, in a millimetre model | PR 2100 | **warned** | ● |
| 22 | The table starts above the first natural frequency | PR 2100 | **warned** | ● |
| 23 | The modes found hardly move in the direction shaken | PR 2100 | **warned** | ● |
| 24 | Thick shell plates list vibrations that do not exist | PR 2196 | **warned** | ● |
| 25 | Shells drawn off their middle surface, with lumped mass | PR 1935 | **gone** | ● |
| 26 | The second step does not list the tightening | #2274 | still there | ● |
| 27 | The joint has slipped and the step ends normally | #2274 | still there | ○ |
| 28 | A stress above what the material can carry, at the nodes | PR 2225 | **warned** | ● |
| 29 | A part strained past the end of its material curve | PR 2225 | **warned** | ● |
| 30 | A shrink fit with linear elements of different size loses its overlap | #1939, PR 1943 | still there (draft PR 1943) | ● |
| 31 | A tie that ends in the middle of the other part's element passes the force, not the moment | #1843; PR 2279 warns (1 January) | still there; the warning is newer than our merged version (`silent2.py` with PR 2279: warned) | ● |
| 32 | A ribbed plate made into shells: the ribs hang on a few nodes | #2193, PR 2200 | **gone**¹ | ○ |
| 33 | A stiffened plate made into shells loses its thickest wall, here the base plate, when no largest thickness is given | PR 2281 | **warned**¹ | ○ |
| 34 | A quad shell mesh covers bolt holes with flat elements | PR 1563 | **gone**¹ | ○ |
| 35 | A beam that goes on from one shell node | PR 1941 (no longer a draft) | **warned** | ● |
| 36 | Water pressure with the level part-way up an element | PR 1934 | **gone** | ● |
| 37 | Rolled I sections without their root radius | #2005, PR 2010 | still there (draft PR 2010) | ● |
| 38 | A stiffener drawn as a beam under a plate, without its offset | PR 1941 warns (night of 1 January); the offset itself: #2259 | **warned**¹, newer than our merged version | ● |
| 39 | S355 from the library | PR 2004 | **gone** | ● |
| 40 | The life in a sharp corner | PR 2234 | **warned** | ● |
| 41 | Loads that do not go up and down together, such as a turning shaft with steady torque | #1723, PR 1893 | still there | ○ |
| 42 | A result exported in millimetres and read back | PR 2132 | **gone** | ● |
| 43 | A bent beam in an explicit step | PR 2127 | **gone** | ● |
| 44 | Large assemblies: faces on the two sides of a thin plate tied together | PR 2050 | **gone**¹ | ○ |
| 45 | *Tet Mesh* joins parts that are a hair apart, or overlap a little, as if they touched | PR 2290 | **warned**¹ | ○ |
| 46 | *Octree* on bodies that touch: the mesh is open between them | PR 1997 | **warned**¹ | ○ |
| 47 | Curved tet10 elements on a coarse mesh | #1908 | still there | ● |
| 48 | A strongly twisted strip of flat shells | #1077 | still there | ● |
| 49 | The largest plastic strain names an element as a node | PR 1948 | **gone** | ● |
| 50 | Files for LS-DYNA: a metal goes on hardening past its table | PR 1945 | **gone** | ● |
| 51 | Files for Nastran: the pressure on a pyramid does not name its face | PR 1953 | **gone** | ● |
| 52 | Rubber, or any Poisson's ratio near 0.5, in ordinary elements | #2303, PRs 2202 and 2214 | **warned** in linear elements² | ● |
| 53 | The weight of a machine modelled as a point mass is left out when gravity acts on a picked body | PR 2279 warns | **warned** | ● |
| 54 | A spring put under a face counts once per node | PR 2279 warns | **warned** | ● |
| 55 | A mass put on a face counts once per node | PR 2279 warns | **warned** | ● |
| 56 | Both sides of a contact are the same face, picked twice by mistake | PR 2279 warns | **warned** | ● |
| 57 | A picture saved after the model was changed shows the old result with the new load arrows | #2304, PR 1956 | **warned** | ● |
| 58 | A thin plate or wall in linear bricks (hex8, the default) buckles far too late | PR 2202 | **warned**³ | ● |
| 59 | A force given in *total* on picked nodes instead of the face is shared equally, node by node. On a mesh with unequal elements it acts off the centre and bends the part | PR 2279 warns | **warned** | ● |
| 60 | A force given in *total* on an edge, such as the end of a sheet, is shared equally by the edge's nodes | #2305, PR 2306 | **gone** | ● |
| 61 | *Displacement magnitude* of a harmonic step is the position at one moment, not how far the part swings | PR 1956 | **says so** | ● |
| 62 | A changed CAD file is opened again and not meshed again: the old shape is solved. A body that is gone from the file stays in the model | #2307, PR 2308 | **warned** | ● |
| 63 | A changed STEP file is opened again and meshed again. The change numbered its faces anew, and **the support and the load are on each other's faces** | #2307, PR 2308 | **warned** | ● |
| 64 | The stress and the life at a hole or fillet with linear elements, as FieldCraft starts | the life: PR 2234 (new on 1 January); the stress: #1652, PR 1698 from another contributor, on request only | life **warned**, stress still there | ● |
| 65 | The stress of a part that bends, after an *implicit dynamic* step: a sudden load, a shock | #2349, PR 2350 warns | **warned** | ● |
| 66 | Temperatures or stresses copied from another step (*Map Initial Field*), and then a **finer mesh**. They sit on node numbers, and the new mesh uses the same numbers for other places | #1714, PR 1715 from another contributor | still there | ● |
| 67 | The same copy, when the step it came from was changed and solved again | asked on #1714 | still there | ● |
| 70 | Reaction table and node values that stay after a new solve | issue 2360, PR 2361 (1 January) | **gone**¹ | ● |
| 71 | A tie whose main surface ends inside the faces of the other (an overhanging cap, flange or lid; Auto Hex makes such ties) loses moment | #1843 (reporter endazon has the fix, untriaged); PR 2279 warns (1 January); fork `claude/prototypes`: Auto Hex ties the smaller surface as secondary | **warned** | ● |
| 72 | A kinematic coupling that meets a clamped edge locks its point, when the part is turned and its nodes are rounded | #2389, PR 2386 (1 January) | **gone**¹ | ● |
| 73 | The stress in a pipe elbow in shells on a mesh that looks fine | #1652, PR 1698 from another contributor, on request only and with several meshes; fork `claude/mesh-error`, a trial: warns after one solve ([how well](mesh/README.md#can-the-program-warn-a-trial)) | still there | ● |
| 75 | A temperature that follows a curve in °C or °F is scaled in kelvin | #2424, a question; PR 2218 | **warned** (new on 2 January) | ● |
| 76 | The start temperature of a heat step over time left empty is 0 °C | PR 2218 | **warned** (new on 2 January) | ● |
| 74 | Parts that only touch, glued with a tie or meshed in one piece: the pull goes through the glue instead of the bolts or anchors | nobody; fork `claude/glued-note` (2 January), a trial: names each tie that is pulled. It can't tell a weld from parts that only touch, so it is not handed in | still there | ● |
| 69 | A post (a beam) that stands on a plate by one node, and is twisted | PR 1941 (new on 1 January) | **warned** | ● |
| 68 | A pipe, a web or a panel in shells (`quad4`) that are longer than wide, bent in their own plane | PR 2202 (new on 1 January) | **warned** | ● |

¹ shown by the pull request's own tests in the merged version, not by a model of this page.

² hex8, quad4 and tet4, when more than 5 % of the movement is lost. At a Poisson's ratio of 0.49 the movement is only 4 % off and the stress three times, and there it stays silent; so do quadratic elements very near 0.5, which move right and have wrong stresses. *Hybrid* is right in all of them.

³ hex8 only. With tet4 a column buckles at 1.6 times its load, still without a word.

## The 17 that were still silent on 1 January, one line each

Counted with our 78 ready changes merged. One of them, 38, got its warning the same night, so 16 stayed; 74 joined them on 2 January. **Could we warn?** means: a plain warning from us that decides no question a maintainer has in front of them.

| | The user sees | It costs them | Who moves next | Could we warn? |
|---|---|---|---|---|
| 3 | 1,004 MPa in a steel of 250, step finished | the part has collapsed | jyviko or another maintainer, #2203 | no: whether to warn is the question |
| 10 | 55 MPa in a strut at three times its buckling load | the part has buckled | the same, #2203 | no: the same question, and the sure answer costs another solve |
| 12 | 399 mm of movement where 241 is right | wrong fit, wrong force; a hook that never snaps | the same, #2203 | no: the same question |
| 13 | a part 3 mm inside another, reaction 0 | the load goes nowhere, both parts look safe | a maintainer, #2274 | no: it is option B there |
| 26 | bolt force halved in the second step | the joint opens | a maintainer, #2274 | no: it is option A there |
| 27 | a slipped joint, step finished | the bolts bend instead of clamp | a maintainer, #2274 | no: it is option A there |
| 6 | a stress that rises with every finer mesh | a wrong number in the report, either way | a maintainer, asked on #1652 on 1 January; AXKore has the study over several meshes (PR 1698) | no: we have just asked, and wait |
| 73 | 3.4 in an elbow where 4.6 is right | a stress that reads 26 % too low | the same | no: the same |
| 74 | anchors with 6 kN where 279 pull (new on 2 January) | the anchors fail | us or a maintainer: show what each tie pulls and presses, as a number. Near PR 1699 of AXKore | no: a warning would speak at every weld that bends. Of five of our models with welded or cut joints it spoke at all, [counted below](#a-note-for-glued-joints-counted) |
| 30 | no pressure in a shrink fit | the fit is thought loose, or safe | a maintainer, #1939 | it is written, draft PR 1943, and waits for that answer |
| 8 | reaction 0 under a part on springs | the check of the loads fails for no reason | us, after PR 1956 is merged (draft PR 1995) | no need: it gives the right sum |
| 37 | an IPE 200 with 2,725 mm² for 2,848 | 3 to 5 % too soft, torsion 19 to 29 % | a maintainer, #2005 (draft PR 2010) | no: the program cannot know that a drawn I is a rolled one |
| 38 | a plate with a rib that bends 3.2 times too far | a stiffer plate than needed | a maintainer for the offset itself, #2259 | **yes, done:** PR 1941 names beams that run along the middle of shells |
| 41 | a life for one step of two | the wrong place is named, safety 1.81 for 1.62 | AXKore and jyviko, PR 1893 | no: a note would speak in every model with two load cases |
| 47 | 0.3 to 2 % too little or too much at a round edge | little | a maintainer, #1908 | not worth it: the error is smaller than the mesh's |
| 48 | 3 % too much movement of a twisted strip | little | jyviko, #1077 | not worth it: the same |
| 66 | the old temperatures on other places of a finer mesh | 0.0075 mm for 0.0600 | AXKore and jyviko, #1714 and PR 1715 | no: it is their subject, and our case is on the issue |
| 67 | the copy of a heat step that has changed since | half the movement | the same, asked on #1714 | no: a copy does not remember its step, that needs a new field in the file |

So of 17: six wait for one letter on #2203 or #2274, two for the answer on #1652, and one is now said. 31 and 64 are said in part only.

**Which of them an ordinary job meets first.** Our own judgement, by how often such a model is built and how wrong it gets:

| | Case | Why there |
|---|---|---|
| 1 | 3, a linear step past yield | every strength check; nothing says it |
| 2 | 12, a step that bends far | thin parts, plastics, and yielding: with *Nonlinear geometry* off a [cylinder](../job-cylinder/README.md) past its bursting pressure ends normally, its bore 140 metres wider |
| 3 | 10, past buckling | every slender part under pressure |
| 4 | 6, 64 and 73, stress in a corner or on a coarse mesh | nearly every part has one; the number is read as the part's |
| 5 | 13, no contact between two parts | every assembly; seen at scale 1 |
| 6 | 31 and 71, a tie that loses the moment | brackets on plates, when the meshes do not fit; caps, flanges and lids wider than what they sit on, tied by Auto Hex |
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

Set `FC` to the command line tool. `silent3.py` has numbers 52 to 56, `silent4.py` 17 and 57, `silent5.py` 58, `silent6.py` 59, `silent7.py` 60, `silent8.py` 62 and 63, `notch/notch.py` 64, `silent9.py` 65, `silent10.py` 66 and 67, `silent11.py` 69, `silent12.py` 71, `silent13.py` 73. `silent.py` has the beams, springs, buckling, water, sweep, thick and offset shells, two bonded layers, the beam on one shell node, the re-import and the explicit beam. `silent2.py` has the shrink fit, the tie, the twisted strip, the curved tet10, both solver files, the plastic strain, the direction of shaking and the stiffener. `checks.py` has the elements,
yield, both faces of a shell, the sharp corner, the load per node, the large movement, the reference temperature and the material curve. The `traps.py` of the [bolt](../job-bolt/README.md) and [truck](../job-truck/README.md)
jobs, and `job.py traps` of the [hot arm](../job-hot-arm/README.md) and the [tank](../job-tank/README.md) have the rest of the ● rows; the strength of S355 was read in the program's own data file.
When a pull request is merged, run its row again and take it off.

## A note for glued joints, counted

2 January. The trial on the fork branch `claude/glued-note` adds up, after a solve, what pulls and what presses across each tie. It speaks when the pull is at least a tenth of both together.

| Our models with ties | The pull's share | Speaks | Needed? |
|---|---|---|---|
| [Column foot](../job-foot/README.md), glued, both load cases | 43 and 48 % | yes | **yes** |
| the same with 500 kN on it and hardly any wind | 2 % | no | no, the face stays pressed |
| [Flange](../job-flange/README.md), gasket, tightened | 0 % | no | no |
| Flange, under the bolt heads | 30 % | yes | yes: a real bolt head only touches |
| [Post](../job-post/README.md) welded to its plate | 50 % | yes | no, it is a weld |
| One bar cut in two and glued again, bent, twisted or vibrating: 21 solves ([`ties.py`](ties.py)) | 50 % | yes, all | no, it is one part |
| The same bar pressed along its length: 9 solves | 0 % | no | no |
| Caps on posts ([`silent12.py`](silent12.py)): 3 solves | 49 to 51 % | yes, all | no, glue is meant |
| 42 random pressed blocks | 0 to 100 % | 8 | not judged |

**It finds the trap, and it also speaks at every weld that carries bending.** The program cannot know whether a tie stands for a weld or for parts that only touch. As a warning it would be read past. As a number beside each tie, or as a question when the ties are made, it would help.
