# From imported CAD to a good mesh

> **In the official release v0.11.0:** ◐ works with a change. Steps and sizes as written, except *Growth rate* in a local size and quadratic shells, which came later. Its numbers are from develop. [All pages](../release.md)

What to do between *File › Open* on a STEP file and a mesh you can trust: seven steps, each one rule, the parts
and numbers that show why, and what FieldCraft tells you by itself. The parts are our own, made in SolidCraft and
taken through STEP, so they arrive as a real import does: without a feature tree. The numbers come from FieldCraft
develop 816c2382 (December 2026). Where an open pull request changes the answer, the step says which.

Read [Before you trust a result](../trust/rules.md) too. It covers the element choice (its rules 1 and 2) and
mesh convergence (rule 3), and this guide does not repeat them.

**The short version, for the wall:**

1. Run *Check Geometry* first, at the element size you will mesh with.
2. Small details that do not matter for strength cost elements and spoil them: take them out, and write down how
   much volume that cost.
3. Overlaps double material, gaps break the load path, loose parts make the solve singular. Find all three before meshing.
4. Bricks if one sweep, revolution or block fits; tetrahedra otherwise; shells for thin walls.
5. Quadratic elements, or hex8 with incompatible modes (trust rule 1).
6. Put enough elements round every fillet and hole where the stress matters.
7. Read the mesh quality: the worst element, not the average.

---

## 1. Check the import

