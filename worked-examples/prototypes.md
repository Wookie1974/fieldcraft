# Prototypes: one page to decide from

Everything here is on fork branch `claude/prototypes` and nowhere upstream. Pictures are in the project Library (names below). Updated 2 January 2027, 14:30 Berlin. **Mickey answered on 2 January: offer the tools marked "yes" to the maintainers, one at a time.**

| Tool | What it does, in one sentence | Picture | What it saves | Tested how | Mickey, 2 Jan |
|---|---|---|---|---|---|
| Contour colour schemes | Results in blue to red, grey for print, yellow to dark red, or cool to warm. | s2-grey-picture, s4-cool_warm-window | A client's or course's house style without image editing | render, engine and UI tests; pictures of each scheme | yes (with report pictures) |
| Large, centred report pictures | A saved picture frames the part as the viewport shows it, the legend in a framed strip. | frame-plate-before / -grey-after | Cropping by hand for every report picture | picture tests, before and after on three parts | yes |
| Beam Line with Pinned and Roller | Beams drawn through typed points with shared nodes, and supports that say what they hold. | beam-after-line, crane-roller-form | A crane beam 119 actions to 50, a portal frame 136 to 57 | 300 random beams and frames against hand formulas to 1e-11 | yes |
| Auto Hex | One button meshes each body in bricks where it can and says why not. | t2-tee-after-auto-hex | Choosing a hex method per body by hand | 200 random parts, 100 random assemblies (100 right), 20-part census 18 in hex | yes, one at a time |
| Join Bodies | Touching bodies welded into one before meshing, so nodes are shared and no ties are needed. | j2-welded-after-one-body-meshed | Tie set-up and its traps | 60 random pairs; welded bracket within 1.3 % of hand | yes, one at a time |
| Refine Here | Refines where the stress is highest, solves again and shows before and after. | r2-bracket-after-refine-here | Remeshing by hand to see if a peak settles | 100 random pulled parts, each moved towards the fine-mesh value | yes, one at a time |
| Select Similar Faces | One pick gets every face like it in all bodies. | s2-flange-after-similar-faces | 32 bolt heads in one pick instead of 32 | 140 random parts | yes, one at a time |
| Animated GIF export | Export Animation writes one GIF with one legend for the whole clip. | cantilever-deformed.gif | ffmpeg and a video editor for a moving result | checked with an independent decoder | yes |
| Shell thickness display | Shells drawn as thick as their sections, offset included, turning with the shape and closed where cut. | r67-thick-vessel-pad-outside-cut-thick | Spotting a wall offset to the wrong side | render tests (placement, turning, caps, shared edges); 250k elements drawn in 0.6 s | yes |
| Undeformed outline | A faint outline of the part where it was, under the deformed shape. | r69-deformed-after-outline | Toggling back and forth to see the motion | outline test; pictures on develop and here | yes |
| Sharp-corner note and "Since the last mesh" | Solved again on another mesh, the card says how far the peak moved, and warns when it rises at a sharp inside corner. | r69-refine-card-corner-warning | Noting peaks by hand; trusting a stress that never settles | an L bracket warned, a rounded one and a plate with a hole not | yes (split below) |
| Drawn difference | Difference draws one result minus another on the part, white where nothing changes. | r70-difference-drawn | Reading two contour pictures side by side | a bar under two loads: exact to 1e-12 | new, not asked yet |
| Stepped plates as one shell; thick plate under stiffeners | Midsurface cases our issues #2282 and #2280 describe. | none | Loose shells the solver refuses | against fine solid models within 0.7 % | waits for jyviko |

