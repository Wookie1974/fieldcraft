# Prototypes waiting for Mickey's decision

Everything here is on fork branch `claude/prototypes` and nowhere upstream. Each needs Mickey's yes before a pull request. Pictures are in the project's files. Updated 1 January 2027.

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
| 10 | **Animated GIF clips, one legend per clip** (Export Animation writes one .gif that plays in a browser, a slide or a mail; a clip whose legend follows the field keeps one legend over all its frames) | A moving result goes to a client or into course slides without installing ffmpeg. The impact sample's clip no longer shows yellow for 95 MPa in one frame and for 8 MPa in another. Checked with an independent decoder. | r55-impact-gif-frame5, r55-impact-gif-frame10 | One palette of 256 colours, so shading comes out in steps. Still needs a saved view and a saved render before exporting. | Adds a small LZW library (weezl, MIT or Apache, already in the lock file) | smathles: PR 2076 (WebM codec), PR 2077 (exports the load or mode cycle that Animate shows), both open. The GIF output fits on top of them. |
| 11 | **Smaller ones** | See below | | | | |

**Smaller ones (11):**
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

## Already decided

- **Offered with Mickey's OK:** setup symbols before meshing (PR 2315), colour by section (PR 2317), Fit Bodies (after PR 1656), Midsurface Sections (ask jyviko first).
- **Opened as small PRs by the coordinator's call:** the Pick row (PR 2336), a new set takes its picks (PR 2337), pre-filled form names (PR 2347), a beam framed as it grows (PR 2343).

## Clean branches on today's develop (no PR before Mickey's yes)

| Branch | Holds | Tests |
|---|---|---|
| `claude/offer-colour-schemes` | 1, stacked on PR 2317 (colour by section) | render, engine and ui-egui pass |
| `claude/offer-report-pictures` | 2 | render, engine (pictures) and ui-egui pass |
| `claude/offer-beam-line` | 3 and 4; carries its own copy of PR 2343's box test | model, engine and ui-egui pass |
| `claude/offer-section-colours`, `claude/offer-midsurface-sections`, `claude/offer-fit-bodies` | the earlier three (31 Dec) | passed then |
