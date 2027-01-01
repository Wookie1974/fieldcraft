# How close is FieldCraft to professional use?

Seventeen whole jobs, done as for a client and checked by hand: a [welded lifting bracket](job-bracket/README.md), a
[stepped shaft](job-shaft/README.md), a [steel platform](job-platform/README.md) in beams and shells, a [post on a base plate](job-post/README.md) taken from a STEP assembly of
three parts through cleanup, connection and a brick mesh, a [sheet-metal channel](job-channel/README.md) taken from a STEP solid
to a quad shell mesh, a [hanger on preloaded bolts](job-bolt/README.md) until it slips and yields, a [bracket on a truck](job-truck/README.md) under vibration and shock, an [arm between hot and cold](job-hot-arm/README.md), an [open tank](job-tank/README.md) under water and wind, a [lifting lug](job-lug/README.md) on a pin, a [machine frame](job-frame/README.md) with all its load combinations, a [bracket from a messy supplier file](job-cleanup/README.md), cleaned up without going back to CAD, a [hub shrunk on a shaft](job-hub/README.md), a [shelf under a shock](job-shock/README.md), a [plastic snap-fit hook](job-clip/README.md), a [hydraulic cylinder](job-cylinder/README.md) from working pressure to bursting and fatigue, and a [hot pipe with an elbow](job-pipe/README.md). December 2026, FieldCraft develop 816c2382; the cylinder and the pipe on 1 January 2027.

**What can be signed today:** deflections, support forces, natural frequencies, stresses away from corners, and peak stresses in
real fillets on a fine mesh. In the solid parts they agree with the hand calculation or published tables within about 2 %; in the
platform, a structure of thin plates, stresses within 8 %, sway and buckling within about 11 %, with the reasons known.

**What cannot be signed from the program alone:** a weld, a fatigue life, a frame drawn with beams, and a joint that holds by friction (on develop it does not solve). The bracket, the shaft and the platform
were each decided by a number worked out beside it.

The gaps across all jobs, the most important first (the last ones are not sorted in: 25 and 27 belong beside 9, 26 and 28 beside 20). Ranked by how likely a structural engineer is to meet it and by what it does: a wrong number nobody notices comes before a missing function. The full list of silent
errors is on [its own page](trust/silent.md).

