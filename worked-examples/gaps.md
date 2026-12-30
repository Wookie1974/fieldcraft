# How close is FieldCraft to professional use?

Eight whole jobs, done as for a client and checked by hand: a [welded lifting bracket](job-bracket/README.md), a
[stepped shaft](job-shaft/README.md), a [steel platform](job-platform/README.md) in beams and shells, a [post on a base plate](job-post/README.md) taken from a STEP assembly of
three parts through cleanup, connection and a brick mesh, a [sheet-metal channel](job-channel/README.md) taken from a STEP solid
to a quad shell mesh, and a [hanger on preloaded bolts](job-bolt/README.md) until it slips and yields. December 2026, FieldCraft develop 816c2382.

**What can be signed today:** deflections, support forces, natural frequencies, stresses away from corners, and peak stresses in
real fillets on a fine mesh. In the solid parts they agree with the hand calculation or published tables within about 2 %; in the
platform, a structure of thin plates, stresses within 8 %, sway and buckling within about 11 %, with the reasons known.

**What cannot be signed from the program alone:** a weld, a fatigue life, a frame drawn with beams, and a joint that holds by friction (on develop it does not solve). The bracket, the shaft and the platform
were each decided by a number worked out beside it.

The gaps, the most important first:

| | Gap | Which job | Covered by |
|---|---|---|---|
| 1 | Fatigue at the root of a fillet weld. It decided the bracket, and nothing in the program hints at it | bracket | first step on the fork branch `claude/weld-root`, proposed on #1785 |
| 2 | Fatigue life read in a sharp corner, where it falls with every finer mesh | bracket | #2227, PR 2234 |
| 3 | Fatigue from loads that do not go up and down together, such as turning bending with a steady torque. The program picks the wrong place | shaft | #1723, PR 1893 |
| 4 | Stress in beams. Beside shells the largest stress and the safety factor leave them out without a word: 38 MPa shown, 177 in the columns | platform | PR 1956 warns; the stresses themselves are still open |
| 5 | Weld strength: stress in the throat | bracket, post | #2145, PR 2146 |
| 6 | Fatigue at the weld toe | bracket, post | #1785, PR 1817 |
| 7 | Load combinations with their factors | bracket | #1779, PR 1793 |
| 8 | Buckling and second-order forces of frames with beams. *Buckling* refuses beams, so a frame has to be built from shells | platform | #694, the beam part has no pull request; #1308, PRs 1677 and 1683; #1307, PR 1682 |
| 9 | Limits and use for every load case in one table: stress, deflection, slope, safety | all | #1783, PR 1807 |
| 10 | Bolts with preload | bracket, post | #882, PR 1736, #1784, PR 1864 |
| 11 | Press fits | shaft | #1780, PR 1799 |
| 12 | A report made from the model | all | #1732, PR 1898 |
| 13 | The force on a cut through the part | bracket | PR 2215 |
| 14 | Fatigue data as standards and textbooks give them: stress range, partial factor, surface, size, notch | both | damage below the knee: #1901, PR 2096; the rest: a prototype on the fork branch `claude/fatigue-data`, not offered yet |
| 15 | Beams with an offset. A stiffener under a plate loses three quarters of its stiffness | platform | #2259 (part of #1306), finished on the fork branch `claude/beam-offset`; the platform then agrees with its shell model within 2 % |
| 16 | Critical speed with the gyroscopic effect | shaft | #1790, PR 1805 |
| 17 | Buckling and section class rules of the standard | bracket, platform | no issue; an outline exists |

Nobody works on 17 (rules of the standard). Most of the distance is review and merging, not new work.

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

From the hex census (20 common parts, `meshing/README.md`, "Which parts mesh in hex?"): 12 of 20 all hex with our open PRs, 10 on develop, 13 with our wedge15 prototype on top, 18 with *Auto Hex* over all our prototypes (fork `claude/hex-auto`).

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