**Who answers which mesh question (so no question gets two answers):**
- *"Has my stress converged, or is it a singularity?"* is AXKore's `results.convergence` (#1652, PR 1698): several meshes on purpose, Richardson extrapolation, GCI, a verdict. We don't build a second one.
- *"I remeshed myself: how far did the peak move?"* is our "Since the last mesh" row. It is bookkeeping only and gives no verdict. It compares two solves that differ only in the mesh.
- *"This peak sits at a sharp inside corner and rose"* is our corner note. It states a geometric fact with a cited reason (Williams 1952) and does not classify convergence. Once PR 1698 lands, the note points to it ("run Convergence to be sure") rather than saying more.
- *"Is this one mesh fine enough?"* (after a single solve) is our fork branch `claude/mesh-error`. Its factors were measured on parts, not taken from theory, so it is not offered as it stands. It stays private until it rests on a cited estimator (Zienkiewicz–Zhu).

## Details per tool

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

## Bolted plates and thick shells (2 January 2027, later)

**Bolted plates, #2422.** This is the open lead from the assemblies round. A bolt ran through a cover plate and the base, every pair was tied, and the solve was still singular at a base node by the hole. The cause: Partitioned Mesh picks the side of a tie that follows by body name. The cover ("I2c") followed the bolt ("I2"), which itself follows the base. The cover's node at the hole's rim was then tied to the base twice over, nearly the same constraint twice.
- Rebuilding the ties by hand on the same mesh confirmed it. The bolt following both plates solves, and the bolt tied to the cover only solves.
- Fix: between bodies, the smaller (by volume) follows the larger. It is in **PR 2050** (ours, no maintainer review yet) with the issue's model as a test, and on this branch.
- In the 100 random assemblies, Partitioned Mesh now solves 97. The other 3 are tubes its meshes leave loose, which it now names.
- Auto Hex (round 68, below): its 2 such cases are fixed.

**Shells drawn as thick as they are (prototype 14).** A "Shell thickness" switch in the display menu, and `view.shells` for scripts, draw each shell element as follows:
- its top face, on the side its normal points to, in the element colour;
- its bottom face, darker;
- a rim, between the two in shade, along the free edges.

Each face is placed by the section's thickness and offset: the mid-surface lies at −offset × thickness along the normal. Nobody has it upstream (searched; closest are PR 1633's side arrows and our colour by section).
- Pictures, on the fork's `ux-images` branch as `r67-thick-*.png`, thin and thick of each: a plate; a tube; a plate in two thicknesses; a vessel with a welded pad on the outside and on the inside, close up and cut across. With the pad outside, a raised step shows on the crown. With the pad inside, the outside stays smooth, and the cut shows the wall thickening inwards.
- Contours, a section cut and a saved picture draw right with it on. Each corner keeps its node, so colours and deformed shapes follow.
- Speed: drawing 250,000 shell elements thick takes 0.6 s, against 0.24 s thin (was 1.4 s; round 68). It happens only when the switch or the model changes; turning the view costs nothing extra.
- Round 68 closed both limits: in a deformed shape the offset turns with each node's rotation (linear static and modes), and a cut through a thick shell is closed by a cap across its thickness, banded by the field in results. Tests `thick_faces_turn_with_their_nodes` and `a_cut_through_a_thick_shell_is_closed`. A cold read of the code found two points (indexing in the cap code, a corner lying exactly on the cut plane left out); both fixed.
- Left open: a nonlinear step's frames keep no rotations, so there the faces move with the nodes but do not turn.
- For Mickey to decide: whether to offer it. It changes nothing unless switched on.
- Test: `shells_drawn_thick_lie_where_their_offset_puts_them`, with offsets +0.25 and −0.25 on two strips, whose steps land on opposite sides.

## Auto Hex ties (2 January 2027, round 68)