| | Gap | What it does | Which job | Covered by |
|---|---|---|---|---|
| 1 | The default elements are far too stiff in bending | **wrong**, said or fixed in a PR | all | PRs 2202, 2214 warn; #2210 asks for safer defaults |
| 2 | Stress in beams. The largest stress and the safety factor leave them out: 38 MPa shown, 177 in the columns. Their moments are missing from the reactions too | **wrong**, said or fixed in a PR | platform | PR 1956 warns beside the number and adds the moments. PRs 2319, 2326 and 2327 show each beam's forces, stress and safety factor: the columns' 1.32, by hand 1.3. Open: shear and torsion, and one number for the whole model |
| 3 | A shell's largest stress is that of its top face only | **wrong**, said or fixed in a PR | platform, channel, tank, frame | PR 1956 warns; #1937, draft PR 1940 shows the right number |
| 4 | A linear step goes past yield or bends far, and says nothing. A nonlinear one set to small movements neither | **wrong, silent** | all, [clip](job-clip/README.md), [cylinder](job-cylinder/README.md) | #2203, waits for the maintainers |
| 5 | Contact that starts on a line or with friction does not solve: a round pin in a larger hole, pushed by a force, a tightened joint (0 of 8 models on develop, 8 of 8 with our PRs), and a hub shrunk on its shaft | no result | bolt, lug, [hub](job-hub/README.md) | PRs 2140, 2153, 2169, 2183 |
| 6 | A nonlinear step says nothing when the tightening was left out, the joint slipped, or parts pass through each other | **wrong, silent** | bolt | #2274, waits for the maintainers |
| 7 | Fatigue at the root of a fillet weld. It decided the bracket | not possible, no hint | bracket | first step on the fork branch `claude/weld-root`, proposed on #1785 |
| 8 | Weld strength in the throat, and fatigue at the weld toe | by hand | bracket, post | #2145, PR 2146; #1785, PR 1817 |
| 9 | Fatigue life read in a sharp corner, or at a hole or fillet on a mesh that is too coarse: up to 14 times too long, or "endless" | **wrong**, said or fixed in a PR | bracket, [cylinder](job-cylinder/README.md) | PR 2234 warns of both |
| 10 | A temperature left empty is 0 °C: a force 59 % too high | **wrong**, said or fixed in a PR | hot arm | #2217, a question to the maintainers; PR 2218 for mixed materials |
| 11 | Quad shell meshes cover bolt holes, and join ribs at only a few nodes | **wrong**, said or fixed in a PR | channel | PRs 1563, 2200 |
| 12 | Load combinations with their factors; limits and use for every load case in one table | by hand. The [frame](job-frame/README.md) needed 28 loads typed for 12 combinations, and a script to find the worst one | all | #1779, PR 1793; #1783, PR 1807; the worst of all steps: #1611, PR 1670, top face of shells only. A forbidden frequency range, both shell faces and the support forces of all steps in one table are built on the fork branch `claude/load-case-tools` |
| 13 | Buckling and second-order forces of frames with beams. *Buckling* refuses beams, so a frame has to be built from shells | not possible | platform | #694, the beam part has no pull request; #1308, PRs 1677 and 1683 |
| 14 | Shells that move far or have dents, in a nonlinear step. Thin tanks and silos need it when the simple buckling check is not enough | not possible | tank | #1307, PR 1682 |
| 15 | Random vibration: a table without its unit, or one that starts too high | **wrong**, said or fixed in a PR | truck | PR 2100 |
| 16 | Bolts tightened to a force, and their check | by hand | bracket, post, bolt | #882, PR 1736; #1784, PR 1864 |
| 17 | Fatigue from loads that do not go up and down together. The program picks the wrong place | **wrong**, said or fixed in a PR | shaft | #1723, PR 1893 |
| 18 | Beams with an offset. A stiffener under a plate loses three quarters of its stiffness | wrong if drawn so | platform | #2259, finished on the fork branch `claude/beam-offset` |
| 19 | A report made from the model | by hand, [nine steps listed](job-frame/README.md#what-had-to-be-done-outside-fieldcraft) | all | #1732, PR 1898 |
| 20 | Fatigue data as standards give them: stress range, partial factor, surface, size, notch | by hand | bracket, shaft, truck | #1901, PR 2096; the rest: a prototype on the fork branch `claude/fatigue-data`, not offered yet |
| 21 | Life under random vibration, the g a point feels, and shocks. A pulse goes in directly only in an *explicit* step | by hand | truck, [shelf](job-shock/README.md) | PRs 2036, 1748, 1744; #1309, PR 1634 for a pulse in an implicit step |
| 22 | Press fits as an input (a cold hub stands in, [how](job-hub/README.md)); critical speed with the gyroscopic effect; the force on a cut through the part | by hand | shaft, bracket, hub | #1780, PR 1799; #1790, PR 1805; PR 2215 |
| 23 | Friction with large displacements in a tightened joint | no result | bolt | #2168: cause known, the cure is a choice for the maintainers |
| 24 | Buckling and section class rules of the standard | by hand | bracket, platform | no issue; an outline exists |
| 25 | The stress of a bent part after an implicit dynamic step is far too low: eight times in the shelf | **wrong**, said or fixed in a PR | [shelf](job-shock/README.md) | #2349, PR 2350 warns |
| 26 | Fatigue of a part that already has stress in it: after an overload, beside a weld, in a shrink fit. *Fatigue* reads one linear step and takes the part as free of stress | by hand, from two states of a nonlinear step | [cylinder](job-cylinder/README.md) | no issue yet |
| 27 | Shell elements (`quad4`) longer than wide are too stiff where they bend in their own plane: a pipe with pieces twice as long as its diameter moves 40 % too little | **wrong**, said or fixed in a PR | [pipe](job-pipe/README.md) | PR 2202 warns |
| 28 | Pipe elbows: no elbow element and no factor for their softness; piping codes' factors and limits | by hand, or the elbow in shells | [pipe](job-pipe/README.md) | no issue yet |

Of the 28, numbers 24, 26 and 28 have nobody working on them. Eleven are wrong numbers without a word on develop: for 9 an open pull request brings a fix or a warning, 2 wait for an answer from the maintainers. Most of the distance is review and merging, not new work.

**The meshing route** (from the post and channel jobs): import, check, absorb, mesh in bricks and join the parts all
worked; from a sheet-metal solid to quad shells worked with one workaround. Every number agreed with the hand calculation.
What slowed a user down or could mislead, the most important first:

| | Gap | Covered by |
|---|---|---|
| 1 | Small details of a STEP file cannot be removed: Propose Defeaturing finds nothing without a feature tree, only Absorb Faces (for meshing) helps | #1903, PR 1914, 1933, 1936, 1949 |
| 2 | A finer brick mesh is refused by the solver's memory limit; the way round, *Max factor entries* under Advanced, is hard to find | #883, #411; the meshing guide's size section |
| 3 | Absorb Faces from the check says "run geometry.check first" after a check that ran and found nothing | no issue |
| 4 | Save Image draws a contour without its colour scale | #935, PR 1675 |
| 5 | A tie's symbols cover its whole main face, not the part the other body touches | no issue |
| 6 | Find Bonds finds touching parts, but bonds work only in the grid solve; for a mesh, Partitioned Mesh ties or merges the parts itself | no issue |
| 7 | A small gap or overlap between two parts that should touch cannot be closed in FieldCraft; the parts go back to CAD. Tet Mesh bridges such a gap or overlap without a word at some element sizes and not at others | Fit Bodies prototype on the fork branch `claude/cleanup-census` (round 38); the silent bridging has no issue yet |
| 8 | A duplicate body (the same part twice in the file) solves without a word, the part counted twice | #1656 finds it (as an overlap the size of the part) |
| 9 | A duplicate or stray part cannot be taken out of the design, only left out of the mesh: Check Geometry keeps listing it and the result picture still draws it ([messy bracket job](job-cleanup/README.md)) | no issue |
| 10 | Small fillets are recognised but not proposed for removal until a size limit is typed in | #1903 (fork prototype) |
| 11 | Tet Mesh joins a 0.1 mm gap or a 0.2 mm overlap without a word at one element size and not at the next | #2289, PR 2290 |
| 12 | **Large assemblies** (an 87-body rack: columns, feet, 32 bolts and washers, beams; round 41). Check Geometry takes its default size from the smallest body, so a 0.4 mm leftover cube sets it to 0.035 mm and nothing on the other bodies counts as small | fork prototype (round 41): the speck is named and left out of the default size |
| 13 | Each overlap or gap needs its own Fit; the rack had six | fork prototype: Fit Bodies `all` fits every pair the check shows in one step (2.3 s for the rack) |
| 14 | Overlapping beams (one into the next over a column) are found as overlaps, but nothing says whether they are meant to be one welded part; Fit cuts one of them | no issue: a "join into one body" choice would fit better than a cut |
| 15 | Auto Hex and the solve take 20 s and 14 s on the rack (282,000 unknowns), three to seven times longer while a build runs beside them on the same machine | server load, not FieldCraft |
| 16 | A tie between a fitted beam and a column leaves 11 nodes free, said only in the solve's warnings. Checked in round 42: on all three such ties of the rack the free nodes lie beyond the edge of the partner face (a beam overhanging a column top), so the results do not change; but the warning reads the same as for a real miss | no issue: the warning could say whether the free nodes lie over the partner face or past its edge |
| 17 | Sets for supports and loads on 87 bodies are picked by hand: every foot's underside, every beam top | no issue: "all faces at this height" or "faces like this one" would save the clicks |
| 18 | Picking a load by height finds one face when the others sit a fraction of a millimetre lower: on the rack the whole load went to the one beam 0.2 mm high, without a word | fork prototype (round 42): Select Similar Faces names faces just off the picked plane and takes them on request (row 17 too) |
| 19 | A force on picked nodes is shared equally between them, which on quadratic elements is not the force on the face: a pulled plate bent and read 57 MPa instead of 93 on its top | PR 2279 now warns (silent-results case 59); pick the face instead |
| 20 | A finer mesh of the whole rack (size 5.6 instead of 8) is refused by the tie memory limit (3.2 GB), and that message offers no way round; refining one member works with a Local Size, and a raised *Max factor entries* (row 2) | no issue: the message could suggest a local size on the members of interest |
| 21 | Is the default size good enough? Round 42: within 0.4 % (plate with a hole), 3.5 % (L bracket) and 4.1 % (rack beam) of a settled mesh, away from sharp corners | nothing needed; the table is in prototypes.md on `claude/prototypes` |

Items 3, 5 and 6 are fixed on the fork branch `claude/meshing-stuck-points`, not offered yet.

**From the bolted joint (nonlinear)**, the most important first. The [hanger](job-bolt/README.md) could not be done on develop at all.

| | Gap | Covered by |
|---|---|---|
| 1 | Contact with friction stops at load 0 in a tightened joint: 0 of 8 single bolt models solve on develop, 8 of 8 with our PRs | #2018, #2151, #2168; PRs 2140, 2153, 2169, 2183 |
| 2 | Friction with large displacements stops early, even for one block pressed on another. PR 2169 now cures that simple case. A joint with several surfaces still stops while it is tightened | #2168: cause known, the cure is a choice for the maintainers; PR 2169 |
| 3 | Tighten a bolt to a force. Today: cool the shank with a made-up expansion and correct until the force fits | #882, PR 1736 (from another contributor, not tried) |
| 4 | A step says nothing when a tightening load was left out, when a joint has slipped, or when parts pass through each other | #2274 |
| 5 | The largest stress shown lies above what the material can carry (1,207 MPa at a yield stress of 900) | PR 2225 |

**From the bracket on a truck (vibration)**, the most important first. The [job](job-truck/README.md) can be done on develop, and what the program computes is right. These parts had to be done beside it:

| | Gap | Covered by |
|---|---|---|
| 1 | Life under random vibration | #1880, PR 2036 (from another contributor) |
| 2 | A vibration table typed without its unit is read in mm/s². The stress is then 10,000 times too small, and nothing is said | PR 2100 warns, and shows the input in g; PR 2111 names the units in the form |
| 3 | The table does not reach the first natural frequency (4 MPa instead of 17). Nothing is said | PR 2100 warns |
| 4 | A load that changes over time in a linear dynamic step, such as a half sine shock | asked for in #1309, the first version came without it; shock spectra are PR 1744 (from another contributor) |
| 5 | How many g a point feels | PR 1748 (from another contributor) |
| 6 | The movement of a reference point, here the box, in *Random Vibration* | no issue |

**From the arm between hot and cold (heat and stress)**: the [job](job-hot-arm/README.md) works on develop, all in one step.

| | Gap | Covered by |
|---|---|---|
| 1 | The temperature at which a part was built, left empty, is 0 °C, not 20. The force came out 59 % too high, and nothing is said | #2217, a question to the maintainers |
| 2 | Steel properties that change with temperature | #1787, PR 1816 |
| 3 | A hot wall that grows together with its bolts has to be typed in line by line | no issue |
| 4 | *Save Image* draws all load and support arrows over the picture | no issue |

**From the lifting lug (contact and yielding)**: with our open pull requests the [job](job-lug/README.md) solves in seconds to minutes. On develop only when the pin is moved instead of pushed.

| | Gap | Covered by |
|---|---|---|
| 1 | A pin in a larger hole touches along one line, and a step with a force on the pin is refused | PR 2153 |
| 2 | *Bearing load* refuses half a hole, so a model cut along its middle line cannot use it | no issue |
| 3 | The angle of the pull, the weld and the number of lifts have to be checked by hand | see 7, 8 and 20 above |

**From the hub on a shaft (press fit and friction)**: the [job](job-hub/README.md) needs our open pull requests as soon as there is friction.

| | Gap | Covered by |
|---|---|---|
| 1 | The fit alone solves on develop, the fit with friction does not | PRs 2140, 2153 |
| 2 | An interference cannot be typed in | #1780, PR 1799 |
| 3 | Contact in an axisymmetric slice takes linear elements only, and a slice cannot be turned in a nonlinear step | no issue |

**From the shelf under a shock**: the [job](job-shock/README.md) works on develop.

| | Gap | Covered by |
|---|---|---|
| 1 | The stress shown by an implicit dynamic step | #2349, PR 2350 |
| 2 | A load that follows a pulse in an implicit dynamic step | #1309, PR 1634 |
| 3 | An explicit step takes no reference points or couplings, so a device has to be modelled as a block | known limit, the manual says so |

**From the snap-fit hook (large movements, sliding, friction)**: the [job](job-clip/README.md) needs our open pull requests for its friction.

| | Gap | Covered by |
|---|---|---|
| 1 | A nonlinear step set to small movements lets a part slide and turn as far as it likes, with a wrong force and no word: 61 N that never falls, where 90 N and a snap are right | #2203 |
| 2 | A round edge on a soft thin part needs a softer contact (*Penalty scale* 0.05), and the message does not say so | no issue |

**From the hydraulic cylinder (pressure, yielding, life)**: the [job](job-cylinder/README.md) works on develop, in seconds per run, within 1 % of the exact solutions.

- The pressure at which the part gives way is the one at which the step stops, and has to be read from an error message.
- With *Large displacements* off the step goes on past that pressure and ends normally, with movements of metres (#2203).
- After unloading it warned of a difference between loads and reactions that is only rounding (PR 2001 cures it).

**From the hot pipe**: the [job](job-pipe/README.md) works on develop, in seconds per run.

- Beams and shells take no thermal strain (said; PR 1674 of another contributor). For an even temperature the anchor can be moved instead.
- The elbow has to be modelled in shells, and joined to the beams by reference points.

**From the tank (thin shells)**: the [job](job-tank/README.md) works on develop, in seconds per run, within 1 to 2 % of the formulas.

| | Gap | Covered by |
|---|---|---|
| 1 | Large movements and dents in shells | #1307, PR 1682 |
| 2 | A coarse mesh gives a buckling load far too high, and nothing is said | PR 2279 warns |
| 3 | A pressure that follows a formula round the tank took 90 separate loads | no issue |

From the hex census (20 common parts, `meshing/README.md`, "Which parts mesh in hex?"): 12 of 20 all hex with our open PRs, 10 on develop, 13 with our wedge15 prototype on top, 18 with *Auto Hex* over all our prototypes (fork `claude/hex-auto`; on assemblies it ties touching bodies, or names them when asked to leave them loose).

| | Gap | Covered by |
|---|---|---|
| 1 | Holes or branches in a second direction send a part to tets (6 of 20) | #1265 (JSwetz): PR 2074 should cover the L and T brackets and the bearing housing (read, not run); our fork `claude/suggested-cuts` suggests cuts for holes across a plain bar (lever, housing) and makes cut pieces share one mesh; the cross-drilled shaft needs a block layout round the hole (nobody yet); pipes, elbows, tees and nozzles: our fork `claude/wall-sweep` (*Wall Hex Mesh*, hex20 through the wall, Lamé within 1 % away from the junction; at a tee's crotch 0.42 % of the branch's pressure force is missing at 4 mm, 0.13 % at 2 mm, with a warning), no PR |
| 2 | A detail round the one direction does too: a filleted solid shaft at order 2 (no 15-node wedge), countersunk holes (2 of 20) | #2265 (filed, no answer yet); the message says the way round (PR 2219); the shaft: our wedge15 prototype on `claude/wedge15` (hex20 with wedges on the axis, surface stress 100.4 % of the hand value) |
| 3 | A keyed shaft and a spoked pulley fail on develop (the pulley after 21 minutes) | PR 2092 |
| 4 | No body is mixed hex and tets: a part is all one or the other | no issue |

From the channel job (shells):

| | Gap | Covered by |
|---|---|---|
| 1 | **Silently wrong on develop:** the quad shell mesh covers bolt holes with flat elements and says nothing; at other sizes it fails, and a plain plate with four holes fails at every size | our PR 1563 |
| 2 | A midsurface end cap stops short of the walls it closes and is joined to nothing; Check Model says ready, the solve fails as singular. The warnings name curves a user cannot find | solidcraft#44676 (filed) and #38546 / PR 38640 at the source; Check Model naming and showing the loose piece: fork branch `claude/free-piece-check` on PR 1656 |
| 3 | Shells cannot be tied, so a loose piece cannot be joined by hand | #1722 (shell edge to solid face) |
| 4 | **Silently wrong:** Reaction Sums leaves out the moments held shell nodes carry (0.4 % here) | #1955, our PR 1956 |
| 5 | A midsurface warns of a "boss or pocket" where a welded part stands on the plate | no issue |
| 6 | Shell thicknesses are typed into sections by hand, although the midsurface reply lists them | no issue |

From the shell census (14 thin-walled parts, `meshing/README.md`, "Shells or bricks for thin parts?"): 9 reach one connected quad mesh with the right thickness.

| | Gap | Covered by |
|---|---|---|
| 1 | Midsurface silently leaves out a wall thicker than its default limit (a stiffened plate's base plate) | #2280 (filed); warning on our fork `claude/midsurface-thick-wall` |
| 2 | A quadrilateral turns over on plates with holes (2 of 14) | our open PR 1563 |
| 3 | A change of thickness inside a part leaves its sheets 1 mm apart, two loose pieces | no issue; Midsurface is jyviko's code |
| 4 | Midsurface stops on a tank's round wall with a nozzle (SolidCraft's offset) | not filed |
| 5 | A tapered wall gets one mean thickness | Midsurface warns; no varying thickness in shell sections |
| 6 | A force on a shell edge's nodes bends thin walls locally at the load | use a coupling; no issue |

