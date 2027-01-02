# Prototypes waiting for Mickey's decision

Everything here is on fork branch `claude/prototypes` and nowhere upstream. Each needs Mickey's yes before a pull request. Pictures are in the project's files. Updated 1 January 2027 (evening: counts on random parts below).

## Waiting for a decision

| # | Prototype | What it does for the user | Pictures | Known limits | Depends on | Who upstream is near it |
|---|---|---|---|---|---|---|
| 1 | **Contour colour schemes** (blue–red default, white–black, yellow–dark red, cool–warm as in ParaView) | A result picture can match a client's or a course's house style, or print in grey. | s1-rainbow-window, s2-grey-window/-picture, s3-heat-window/-picture, s4-cool_warm-window | One scheme per model, not per picture | Nothing | Nobody. Our PR 1958 touches how the legend colours are lit. |
| 2 | **Large, centred report pictures** (the saved picture frames the part as the viewport shows it, and the legend strip has a frame) | A saved picture fills the image instead of leaving the part in one corner. | frame-bar-before / -rainbow-after, frame-plate-before / -grey-after, frame-block-before / -heat-after / -cool_warm-after | Headless pictures (no window) keep the old framing | Nothing | AXKore's PR 1675 adds a legend to agent screenshots. |
| 3 | **Beam Line** (a line of beams through typed points; shared nodes; sets for each point; the profile drawn standing while you type, with its height "up" or "in the frame's plane") | A crane beam takes 60 actions instead of 119, and a portal frame one line. The course's trap (an I beam on its side) shows before anything is made. | beam-before-nodes / -sets, beam-after-line-form / -line / -solved, frame-line-form, frame-height-up-warning | Each beam keeps its own orientation, so a section's Orientation no longer changes it, and Abaqus export refuses these beams (the tool says so). In 2D models choose height X or Y. | Nothing | Nobody on drawing from points. #1543 meshes sketch curves; smathles' #1549 / PR 1550 sets orientations by rules; both open. |
| 4 | **Support presets** (Pinned, Roller with a chosen rolling direction, an optional held twist; the form says what each holds; refused on solids, where a pin clamps) plus **the turn check** (a straight beam that can spin about its axis, or a frame on pins along one line, named before solving and in the solve error) | The crane beam drops further to 50 actions and the frame from 136 to 57. A pin and roller beam that would fail with "singular at node 13" is explained first. The frame sways 13.38 mm against an exact 13.376. | crane-pinned-form, crane-roller-form, frame-turn-warning, frame-sway, frame-by-hand | Presets are written as a Displacement support, so editing one later shows Displacement. The turn check looks only at beam-only pieces with plain supports (silent with ties, springs or connectors). | Nothing (best with 3) | Nobody. |
| 5 | **Auto Hex** (picks structured, suggested cuts, wall sweep or tet per body and says why), with **wall sweep** and the **wedge15** element | One button for bricks: 18 of 20 census parts mesh in hex; pipe tees and nozzles in hex20. | t1-tee-before-tet / t2-tee-after-auto-hex, h1-shaft-before-tet / h2-shaft-after-auto-hex, pipe-tee-wall, nozzle-wall, wedge15-stress-iso | Cross-drilled and countersunk parts are still tied next to the hole. About 1,900 lines in all. | wedge15 waits for an answer on our #2265 | #903 (asked for by 3Djuche, not assigned; takuto-NA has exploratory code). JSwetz's PR 2074 (#1265) meshes cut cells; our cuts would be offered to him as input, not as our PR. |
| 6 | **Join Bodies** (weld touching bodies into one before meshing) | A welded bracket of three parts meshes as one body with shared nodes, with no ties. Checked: stress within 1.3 % of hand, deflection +3.5 % (base plate bending). | j1-welded-before-three-parts, j2-welded-after-one-body-meshed | Refuses parts that only nearly touch (Fit Bodies first). Adds a part to the model file. | Fit Bodies, which waits for our PR 1656 | Nobody. |
| 7 | **Refine Here** (refines where the stress is highest, away from supports, solves again and shows the stress before and after) | One step shows whether a stress has settled: the rack beam goes from 49.5 to 45.4 MPa on the first refinement. | r1-bracket-before-default-mesh, r2-bracket-after-refine-here | Refuses sets of bare node numbers. One refinement per click. | Nothing | Nobody. |
| 8 | **Select Similar Faces** (pick one face, get every face like it in all bodies; faces slightly off the plane are named) | On an 87-body rack the four beam tops take two picks instead of five, and the 32 bolt heads one instead of 32. | s1-flange-before-one-hole, s2-flange-after-similar-faces | Planes and cylinders only | Nothing | smathles' #1583 / PR 1614 (loads on picked geometry without a set) would take these picks. |
| 9 | **Result pictures for a client** (one-click "most" legend when a few nodes set the colours; an automatic shape scale that keeps edges readable; the saved picture names the step, scale and peak) | The rack no longer shows all one blue colour, or a melted frame 1553 times too large; a saved picture reads on its own. | r43-1-rack-saved-picture-before / -after, r43-2-rack-window-before / -after, r43-3-shell-saved-picture-new | Caption only, no logo or title block | Builds on 2 | AXKore's PR 1675 |
| 10 | **Animated GIF clips, one legend per clip** (Export Animation writes one .gif that plays in a browser, a slide or a mail; a clip whose legend follows the field keeps one legend over all its frames; while a result swings, Max and Min keep the solved peak and say so; a mode shown after a static result is framed large, not in a corner) | A moving result goes to a client or into course slides without installing ffmpeg. The impact sample's clip no longer shows yellow for 95 MPa in one frame and for 8 MPa in another. Checked with an independent decoder. | cantilever-deformed.gif, cantilever-mode1.gif (project files), r55-impact-gif-frame5, r55-impact-gif-frame10 | One palette of 256 colours, so shading comes out in steps. Still needs a saved view and a saved render before exporting. | Adds a small LZW library (weezl, MIT or Apache, already in the lock file) | smathles: PR 2076 (WebM codec), PR 2077 (exports the load or mode cycle that Animate shows), both open. The GIF output fits on top of them. Our issue #2356 (impact and nonlinear clips rescale each frame) is open. |
| 11 | **Stepped plates as one shell** (Shell Mesh joins the two sheets of a wall that steps in thickness with a strip as thick as the thicker wall) | A plate stepping from 4 to 6 mm no longer comes out as two loose shells the solver refuses. Checked against fine solid models (flush steps 4 to 6 and 4 to 12 mm, and centred ones): deflection within 0.7 %, first mode within 0.4 %, stresses within 3 % from twice the thick wall's thickness off the step. Reviewed cold by an independent agent; its nine points are fixed. | none yet | Stresses near the step are not the solid's (Shell Mesh says so); the strip belongs to the thicker wall's face, so a load on that face takes it in. Steps round a tube and curved rims are not joined. | Nothing | jyviko owns Midsurface; our issue #2282 (no answer yet) names this and the other cure (offset sections). |
| 12 | **Midsurface keeps a thick plate under stiffeners** (the default thickness limit takes in a thin wall that is clear once taken in) | The stiffened plate's midsurface is whole (110,700 mm², was 49,200) and one mesh. 13 of the 14 thin census parts now give one clean shell (was 9 on develop). | none yet | Changes what Midsurface builds by default, so it is the maintainers' call. | Nothing | Options on our issue #2280 (1 Jan); our PR 2281 warns only. |
| 13 | **Smaller ones** | See below | | | | |