The 2 random assemblies Auto Hex left singular (74 and 80) were **rings of ties**: the cover followed the base, the base followed the bolt, the bolt followed the cover. The bolt's shank is one face through both plates, so its mesh faces cross the plates' meeting; by the cover rule alone the base then follows the bolt.
- Auto Hex now picks the following side by cover first (the side the other covers follows, #1843), then by size where each covers the other (the smaller body follows, as PR 2050), then by area. Then it looks for rings and turns the ring's ties that go against the size order, so no body follows itself.
- 100 random assemblies: **100 right** (was 98). Mass within 0.55 %, reactions equal the weight to 2e-12.
- The price, against #1843: part-covered ties went from 132 to 137 pairs (1,235 to 1,420 faces), mostly a bolt's shank following the base. Each one is named in the warnings, as before.
- About 40 other assemblies had rings too, and they solved before. They may have been badly conditioned, with nothing said, so turning every ring is the safer choice.
- Test: `a_bolt_through_two_plates_follows_both_and_solves` (the #2422 model through Auto Hex) and `a_ring_of_ties_is_found`.

## Rings of ties, results view, everyday tasks (2 January 2027, round 69)

**Do rings of ties give wrong numbers?** No, not beyond what tying does anyway.
- On develop no ring can form. Its tie roles follow a fixed order: mesh.cells by name (by size with PR 2050), interaction.contact.find by part number. Rings came only from the Auto Hex prototype.
- The 36 assemblies Auto Hex left with a ring were solved with the ring kept and with it turned, under gravity down and sideways, and compared with a joined tet10 mesh (Fit Bodies, Join Bodies) held at the base's underside.
- Kept and turned agree on the largest deflection to 0.04 % in 33 of the 34 that solve. Locally (deflection at each body's top) they are the same too, except assembly 56: there turning brings the top points from 24 % to 9 % of the reference.
- Against the joined mesh, assemblies with rings (median 10 % off in largest deflection, 15 % at the top points) do no worse than those without (9.5 %, 14 %). That gap is the same for both. It comes from Auto Hex's coarse hex8, which is too stiff in bending (#2201, our PR 2202), and from tying.
- So: nothing to file; turning rings stays, because it fixes the 2 singular cases and helps one.
- Study `ring_study` on claude/proto-fuzz; data in ~/fieldcraft-notes/r69.

**Results view, develop against this branch.** Walk `ux_results.rs` (`results_view_looks`) runs on both.
- This branch already reads better: legend numbers all with the same digits, round deformation scale (20×, not 46.55×), the solve card's details.
- **Fixed (clearly unfinished): a deformed shape now shows the undeformed outline**, thin and faint in the dim text colour: the part's edges (sides only one face has, or where faces turn by more than 30°). Test `the_undeformed_outline_is_the_parts_edges`. Pictures r69-deformed-before-develop.png and r69-deformed-after-outline.png in the Library.
- For Mickey (taste, unchanged):
  - coarse tet4 contours look patchy, because their stress is constant per element and averaged at the nodes; smooth shading would hide what the mesh says;
  - element edges darken a fine mesh's colours; they could fade as the mesh gets dense;
  - in SI, displacements read 3.470e-4 m; mm might read better;
  - a bracket fills only half the view after Fit.

**Everyday tasks, counted in the window:**
- Change a load and solve again: 4 actions (open the load, type, OK, Run again). The contours stay. Fine.
- Compare two load cases: about 5 actions for the second load and step, 1 to solve both, then Difference (3 to 4): it answers with a table only, nothing drawn. Next candidate.
- Refine and see whether the stress settles: 4 to 5 actions a level, with the peak written down by hand. On the bracket the peak jumped from the hole (332 MPa) to the inside corner and rose 332, 354, 441 MPa, with nothing said. **Fixed:** solved again with the same loads on another mesh, the solve card shows "Since the last mesh: +24.8 % (was 353.7 MPa)". Where the peak rose at (or one side from) a sharp inside corner, a warning says it never settles there (Williams 1952), and to read the stress away from it or model the radius. Tests: the L bracket is named; a plate with a hole is compared but not called a corner. Picture r69-refine-card-corner-warning.png.

## Assemblies, looks and the 3D mouse (2 January 2027)

**100 random assemblies** of 4 to 12 bodies each: a base plate with blocks, L brackets, washers carrying blocks, tubes through holes, and cover plates bolted through. One item in five stands 0.02 mm off the plate or 0.05 mm into it. The study is `proto_assemblies` on `claude/proto-fuzz`. Mass is checked against the bodies' exact volume, and reactions under gravity against the weight.

| Route | Right | Refused |
|---|---|---|
| Fit Bodies, then Join Bodies | 100 | 0 |
| Auto Hex | 98 (100 since round 68) | 2: singular, every pair tied (fixed in round 68, above) |
| Partitioned (develop) | 95 | 5: 3 tubes left loose, now named (fix below); 2 as in the last row |
| Tet (develop) | 3 | 97: the joins are cracked, and Tet says so |

Where it solved, the mass was within 0.55 % of the bodies' and the reactions equalled the weight to 1e-11.

**Fixed on this branch:**
- Join Bodies refused a block on a washer on a plate as "loose pieces", because together the parts seal a cavity. It now counts pieces of solid, not shells.
- Partitioned and Tet Mesh now name a part they left joined to nothing. A tube through a hole can meet the plate where neither mesh's faces lie on the other's. Develop then ties nothing, says nothing, and the solve reports only a singular stiffness.
- Fit Bodies now says when cutting an overlap leaves a skin thinner than the gaps it closes. On the rack, two beams 0.1 mm apart in height left a 0.1 mm skin. One beam then had 101,703 elements at 8 mm, where it needs about 200, and the solve asked for 18 GB.

**Still open:** on 2 Partitioned and 2 Auto Hex assemblies, every pair is tied, yet the solve is singular at a base plate node that several ties reach. All four have bolts through a cover plate and the base. Repro: `asm-14-script.json` in the study's notes. It happens on develop too, and the reason given is generic.

**Looks, four jobs at 1500 × 940 and 2560 × 1440** (bracket, ribbed shell panel, portal frame, the rack). Five fixed here, with before and after pictures on the fork's `ux-images` branch (`r66-*.png`):
1. The shell legend's surface note is in two short lines, so the legend keeps its width.
2. The selection filter is as wide as "Element faces", which was cut to "Element fac…".
3. The solve card's peaks and forces wrap instead of being cut mid-number ("-40,00…").
4. The Display Style card says the style in words, not `shaded_edges`.
5. The shell Offset help says on which side of the nodes the wall lies (from the accuracy thread's job 20).

Left as they are, a matter of taste or bigger work:
- Black element edges over contours turn finely meshed spots (holes) dark.
- Shells take their colour from their element kind (tan), not their section.
- The "Solved" notice can sit over the lower right of the model in the laptop window.
- The window does not refit the model when it is resized.
- The rack's browser lists 87 bodies flat.
- **Shells are drawn without their thickness or offset.** A wall on the wrong side does not show; the accuracy thread found this in job 20. Drawing shells as thick as they are, like beams, is a feature for Mickey to choose.

**3D mouse, 17 recorded takes replayed at 60 frames a second** through the app's own step (`replay_study` on `claude/proto-fuzz`). The window's CPU work per frame, with drawing left to the GPU:

| Model | Median | 99th percentile | Worst | Scene rebuilt while turning |
|---|---|---|---|---|
| block, 1,000 elements | 1.0 ms | 1.6 ms | 4 ms | never |
| rack, 85 bodies, 11,545 elements | 1.4 ms | 4.3 ms | 6 ms | never |
| block, 1,000,000 nodes | 1.1 ms | 1.7 ms | 3 ms | never |

PR 1201's harness today: the motion pipeline takes 5 µs at the 99.9th percentile (budget 500 µs) and 27 µs at worst (budget 25 ms). The GPU's own drawing of a million nodes cannot be measured here, because the server has no GPU. Without one, software drawing takes about 180 ms a frame. A turn on Mickey's PC would show it.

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
