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
| 16 | **Select Similar Faces** (pick one face, get every face like it across all bodies: the same plane facing the same way, holes of the same size; faces just off the plane are named and can be taken too; right-click menu) | On the 87-body rack the support and the load on four beam tops take two picks instead of five, and the 32 bolt heads one instead of 32; it names a beam top lying 0.2 mm off the picked plane (my earlier rack runs, picking by height, had put the whole load on that one beam) | ~250 | nothing | nobody (smathles' #1583 targets picked geometry without a set, which this would feed) |
| 17 | **Memory refusal says what to do** (the solver reports the setting the step needs; the message adds both ways on: a Local Size where you study, or Max factor entries raised to a rounded value, with this computer's memory and the safe most, half of it) | "limit reached" becomes a next step: on the rack "raise from 400000000 to 1100000000 (8.8 GB); this computer has 33.6 GB, the solver may take 16.8 GB"; when the need is past the machine it only suggests refining | ~180 | nothing | nobody (#146, #1610 closed; PR 1800 only raised the ceiling) |
| 18 | **Refine Here** (a local size at the highest stress away from supports, or on picked faces; the last mesher again; solve again; the stress there before and after) | One step to see whether a stress has settled: rack beam 49.5 to 45.4 MPa (−8.3 %) on the first refinement. Sets of bare node numbers are named before anything changes | ~250 | Auto Hex fixes below | nobody |
| 19 | **Tie warning tells an overhang from a gap** | Free nodes past the other part's edge get a calm line ("expected where it overhangs, the joint itself is tied"); nodes over it but too far off keep the strong warning | ~70 | nothing | nobody |
| 20 | **Result pictures for a client** (a hint and a one-click "most" legend when a few nodes set the colours; an automatic shape scale that keeps element edges readable, rounded to 1, 2 or 5; the saved picture names the step, the magnification and the peak with its node) | The rack no longer shows one blue colour (99 % of it lies below 34 MPa, the peak is 377) or a melted frame (200 times instead of 1553); a saved picture can be read on its own | ~200 | builds on 7 (legend under the picture) | AXKore's PR 1675 adds the legend to agent screenshots; this adds the caption to it |

## My order to offer

1. **Colour by section (5) and support symbol spacing (6).** Small, self-contained, nobody else on them, and they make wrong models visible. Low review cost.
2. **Fit Bodies with Remove Body (1, 2).** The biggest gain for Mickey's assemblies; it needs a short design note first because it adds a part to the model file.
3. **Midsurface Sections and the thin-part hint (4).** Big gain on the shell route; ask jyviko first since it sits next to his Midsurface.
4. **Shell UX fixes and small stumbles (8, 15).** Each a tiny PR; the picture centring is a real bug in maintainer code.
5. **wedge15 (12)** once #2265 gets an answer, then **wall sweep (11)**, then **Auto Hex (9)** after talking to 3Djuche on #903.
6. **Details removal (3)** follows the #1903 answer.
7. **Saved-picture legend (7)** after PR 1675 merges; **cuts (10)** only as help to JSwetz on #1265.
8. **Setup symbols before meshing (13)** and **loose mesh piece (14)** last: useful, but they touch areas with open PRs.

## Round 42: is the default mesh size good enough?

Stress at the default size compared with a mesh refined until it settles, at places away from sharp corners, all loaded on picked faces:

| Part | Elements | At the default size | Settled value | Off by | Hand value |
|---|---|---|---|---|---|
| Plate with a hole, pulled (hole edge) | tet10, size 11.2 | 308.9 MPa | 310.1 MPa (size 2.8) | −0.4 % | 313 MPa (Peterson Kt 2.51), −1.3 % |
| Same plate, 60 mm before the hole | tet10 | 93.1 MPa | 93.2 MPa | −0.1 % | 93.2 MPa (Kirsch) |
| L bracket, upright's outer face | tet10, size 8.1 | 138.8 MPa | 139.0 MPa (size 2.0) | −0.1 % | 145 MPa (beam theory), −4.3 % |
| L bracket, foot's top | tet10 | 64.7 MPa | 67.1 MPa | −3.5 % | 67.5 MPa, −4.1 % |
| Rack, beam underside at mid span | hex20, size 8 | 33.6 MPa | 32.3 MPa (beam at 2.5 and 2) | +4.1 % | (continuous beam: between 25 and 75 MPa) |

The default passes the 5 % test on all three, so I propose no new default and no hint. Two things came out instead:

- **Refining the rack is hard.** Size 5.6 everywhere is refused by the solver's memory limit for ties (3.2 GB), and that message gives no way round. Refining only the beam (a Local Size on it) works, but its solve at size 2.5 needs *Max factor entries* raised by hand. A convergence check on an assembly therefore takes knowledge nothing in the app points to.
- **A force on picked nodes is not a force on the face.** My first plate run picked the end face's nodes; FieldCraft shares a total force equally between them (as documented), which on quadratic elements moved the force off the face's centre and bent the plate: 57 MPa instead of 93 on its top face, without a word. The accuracy thread confirmed it and PR 2279 now warns (case 59 on the silent-results page).

## Round 43: from solved to a picture for a client

Rack (87 bodies, hex20) and a ribbed panel (quad shells), each from a solved step to a saved picture in the window: 9 clicks (Solve; Contours and the field; Deformed; hide two symbol groups; Save Image, a name, Save), 10 with the new "most" legend. Before the fixes the rack's picture showed the whole frame in the lowest colour, because one 377 MPa spot at a tied joint set the legend while 99 % of the nodes lie below 34 MPa; the automatic shape scale drew it 1553 times too large (a tenth of the whole model's size), so the beams looped; and the saved picture said nothing about the step or the scale (its step caption read a key the report does not have). Fixed as prototypes 20; pictures in the project files (r43-1, r43-2 before and after, r43-3 the panel).

Also found on the way: Auto Hex could not run a second time (its earlier tie sets were in the way, an old name prefix), and was not counted as a mesher, so "mesh again" did not know it. Both fixed (15f45360).

## Round 44: ready to offer

**Proven and reviewed.** A tie gap is now proven on a whole model: a plate half touching a block, half 0.5 mm above it, and overhanging by 10 mm. The 543 gap nodes get the strong warning and the 156 overhang nodes the calm one; with a 1 mm tolerance only the overhang is named. A free node counts as a gap only on a face that faces the other part, within 45°. A reviewer who did not write the code went through Fit Bodies, Remove Body, Midsurface Sections, Refine Here and Auto Hex and found ten real problems; all are fixed, each with a test:
- Refine Here made five undo steps and replayed twice from a saved file.
- Fit Bodies replied in mm whatever units were shown, could move a face into a nearer step, and stored its distance 1000 times too small (it came out right only because two errors cancelled).
- Remove Body hid the warning that a load now acts on an empty set, and a fit kept cutting by a removed body.
- Auto Hex deleted a user's own tie named `tie_…`, and read sizes in the wrong units during a script replay.
- Old fit errors stayed on the design after the fit was gone.

**Clean branches on today's develop**, each as small as possible, with tests and a PR text. No PR is open; Mickey decides whether to offer them one at a time.

| Branch | Holds | Depends on | Tests |
|---|---|---|---|
| `claude/offer-section-colours` | 5 and 6: support symbols a symbol's width apart; colour by section with a key | nothing (the saved-picture key stays out until AXKore's PR 1675 merges; patch kept) | engine, render and ui-egui pass |
| `claude/offer-midsurface-sections` | 4 and part of 8: the Mesh stage after Midsurface; Midsurface Sections and the thin-part hint | nothing | engine and ui-egui pass |
| `claude/offer-fit-bodies` | 1 and 2: Fit Bodies, Remove Body, with Leave Out | our PR 1656 (the overlap check), on which it is stacked | model, geometry, engine and ui-egui pass |
