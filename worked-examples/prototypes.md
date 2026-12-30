# Prototypes on the fork, for deciding what to offer upstream

All are on fork branch `claude/prototypes` (the integration branch of our ready PRs, 7a30929e, plus every prototype). Sizes are lines added in the product code, tests and studies left out. On that branch the tests of the eight crates they touch pass (3,476), Auto Hex puts 18 of 20 census parts in bricks, 13 of 14 thin parts get a section on every element, and the messy bracket runs clean.

| # | Prototype | What the user gains | Size | Depends on | Upstream overlap |
|---|---|---|---|---|---|
| 1 | **Fit Bodies** (close a small gap, cut an overlap between two parts; preview, volume change, undo, kept in the file, fits add up) | A messy assembly is fixed inside FieldCraft instead of going back to CAD; checked: results away from the joint unchanged within mesh scatter | ~820 (with Remove Body) | PR 1656 to find overlaps; stores a new optional part of the model file | nobody; #1780 (maxwxyz) is the opposite case, a wanted press fit |
| 2 | **Remove Body** (take a duplicate or stray part out of the model; names what used it; restore, undo) | A duplicate that silently counts twice, or a speck, is gone from mesh, checks and pictures | in #1 | Leave Out (our #1516 proposal) | nobody |
| 3 | **Remove small details on the B-rep** (engravings, steps; fillets with a size from the part, inside-corner fillets kept with a reason) | An imported part's small details come off in one step, not face by face; stress-relevant fillets are not removed silently | ~460 | #1903 drafts 1914, 1936 | ours (#1903), waiting for jyviko since 27 Dec |
| 4 | **Midsurface Sections** + **Midsurface suggested for thin parts** | The most tedious step of a shell job is one click; a new user is pointed to shells for thin parts | ~460 | nothing new | nobody (Midsurface is jyviko's area: built on its reply only) |
| 5 | **Colour by section, with a key** | A forgotten or wrong section shows at a glance (red "No section") | ~300 | nothing | nobody |
| 6 | **Support symbols spaced a symbol's width apart** | Shell edges and base plates no longer drown in overlapping clamps | ~60 | nothing | nobody |
| 7 | **Saved picture carries its legend** (contour scale, or section colours) | A picture for a report can be read on its own | ~100 | PR 1675's screenshot legend | AXKore's PR 1675 does it for agent screenshots; hold until it merges |
| 8 | **Shell UX fixes** (saved picture centred on shell models; Mesh stage opens the quad mesher after Midsurface; Stages bar says the right next step) | Three small stumbles on the shell route gone | ~80 | nothing | nobody |
| 9 | **Auto Hex** (picks structured, cuts, wall sweep or tet per body, says why) | One button for bricks: 18 of 20 census parts in hex | ~360 | 10, 11, 12 | #903 (3Djuche asked to claim 18 Dec, not assigned; takuto-NA has exploratory code) |
| 10 | **Suggested cuts and division agreement** | Parts with cross holes and steps mesh in hex without the user planning cuts | ~510 | nothing | #1265 is JSwetz's, with his PR 2074 open: offer as input to him, not as our PR |
| 11 | **Wall sweep** (bricks through thin walls: pipe tees, nozzles) | Pipework and vessel nozzles in hex20, checked against Lamé | ~600 | nothing | nobody |
| 12 | **wedge15 element** | Revolved parts close on their axis in quadratic elements; needed by 9 and 11 at order 2 | ~440 | nothing | ours, #2265 filed, no answer yet |
| 13 | **Setup symbols before meshing** (supports and loads drawn on faces, edges, points) | A user sees the setup on the geometry before choosing a mesh | ~240 | nothing | nobody |
| 14 | **Loose piece of the mesh named and shown** | A mesh piece that floats is named in the check instead of "singular at node N" | ~120 | PR 1656 | overlaps PR 1656's parts check (ours) |
| 15 | **Small stumbles** (Absorb after a clean check, tie squares only where touched, Find Bonds says it is for the grid solve) | Three misleading messages or pictures gone | ~100 | nothing | nobody |

## My order to offer

1. **Colour by section (5) and support symbol spacing (6).** Small, self-contained, nobody else on them, and they make wrong models visible. Low review cost.
2. **Fit Bodies with Remove Body (1, 2).** The biggest gain for Mickey's assemblies; it needs a short design note first because it adds a part to the model file.
3. **Midsurface Sections and the thin-part hint (4).** Big gain on the shell route; ask jyviko first since it sits next to his Midsurface.
4. **Shell UX fixes and small stumbles (8, 15).** Each a tiny PR; the picture centring is a real bug in maintainer code.
5. **wedge15 (12)** once #2265 gets an answer, then **wall sweep (11)**, then **Auto Hex (9)** after talking to 3Djuche on #903.
6. **Details removal (3)** follows the #1903 answer.
7. **Saved-picture legend (7)** after PR 1675 merges; **cuts (10)** only as help to JSwetz on #1265.
8. **Setup symbols before meshing (13)** and **loose mesh piece (14)** last: useful, but they touch areas with open PRs.
