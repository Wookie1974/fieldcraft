# Gaps on the way from a CAD file to a mesh

The long list behind [How close is FieldCraft to professional use?](gaps.md). For whoever works on meshing; a user can skip it. December 2026. AI-assisted.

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