**Rule.** Before meshing, run **Check Geometry** with the element size you mean to use. It lists what is small
against that size: short edges, small and sliver faces, faces of two bodies that come close, and (with #1656)
bodies that overlap.

**Where.** Geometry tab, **Check**. Type the *Element size*: the form leaves it empty and then checks against a twentieth of the part (with PR 2236 the empty field says *diagonal/20*). The findings are marked in red in the picture.

**Example.** Four parts after import, each checked at its element size:

| Part | Size | Check Geometry finds |
|---|---|---|
| Cast housing with 2 and 6 mm rounds, bosses, Ø5 holes | 5 mm | 4 sliver faces |
| Plate with a 1 mm deep engraving | 4 mm | 17 short edges, 9 sliver faces, 8 small faces |
| Bracket with a grooved Ø8 hole | 3 mm | 4 short edges, 10 sliver faces, 3 near faces |
| Block with a 0.05 mm step, a 0.2 mm chamfer, a 0.3 mm round | 3 mm | 6 short edges, 3 sliver faces |

Each finding is a place where the mesher must put small elements, or bad ones.

**What it does not find.** A gap between two bodies, such as a 0.2 mm weld gap: #2028, with fixes by other
contributors in #2040 and #2148. The mesher then ties across the gap; #2050 makes it say so (step 3).

**FieldCraft today:** works. #2009 makes the findings table readable, #2017 keeps the markers to the Mesh
workspace, and #1914 stops it from calling a narrow ring's seam a short edge.

## 2. Take out the small details

**Rule.** A round, an engraving or a tiny step far from where you read stress changes the result by little and the
mesh by a lot. Take it out of the model you mesh, and say in the report what you took out and how much volume it was.

**Example.** The same four parts, meshed with quadratic tetrahedra (tet10) as they came and with their small details
deleted from the shape:

| Part | As imported | Details deleted | Volume change |
|---|---|---|---|
| Cast housing | 108,909 tet10, worst element 0.308 | 45,725 (−58 %), worst 0.360 | +0.56 % (two Ø5 holes filled) |
| Engraved plate | 11,116, worst 0.337 | 4,274 (−62 %), worst 0.386 | +0.12 % |
| Bracket, grooved hole | 14,757, worst 0.287 | 11,020 (−25 %), worst 0.364; now all bricks | +0.08 % |
| Block with slivers and steps | 69,777, **worst 0.045**, 157 s | 11,368 (−84 %), worst 0.386, 2 s; now all bricks | +0.13 % |

The block's 0.05 mm step forced elements so flat (0.045) that its stresses near the step mean nothing. Without the step it
also meshes in bricks.

| | Engraved plate before | after |
|---|---|---|
| What Check Geometry marks | <img src="https://raw.githubusercontent.com/Wookie1974/fieldcraft/study-1903-images/round16/engraved-plate-1-imported-check.png" width="300"> | <img src="https://raw.githubusercontent.com/Wookie1974/fieldcraft/study-1903-images/round16/engraved-plate-3-removed-check.png" width="300"> |
| The mesh | <img src="https://raw.githubusercontent.com/Wookie1974/fieldcraft/study-1903-images/round16/engraved-plate-2-imported-mesh.png" width="300"> | <img src="https://raw.githubusercontent.com/Wookie1974/fieldcraft/study-1903-images/round16/engraved-plate-4-removed-mesh.png" width="300"> |

**FieldCraft today:**
- A part made in SolidCraft (with its feature tree): **Defeature** (Geometry tab, *Defea…*) suppresses the features
  you pick, and the shape is rebuilt without them. This works.
- An imported part: the released tools only hide faces from the mesher (**Absorb Faces**, **Merge Faces**; #1914, #1933,
  #1936, #1949 add more). The shape and the mesh barely change: −10 % elements at most on these four parts.
- Deleting the details from the imported shape, as in the table, is on a fork branch and waits for the maintainer's
  answer on #1903. Until then, delete them in SolidCraft (*Delete Face*) and import again.
- When you take out rounds, take a whole chain: a round and the corner blends where it runs into the next one.
  SolidCraft refuses part of a chain (#1936 proposes them whole).

## 3. Overlaps, gaps and loose parts

**Rule.** In an assembly, look for three things before you solve. Overlapping bodies count the overlap twice, in
stiffness and in mass. A gap breaks the load path, or the mesher bridges it as if the parts touched. A loose part,
connected to nothing that is held, makes the solve stop with "the stiffness is singular".

**Example.** Ten small assemblies, each meshed with **Partitioned Mesh** and solved under their own weight:

| Assembly | What FieldCraft says | With |
|---|---|---|
| Pin pressed 0.025 mm into its hole | "Pin and Plate overlap by up to 0.025 mm where they are tied" | #1656 (Check Geometry lists the overlap: 7.9 mm³, 0.33 % of the pin), #2050 (the tie warns) |
| Block 0.1 mm into a plate | "overlap by up to 0.1 mm" | the same |
| Block 0.2 mm above a plate; a welded frame with 0.2 mm gaps | "tied across a gap of up to 0.2 mm … take these faces out of tie `tie_Plate` … and add contact" | #2050 |
| Clip floating 1 mm inside a housing | "body `Clip` (18 elements) is not connected to any active boundary condition … or leave it out of the analysis: mesh.clear {"bodies":["Clip"]}, then take it out of the sets that name it" | #1656 |
| Bolts with washers, a flange pair, a shaft in its hub, a bracket on a plate | nothing: every part joins and the reactions balance | today |

**A second census** (round 38, twelve assemblies taken through STEP, meshed with **Tet Mesh**, the plate held, a push on top):

| Assembly | Develop today | With our open work | Fixed in FieldCraft? |
|---|---|---|---|
| Block exactly on a plate (the control) | meshes, solves | the same | nothing to fix |
| Block 0.2 mm into the plate | nothing said; at 4 mm elements the mesher snaps the faces together, at 3 mm the solve is refused ("singular") | Check Geometry: interference, 240 mm³ | **Fit Bodies** cuts the overlap out of the block: −240 mm³ |
| Block 0.1 mm above the plate | the same as above | **not found** (the check misses it: #2028) | **Fit Bodies** moves the block's bottom down 0.1 mm: +120 mm³ |
| The plate in the file twice | nothing said, and it **solves**: the plate counts twice | interference, 60,000 mm³ (the whole plate) | **Leave Out** the copy (Fit Bodies refuses and says so) |
| Bolt loose in its hole, washer 0.05 mm off the plate | the solve stops with a node number | the model check names the washer and the bolt | Fit Bodies closes the washer's gap (+8 mm³); the bolt needs contact or a tie |
| Block with 0.5 mm fillets | 4 short edges, 2 sliver faces | the same | Absorb Faces; #1903's remove for fillets |
| Three letters engraved 0.3 mm deep | 57 findings, unnamed | **Find Small Details**: three engravings | **Remove Details** fills them |
| 0.05 mm sliver step on the block's side | 2 short edges, a small face | a step | Absorb Faces |
| Dowel pin modelled inside the block | the solve stops with a node number | interference 565 mm³ (the whole pin); the pin is named as loose | Fit Bodies cuts the hole into the block; then tie the pin |
| 0.5 mm speck floating beside the parts | the solve stops with a node number | the model check names `Speck` | **Leave Out** |
| Shaft 0.02 mm larger than its bore | nothing said | interference 12.6 mm³ | Fit Bodies opens the bore; for a press fit that matters, contact with interference (#1780, from another contributor) |
| One block into the plate, one above | nothing said | the overlap found, the gap not | Fit Bodies on each |

**What to do.**
- **An overlap** that is a press fit: model the parts at their nominal size only if the fit does not matter for your
  answer; otherwise take the overlap out of one part and use contact.
- **A gap or an overlap that should not be there** (a modelling slip): **Fit Bodies** (fork prototype, Geometry › *Clean up*;
  `geometry.bodies.fit {"body": "Block", "to": "Base"}`) makes the first part touch the second on the B-rep: the faces
  facing the other part across a small gap are moved onto it, an overlap is cut out. Tick *Preview only* first: the
  reply names each face, its gap and the volume change, and changes nothing. Undo takes it back. On the plate and block,
  held at the plate's ends and pushed on top (tet10 at three element sizes), the fitted models move at the block's top
  within 0.2 % of the block that touches from the start, and their stresses away from the joint differ from it by no
  more than the control's own scatter between the three meshes (2 to 5 %).
- **A gap** that should be closed (a weld): close it in the CAD, with Fit Bodies, or accept the tie and say so in the report. A gap that
  should stay open: take those faces out of the tie (**Edit Tie**) and add contact.
- **A loose part**: tie it, hold it, or leave it out. To leave it out, clear its mesh (**Clear Mesh**: type it in *Search commands*, Ctrl+K, and pick the body; with PR 2236 it is a button in the Mesh tab's *Edit* group),
  then take it out of every set that names it (**Edit Set**, or the set's row in the Browser). If it was alone in a set, delete the set and its section. Then the check
  is clean and the solve runs. (On #1516 we have proposed one action, *Leave Out of Analysis*, that does all of this in one step.)

**FieldCraft today:** **Tet Mesh** joins bodies whose faces lie within twice its tessellation tolerance (a thousandth of
the bodies' size), so whether a 0.1 mm gap or a 0.2 mm overlap is bridged depends on the element size, and when it is,
nothing is said (no issue yet). Without #1656 and #2050 none of these is said before the solve: an overlap and a gap mesh and
solve silently, and a loose part stops the solve with a node number. A 0.025 mm press fit also read as 0.11 mm until
#2050's latest change.

## 4. Bricks, tetrahedra or shells

**Rule.** Use bricks (hexahedra) where one extrusion, sweep, revolution or block fits the part. Use tetrahedra where
none does; quadratic tetrahedra (tet10) are as accurate, with more unknowns. Use shells for walls thin against their
span, from **Midsurface**.

**Where.** **Partitioned Mesh** (Mesh tab, *Partiti…* on a narrow window; whole with PR 2236) with *Auto (hex, else tet)* tries bricks on every body and falls back to tetrahedra, saying why.
**Midsurface** (Geometry tab), then **Surface Mesh** (Mesh tab, *Quad*), for shells.

**Example, bricks.** Six everyday parts, *Auto* at 3 to 4 mm:

| Part | Result |
|---|---|
| Flanged pipe with bolt holes | bricks (extrusion), 1,778 elements, worst 0.54 |
| Splined hub | bricks (extrusion), 2,758 elements, worst 0.49 |
| Spoked pulley | tetrahedra after 252 s today; bricks in 0.5 s with #2092, and a quick refusal with #2226 | | **hex**, extruded · 0.68
| Pipe tee | tetrahedra: holes or branches in more than one direction | | **hex**, through the wall · 0.39
| Lever with crossing holes | tetrahedra: the same | | **hex**, 2 suggested cuts, one mesh · 0.51
| Hollow shaft with a cross hole | tetrahedra: the same |

Parts with features in more than one direction need splitting into blocks (**Partition**) first, by hand today;
#1265, claimed by another contributor, is to do it automatically. #2219 makes the reason one plain sentence. A stepped shaft
with a fillet revolves into bricks with #2150; a keyed shaft extrudes with #2092.

**Example, shells.** Four thin parts from STEP, shell (quad4) against a solid (tet10, checked with hex20), deflection
under gravity:

| Part | Shell | Solid | What to watch |
|---|---|---|---|
| Bent sheet bracket with holes, 2 mm | 0.00686 mm | 0.00686 mm | nothing: 100 % quadrilaterals |
| Box section 60 × 60 × 3 | 0.00081 mm | 0.00081 mm | Midsurface finds no wall until you set *Largest thickness* to 10 mm (solidcraft#44385) |
| Ribbed cover, two 3 × 15 ribs | 0.00190 mm, then **0.00133 mm** with #2200 | 0.00130 mm | without #2200 the ribs hang on a few nodes: 46 % too soft, no warning |
| Plate stepping from 4 to 2 mm | does not solve | 0.0429 mm (beam theory 0.0436) | the two sheets are not joined; Surface Mesh warns of a "slot". SolidCraft is working on stepped walls |

**FieldCraft today:** Midsurface does flat and cylindrical walls; round walls meeting round walls (a nozzle on a tank)
are not joined yet (solidcraft#43892). Read both shell faces (trust rule 7).

**Element order.** The Partitioned Mesh form starts on *Linear*: click *Quadratic* (step 5).

## 5. Element order

**Rule.** As trust rules 1 and 2: quadratic elements, or hex8 with incompatible modes. More layers through a thin wall
do not repair a linear element. A plate 200 × 40 × 4 mm, as a share of beam theory:

| Layers | hex8 | hex8 incompatible | hex20 |
|---|---|---|---|
| 1 | 64 % | 98 % | 98 % |
| 2 | 68 % | 98 % | 98 % |
| 3 | 69 % | 98 % | |

**FieldCraft today:** the mesher and the Section form start on the linear, fully integrated element. #2202 warns, #2210
asks for a better default, and #2221 lets incompatible modes work on meshes with a few wedges.

## 6. Fillets and holes

**Rule.** Where you read a stress, the fillet or hole needs elements round it: as a start, a quarter circle in at least
three to four elements. Check by halving the size there (trust rule 3).

**Where.** Mesh tab, **Local Size**, on the fillet's faces, before meshing. Tetrahedra refine round curved faces by themselves
(the curvature angle in the Tet Mesh form); bricks do not yet.

**Example.** A notched bar in tension. The peak stress over the nominal one (Kt):

| Mesh | Kt |
|---|---|
| tet10 at the default size | 2.87 to 2.91 at every size tried |
| hex8, default | 2.67 |
| hex20, default | 2.80 |
| hex8 with a 1 mm local size at the notch | 2.877 |
| hex20 with local sizes | 2.875 |

Bricks at the default size put too few elements round a small fillet and read the peak 3 to 8 % low. With local sizes
they agree with tet10.

**FieldCraft today:** set the local size by hand for bricks. #2152 asks the maintainer whether bricks should refine round
curved faces by themselves (numbers and three options there).

## 7. Read the mesh quality

**Rule.** After meshing, read the **worst** element (the smallest scaled Jacobian, 1 is a perfect element), not the
average. For a stress you will use, the elements where it sits matter most.

**Where.** Mesh tab, **Quality**. Its panel shows the smallest, mean and largest scaled Jacobian and a histogram, and offers *Relax around worst element*. "All valid" only means no element is turned inside out: the block's 0.045 is "valid". With PR 2233, Quality also counts the elements below 0.2 (the limit *Mark Bad Elements* uses) in a red *Poor* row, says where the worst one is, and turns its card yellow: the block reads "1,355 below 0.2", worst near (30.2, 30.6, 20.0) mm, on the step.

**What the numbers mean**, from the parts above:
- **0.5 and up:** good. Extruded and revolved bricks are usually here (the flanged pipe 0.54, the pulley with #2092 0.50).
- **0.3 to 0.5:** normal for tetrahedra round curved faces (the housing 0.31 to 0.36).
- **Below 0.2:** look at where. The block's 0.045 sat at its 0.05 mm step: take the detail out (step 2). The octree mesher
  can leave elements of 0.01 (the lever with crossing holes): use tetrahedra there instead.

**FieldCraft today:** the octree mesher says nothing about its poor elements; #2109 makes it warn.

---

## Which parts mesh in hex?

**Rule.** Bricks come by themselves when a part has one direction its features all run along (an extrusion, a
revolution, a sweep). Holes or branches in a second direction, or a detail that turns around the one direction (a
countersink, a chamfered rim, a shoulder fillet on a solid shaft), send the whole part to tetrahedra. Partitioned
Mesh never mixes bricks and tetrahedra inside one body on its own: a part is all hex or all tets.

**Measured:** 20 common parts, each made in SolidCraft and taken through STEP, meshed by *Partitioned Mesh*, *Auto*,
quadratic, at about a twentieth of the part. FieldCraft develop 816c2382, and the same with our eight open meshing
PRs merged (1556 and 1557, 1563, 1984, 2092, 2109, 2150, 2219, 2226), and those with our 15-node wedge prototype on
top (fork branch `claude/wedge15`, no PR until a maintainer answers on #2265). The script is `hex_census` on our fork
branch `claude/hex-census`.

| Part | Develop | With our open PRs | And the wedge15 prototype | *Auto Hex*, all our prototypes (route · worst) | Worst scaled Jacobian | What stops the bricks |
|---|---|---|---|---|---|---|
| L bracket with a hole in each leg | tets | tets | tets | **hex**, 4 suggested cuts (pieces tied) · 0.57 | 0.35 (tet10) | holes in two directions (#1265) |
| L bracket with filleted corners | **hex** | **hex** | **hex** | **hex**, extruded · 0.68 | 0.68 | |
| Flange with hub and 6 bolt holes | **hex** | **hex** | **hex** | **hex**, extruded · 0.44 | 0.44 | |
| Flanged pipe end | **hex** | **hex** | **hex** | **hex**, extruded · 0.46 | 0.46 | |
| Stepped shaft | **hex** | **hex** | **hex** | **hex**, extruded · 0.71 | 0.71 | |
| Stepped shaft with a keyway | tets (91 s) | **hex** | **hex** | **hex**, extruded · 0.78 | 0.78 | fixed by PR 2092 |
| Stepped shaft with shoulder fillets | tets | tets | **hex** (87 % hex20, wedge15 and pyramid13 on the axis) | **hex**, revolved with wedge15 on the axis · 0.14 | 0.14 (on the axis) | order 2 needs a 15-node wedge at the axis (#2265); our prototype adds it |
| Shaft with a cross hole | tets | tets | tets | tets: a hole through a round bar | 0.36 (tet10) | a second direction (#1265) |
| Bearing housing (bore across, bolt holes down) | tets | tets | tets | **hex**, 2 suggested cuts, one mesh · 0.47 | 0.35 (tet10) | a second direction (#1265) |
| Housing with two ribs | **hex** | **hex** | **hex** | **hex**, extruded · 1.00 | 1.00 | |
| Ribbed plate with a boss | **hex** | **hex** | **hex** | **hex**, extruded · 0.64 | 0.64 | |
| Pipe tee | tets | tets | tets (**hex** by *Wall Hex Mesh*, below) | **hex**, through the wall · 0.39 | 0.35 (tet10); 0.39 (hex20 through the wall) | a branch (#1265) |
| Clevis | **hex** | **hex** | **hex** | **hex**, extruded · 0.64 | 0.64 | |
| Plate with countersunk and blind holes | tets | tets | tets | tets: the countersink cones | 0.34 (tet10) | the countersink cones (#2265) |
| Block with a filleted pocket | **hex** | **hex** | **hex** | **hex**, extruded · 0.53 | 0.53 | |
| Plate with a hole | **hex** | **hex** | **hex** | **hex**, extruded · 0.64 | 0.64 | |
| T bracket, holes in both directions | tets | tets | tets | **hex**, 6 suggested cuts (pieces tied) · 0.65 | 0.36 (tet10) | holes in two directions (#1265) |
| Lever with crossing holes | tets | tets | tets | **hex**, 2 suggested cuts, one mesh · 0.51 | 0.36 (tet10) | holes in two directions (#1265) |
| Spoked pulley | tets (1,256 s) | **hex** (0.8 s) | **hex** (0.8 s) | **hex**, extruded · 0.68 | 0.68 | fixed by PR 2092 |
| Angle with a gusset | **hex** | **hex** | **hex** | **hex**, extruded · 0.67 | 0.67 | |
| **All hex** | **10 of 20** | **12 of 20** | **13 of 20** | **18 of 20** | | |

**What this means for you:**
- **Most prismatic and turned parts are fine:** brackets with fillets, flanges, plain and keyed shafts, ribbed housings and
  plates, pockets and clevises all mesh in bricks with good quality (worst 0.44 to 1.00).
- **Six of the eight that fail have features in two directions.** Split them into pieces that each run one way
  (*Partition* by datum planes, step 4), or accept tetrahedra. Automatic splitting is #1265. Measured with planes
  picked by hand (worst scaled Jacobian, hex20 at the census size):

  | Part | Cuts that work | Worst | Pieces share nodes? | Covered automatically by |
  |---|---|---|---|---|
  | L bracket | 2: through the inside fillet's axis (x = 12, y = 12) | 0.46 | yes, with our count fix | PR 2074 (JSwetz, open; read from its text, not run) |
  | T bracket | 3: through both fillet axes and across the web (x = 24, 36, y = 9) | 0.61 | yes, with our count fix | PR 2074 (same) |
  | Bearing housing | 3: the top of the base and both sides of the block (z = 15, x = ±25) | 0.41 | yes, with our count fix | PR 2074 should (concave edges); our suggestion gives x = ±30, worst 0.47 |
  | Lever, holes across a plain bar | 2: either side of the cross hole (x = 54, 66) | 0.51 | yes, with our count fix | our suggestion (fork) |
  | Shaft with a cross hole | none: a slab of a round bar is curved across the hole | | | needs a block layout round the hole |
  | Pipe tee | none: the branch meets the run all round | | | a sweep through the wall: our *Wall Hex Mesh* prototype (below) |

  Without our count fix the pieces are only tied (glued by constraints), not one mesh: pieces swept different ways round
  their division counts on the cut apart. The fix and the suggestion step are on our fork branch
  `claude/suggested-cuts` (no PR): *Suggest Cuts* shows the planes as datum planes `Cut-1`, `Cut-2`, …, you move or
  delete them, *Accept Cuts* partitions by them, then *Partitioned Mesh*. The lever meshed that way bends within 0.5 to
  0.7 % of beam theory at a section between the holes, and its tip moves exactly as much as a fine tet10 mesh says
  (0.004 %).
- **The other two are blocked by one detail round their axis.** A filleted solid shaft revolves in bricks with linear
  elements (order 1, with PR 2150), with wedges and pyramids along the axis. In bending that is as good as quadratic
  tetrahedra here: tip deflection 100.7 % of the hand value (tet10 101.5 %); the surface stress next to the fixed end
  is 93 % (tet10 94 %), and it reaches 101 % at half the size. With our wedge15 prototype the same shaft meshes in
  quadratic bricks (hex20, with 15-node wedges on the axis): tip 101.5 %, surface stress 100.4 % at the coarse size.
  For countersinks, take the cone out before meshing if it doesn't matter for strength (step 2). #2265 asks for the
  general fix.
- **Read the message.** When a part falls back to tetrahedra, PR 2219 puts one plain sentence first, saying what stopped
  it and what to do. For example: "it revolves, but quadratic elements close on its axis into wedges, which have no
  15-node form yet; mesh it with linear elements (order 1): mostly bricks, with wedges and pyramids on the axis …".
  Before it, the message was a list of each method's reasons.

### One button: Auto Hex

**Rule.** You should not have to know which brick route fits. Our fork prototype *Auto Hex* (`mesh.hex.auto`, fork branch
`claude/hex-auto`, stacked on our open meshing PRs and the three prototypes; no PR) tries, for each body in turn: the
structured meshers (extrude, sweep, revolve with 15-node wedges on the axis, mapped), then suggested cuts that set cross
holes apart, then a sweep through a thin wall, and else tetrahedra. It says in one sentence which route it took, or for
tetrahedra why each route did not fit. On the 20 census parts it meshes 18 in bricks (13 structured, 4 by suggested
cuts, 1 through the wall); the table above has the route for each part. Two examples of what it says:

- Lever: "meshed in bricks: cut into 3 pieces by 2 suggested planes that set its cross holes apart, each piece swept,
  the pieces sharing their nodes".
- Shaft with a cross hole: "meshed in tetrahedra, as no brick route fits: no structured hex method fits this body: it has
  holes, branches or curved faces running in more than one direction; cutting planes: the hole along x runs through a
  round face along z: a slab of a round bar is curved across the hole and no plane makes it sweep (it needs a block
  layout round the hole); through the wall: it is not a wall of even thickness".

**Assemblies.** *Auto Hex* meshes all bodies in one structured run first, so touching bodies are joined as *Partitioned
Mesh* joins them (merged where their meshes match, tied where they don't). A body it then meshes on its own (by cuts or
through the wall) is tied again to every body it touches. The reply lists each tie. With *Touching bodies: Leave them
loose* (`"join": "none"`) nothing is tied, and every touching pair is named in the warnings with the ways to connect it
(*Tie*, *Find Contacts*, or *Partitioned Mesh*), so a loose part never goes unnoticed. Shared nodes across every
interface are PR 1441's work, not this prototype's.

**Checked against earlier results:**

| Job | What *Auto Hex* did | Away from the joints | Earlier result |
|---|---|---|---|
| Post on a base plate (job-post, from STEP) | plate and cap swept, post extruded, cap and post merged, plate and post tied | σzz 41.31 / 33.18 / 25.04 / 16.91 MPa at z = 50 / 100 / 150 / 200 mm; top 0.3150 mm | 41.25 / 33.17 / 25.04 / 16.91 MPa, 0.3153 mm (hand 41.30 / 33.17 / 25.04 / 16.91) |
| Welded lifting bracket (job-bracket), rebuilt in SolidCraft as plate + arm | both extruded, tied at the weld | tip 1.1746 mm (25 mm), 1.1776 mm (12.5 mm); top flange within 0.1 % of beam theory from 200 mm out, 0.9 % low at 100 mm | 1.174 / 1.177 mm (hex20 blocks) |

**Tied pieces inside one part.** On the L and T brackets the suggested cuts give pieces that are tied, not one mesh. On
the L bracket the stress along the foot's top face, across both tied cuts, is within 0.13 MPa (0.3 %) of a fine tet10
mesh: the ties do not disturb it. The cuts through the fillets' axes (JSwetz's PR 2074 makes those automatically) give
one mesh.

### Thin walls: pipes, elbows, tees and nozzles

**Rule.** A thin-walled part (a pipe, an elbow, a tee, a nozzle on a vessel, a thin housing) meshes in bricks through its
wall: quadrilaterals on the outer surface swept straight through the wall onto the inner surface, two layers or more
through the thickness. Partitioned Mesh cannot do it today (a tee is branched); our fork prototype *Wall Hex Mesh*
(`mesh.hex.wall`, fork branch `claude/wall-sweep`, no PR) does it in one step: it finds the two skins and the end faces
itself.

| | |
|---|---|
| <img src="https://raw.githubusercontent.com/Wookie1974/fieldcraft/ux-images/round31/pipe-tee-wall.png" width="360"> | <img src="https://raw.githubusercontent.com/Wookie1974/fieldcraft/ux-images/round31/pipe-tee-wall-cut.png" width="360"> |
| <img src="https://raw.githubusercontent.com/Wookie1974/fieldcraft/ux-images/round31/elbow-wall.png" width="360"> | <img src="https://raw.githubusercontent.com/Wookie1974/fieldcraft/ux-images/round31/nozzle-wall.png" width="360"> |

**Measured** (hex20, two layers through the wall, our SolidCraft parts opened as STEP):

| Part | Elements | Worst scaled Jacobian | Volume against the CAD | Stress check | Result |
|---|---|---|---|---|---|
| Quarter pipe, R 20 / 16, 10 MPa inside | 760 | 0.96 | +0.007 % | Lamé (thick cylinder) | displacement within 0.03 %, hoop stress within 0.1 to 0.8 % |
| 90° elbow, bend radius 60, tube 20 / 16 | 1,960 | 0.64 | +0.01 % | exact equilibrium of the tube's upper half | within 0.35 %; 0.08 % at half the size |
| Pipe tee, 20 / 16 | 3,314 | 0.39 | −0.09 % | (run too short for a far field) | |
| Tee with a long run (300) | 6,796 | 0.32 | −0.03 % | Lamé, 100 mm from the branch | hoop 2.3 %, hoop force 0.4 % |
| Nozzle R 15 / 12 on a vessel R 60 / 54 | 5,956 | 0.30 | −0.13 % | Lamé, 30 mm from the vessel's end | within 1 %, hoop force 0.01 % |

**What this means for you:** pipework and vessel nozzles mesh in quadratic bricks that give the textbook stresses away
from the junction. At the junction itself the inner corner (a tee's crotch) is cut by the elements' straight chords:
of the branch's pressure force, 0.42 % goes missing there at 4 mm (a quarter of the bore's radius), 0.16 % at 2.8 mm and
0.13 % at 2 mm, so it shrinks as you refine. *Wall Hex Mesh* warns when this happens, counting the element faces that cut
the corner: read the peak at the crotch with care, and halve the size there to check it. No published tee or nozzle test
has been checked yet. The candidate is ORNL-5021, a pressurised cylinder-to-cylinder model, but its report could not be
read from our build server.

**FieldCraft today:** the keyed shaft and the pulley need PR 2092. The pulley took 21 minutes on develop before it gave up.

---

## Shells or bricks for thin parts?

**Rule.** Take shells when the walls are thin (a wall at least ten times as wide as it is thick), of one thickness each,
and meet at clean T or L junctions: channels, box sections, hats, Z sections, ribbed panels, tubes, open boxes. Take
bricks (*Auto Hex*, or *Wall Hex Mesh* for pipes and nozzles) when the thickness changes inside a wall, when you need
the stress at a fillet, a weld toe or a junction, or when the shell route below stops.

**Measured:** 14 thin-walled parts, each made in SolidCraft and taken through STEP, then *Midsurface* (no settings),
*Surface Mesh* quad4 and one shell section per thickness *Midsurface* lists. FieldCraft develop 816c2382; our open
shell PRs on top change nothing here. The script is `shell_census` on our fork branch `claude/shell-census`.

| Part | Result | What happened |
|---|---|---|
| Sheet-metal angle with a bend | **one connected mesh**, 2 mm | a "slots" warning along the bend that turns out harmless (the mesh is one piece) |
| The same with a hole in each leg | stops: a quadrilateral turned over | fixed by our open PR 1563 |
| Channel | **one connected mesh**, 3 mm | |
| Box section | **one connected mesh**, 3 mm | |
| Hat section | **one connected mesh**, 2 mm | |
| Z section | **one connected mesh**, 3 mm | |
| Ribbed panel (plate 4, ribs 3) | **one connected mesh**, 4 and 3 mm | how stiff the rib foot is: our PR 2200 |
| Stiffened plate (plate 5, T stiffeners 4) | **wrong without a warning**: the 5 mm plate is left out | #2280; give *Max thickness* 5.5 and it is built; our fork branch `claude/midsurface-thick-wall` warns |
| Tank with flat ends and a nozzle | stops in *Midsurface* (SolidCraft's offset of the round wall) | not ours |
| Stepped plate (4 and 6 mm) | **two loose pieces**: the two thicknesses' midsurfaces are 1 mm apart at the step | a solve says a part is not connected; *Midsurface* is a maintainer's code, noted |
| Plate with six holes | stops: a quadrilateral turned over | fixed by our open PR 1563 |
| Tapered plate (3 to 5 mm) | **one connected mesh**, one section at the mean 4 mm | a warning says it is drafted; the thickness does not vary in the model |
| Round tube | **one connected mesh**, 3 mm | |
| Open box | **one connected mesh**, 3 mm | |

**Checked:** the channel as a 200 mm cantilever under 1 kN. On both faces, the shell stresses at mid-length are within
1 % of beam theory and of the same part in hex20 bricks: −15.69 against −15.51 MPa at the web's bottom face. Away from
the loaded end, the deflection is within 2 % of beam theory with shear (0.1232 against 0.1206 mm). Right at the loaded
end, the shell's tip moves 35 % more than the bricks' tip, because a force shared over the few nodes of a shell edge
bends the thin web locally. Put the load on a stiff part or a coupling, or read the deflection away from the end.

**What this means for you:**
- **Read the *Midsurface* reply's `uncovered` list** (or, with our fork, its warning). A wall left out vanishes from
  the model without an error.
- **A change of thickness inside one part** gives sheets that do not meet. Mesh such a part in bricks, or split it at
  the step and tie the pieces.
- **A tapered wall gets one mean thickness.** Use bricks if the taper matters.

## How big can my model be?

**Rule.** On a 32 GB machine, meshing and the picture are not the limit; the solve is. A chunky solid part solves
up to about **300,000 unknowns** (degrees of freedom: three per node) at the solver's default memory limit, and to
about **650,000** if you raise it. Meshing and the picture work at a million unknowns. Professional parts are
often bigger than that: model the region that matters, use symmetry (*Mirror*), or use shells for thin walls (step 4).

**Measured** on the build server: AMD EPYC 9655P, 12 cores available, 32 GB of memory, FieldCraft develop 816c2382,
built at full optimisation as the app is. Each size ran in its own process; "peak" is that process's highest memory.
Two parts: the L bracket (80 × 50 × 60 mm, 8 mm walls, a 6 mm fillet, two 10 mm holes) in tet10, and a plain
60 × 40 × 20 mm block in hex20, both fixed at the base under their own weight times ten.

| Part, element size | Unknowns | Elements | Meshing | Solve | Peak memory |
|---|---|---|---|---|---|
| bracket, 4 mm | 34,000 | 6,500 | 3.4 s | 0.5 s | 0.5 GB |
| bracket, 2.6 mm | 94,000 | 19,000 | 4.7 s | 2.3 s | 1.3 GB |
| bracket, 1.9 mm | 224,000 | 48,000 | 7.9 s | 8.3 s | 3.5 GB |
| bracket, 1.3 mm | 655,000 | 148,000 | 19.7 s | refused at the default limit; **52 s** with *Max factor entries* 1.2 billion | 13.7 GB |
| bracket, 1.05 mm | 1,229,000 | 283,000 | 36 s | not tried (an estimated 3 billion factor entries, more than 32 GB holds) | 0.4 GB to mesh |
| block, 2 mm | 82,000 | 6,000 | 0.6 s | 4.4 s | 2.1 GB |
| block, 1.24 mm | 321,000 | 24,600 | 2.5 s | refused at the default limit (needs 0.77 billion factor entries) | 2.6 GB |
| block, 0.83 mm | 1,053,000 | 83,000 | 8.5 s | refused (needs 4.1 billion entries, 33 GB) | 8.1 GB |

**What this means:**
- **Meshing grows with the size**, about 13 s per 100,000 tetrahedra on this machine. The first few seconds of a
  small mesh are fixed cost.
- **The picture keeps up.** After meshing, the mesh is drawn within 1 s even at 1.2 million unknowns, because only the
  outer surface is drawn (120,000 triangles at 1.2 million). Turning the view costs under 4 ms per step on the
  processor. A first results contour takes 0.4 s at 655,000 unknowns, and switching to another field 0.06 s.
- **A section cut** takes 0.3 s at 655,000 unknowns and 1 to 2 s at 1.2 million each time you move the plane.
  Before PR 2251, every mouse movement over a cut model cut the whole mesh again: 0.4 s per movement at 1.2 million,
  so the cursor lagged. PR 2251 cuts once per plane position (0.006 ms per movement).
- **The solve grows much faster than the model.** Two and a half times the unknowns took three to four times the time and memory (94,000 to 224,000). The
  solver factorises the stiffness matrix directly. Its memory limit (*Max factor entries*, under Advanced in the
  solve form) is 400 million by default, about 5 GB. A part that needs more is refused at once with the number it
  needs. Raise it only as far as half your memory: 13 bytes per entry is a fair estimate of the peak.
  Bricks need more than tetrahedra for the same unknowns: a block of hex20 is more tightly coupled.

**FieldCraft today:** larger models wait for the maintainers' plans: a cloud GPU solver (#411), better orderings for the
factor (#883) and an iterative solver option (#1724). Many bodies (assemblies) are slower in their own ways: see #2037.

---

**Pull requests named here:** #1656, #1914, #1933, #1936, #1949, #2009, #2017, #2040, #2050, #2092, #2109, #2148, #2150,
#2152, #2200, #2202, #2210, #2219, #2221, #2226, #2233, #2236, #2251, #2265. Some are from other contributors; all are open as of 30 December 2026.