**Smaller ones (13):**
- **Memory refusal says what to do.** "Limit reached" becomes a setting and a value, with this computer's memory. Limit: needs the solver's shortfall number. Nobody near.
- **Tie warning tells an overhang from a gap.** Free nodes past the other part's edge get a calm line. Nobody near.
- **Card offers Absorb after Check Geometry finds slivers.** The course's next step, on the card. Nobody near.
- **Midsurface only when every part is thin.** It is no longer offered on a solid assembly with one thin plate. Sits beside jyviko's Midsurface.
- **Activity card keeps room for its newest event** under a tall panel. Nothing upstream shows the bug in a test, so it stays fork-only.
- **Shell UX fixes** (saved picture centred on shell models, Mesh stage after Midsurface). Nobody near.
- **Loose mesh piece named.** It overlaps our PR 1656.
- **Remove small details on the B-rep.** It waits for jyviko on #1903 (drafts 1914, 1936).
- **Follow faces after a changed CAD file.** smathles' PR 2135 is the by-hand version.
- **Fatigue data** (classes by range, partial factors). It comes after PR 2096.

## Proven on random parts (1 January 2027)

The study is fork-only, on branch `claude/proto-fuzz` (`crates/engine/src/cmd/proto_fuzz.rs`, this branch plus the study). Every tool was run on random parts. Each result must be right or refused with a reason. In every run, one undo gave the model back and a saved and reopened model was the same.

| Tool | Parts | Right | What was checked |
|---|---|---|---|
| Auto Hex (5) | 200 random parts and block pairs | 200 | Volume within 0.5 % (3 % curved); no body lost; valid; touching pairs tied and said; a pulled block exact to P L / (E A) (14 of them). Every one took the structured route. |
| Auto Hex, other routes | 30 cross-drilled blocks and holed L brackets | 30 | All went to tetrahedra with the reason said; volume within 0.2 % |
| Join Bodies (6) | 60 pairs: touching, 0.05 mm into each other, 0.02 mm apart | 40 joined; 20 refused | Joined: one body, volume exact to 1e-4, tet mesh with no crack. Refused pairs: all 20 that were 0.02 mm apart, each with "close the gap first (Fit Bodies)". |
| Fit Bodies, then Join | the same 60 pairs | 60 | As above; the gap closed and the overlap counted once |
| Refine Here (7) | 100 pulled parts in tet10 | 100 | Refined, solved, the mesh volume the part's; the pull moved towards a fine mesh's value every time |
| Select Similar Faces (8) | 140 parts | 140 | Every hole of a plate, every rib top, all four rounded edges, a block's one top |
| Beam Line and support presets (3, 4) | 300 beams and frames | 300 | Simply supported, cantilever, two spans, at an angle in plan, portal frames, against hand formulas within 1e-11. All 50 beams free to spin were named. **Fixed:** a step's own solve now names the spin, as Solve All did. |
| Midsurface and Midsurface Sections (12) | 40 thin parts | 40 kept, 35 within 5 % | Every wall, hole and thickness kept: area within 1.4 %, each section's thickness exact. Bent under their own weight against solid tet10: 35 within 5 %, 5 channels off by 5.5 to 8 % in either direction. One of them, taken to convergence, came within 3 %. |

**Seen on the way, not the tools' fault:** hex20 at a size of 1.5 wall thicknesses was 15 % too stiff on a thin channel, with nothing said. It came within 2.5 % at one wall thickness. Thin-wall layers are on our issue #2210.

## Already decided

- **Offered with Mickey's OK:** setup symbols before meshing (PR 2315), colour by section (PR 2317), Fit Bodies (after PR 1656), Midsurface Sections (ask jyviko first).
- **Opened as small PRs by the coordinator's call:** the Pick row (PR 2336), a new set takes its picks (PR 2337), pre-filled form names (PR 2347), a beam framed as it grows (PR 2343).

## Clean branches on today's develop (no PR before Mickey's yes)

| Branch | Holds | Tests |
|---|---|---|
| `claude/offer-colour-schemes` | 1, stacked on PR 2317 (colour by section) | render, engine and ui-egui pass |
| `claude/offer-report-pictures` | 2 | render, engine (pictures) and ui-egui pass |
| `claude/offer-beam-line` | 3 and 4; carries its own copy of PR 2343's box test | model, engine and ui-egui pass |
| `claude/offer-section-colours`, `claude/offer-midsurface-sections` | the earlier two (31 Dec); on develop 24a0926a (1 Jan) | engine, ui-egui pass |
| `claude/offer-fit-bodies` | Fit Bodies and Remove Body, on top of our PR 1656 as it is now (1 Jan) | model, geometry, engine pass |
