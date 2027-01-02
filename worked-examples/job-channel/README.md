# Job: a sheet-metal channel in shells, from a STEP file

> **In the official release v0.11.0:** ◐ works with a change. With triangles (`tri3`) as written. With quads at 4 mm the mesh fails at the holes, which PR 1563 cures. [All pages](../release.md)

*Example report, written as for a client. The part and the load are ours. FieldCraft develop 816c2382 (December
2026), and where it says so, the branch of our open PR 1563. AI-assisted. It shows a way of working; it does not
replace a check by the engineer who signs.*

This job is about getting from a thin-walled CAD solid to a good shell mesh: midsurface, quadrilaterals,
thicknesses, connections, and a result that agrees with a hand calculation and with a fine solid mesh of the
same part.

## Result

**The channel carries 500 N at its free end with 54 MPa at 150 mm from the plate and bends 0.85 mm.** Every number
agrees with the beam calculation within 2 %, and with a 1.1-million-unknown solid mesh within 1 %.

![Von Mises stress](channel.png)

*Von Mises stress on the quad shells, blue 0 to red 70 MPa, deflection drawn 40 times too large. The end cap is not in
the model (see step 5). The picture has no colour scale: Save Image draws none yet (PR 1675).*

## The part and the load

One solid in one STEP file, made in SolidCraft from [part.json](part.json):

- **Channel:** a U of 3 mm sheet, 60 mm wide and 40 mm high outside, 400 mm long, bent with a 3 mm inside radius.
  Three 12 mm lightening holes in each side, at mid-height.
- **End plate:** 100 × 80 × 5 mm, welded to the channel, four 9 mm bolt holes.
- **End cap:** 3 mm, closing the free end.

S235 steel. The end plate is held over its whole face. 500 N acts downwards at the free end.

**Not checked:** the welds, the bolts, buckling of the thin sides (the stress is low), fatigue.

## The route, step by step

| Step | Command (app label) | What happened |
|---|---|---|
| 1 | Open Design, Check Geometry at 4 mm | One body. Two sliver faces where the cap meets the bends. |
| 2 | Propose Midsurface | 9 walls: 7 clear (end plate 5 mm, three sides 3 mm, two bends, the cap 3 mm), 2 "to decide": the cap's corners over the bends. |
| 3 | Midsurface | Done, with two warnings. The end plate "was filled over 390 mm² of openings that do not go straight through (a boss or pocket stands there)": that is where the channel stands, and filling it is right (gap 5). "A joint with the round wall … was not made: … not joined yet": the bends do not reach the end plate or the cap. |
| 4 | Surface Mesh, quad4 | **On develop it fails at 4 and 5 mm** ("a quadrilateral shell element turned over"), at the plate's bolt holes and at a lightening hole. **At 3 mm it meshes, but covers three of the four bolt holes with flat quads, with no error** (gap 1). It works at 2 mm. With PR 1563 it works at 4, 3 and 2 mm with every hole open. |
| 5 | Section ×2 (3 and 5 mm), Fixed support on the plate, Force on the free end, Check Model, Solve | Check Model on develop: ready, no issues. **The solve: "the stiffness is singular at node 1181".** With our fork branch `claude/free-piece-check` (on PR 1656), Check Model says the model is not ready: "a piece of body `Bracket/Mid` (346 elements, elements 3499, …) shares no node with the rest of its mesh and nothing holds it, so … the stiffness is singular. Where it should meet the rest, its surfaces were not joined …: join them …, hold it, or leave that wall out (geometry.midsurface `walls`)", with *Show* selecting the cap. The cap is a separate piece: its midsurface spans only the inside of the U, 1.5 mm short of the sides, and nothing joins it (gap 2). Ties work between solids only, so it cannot be tied either (gap 3). **Workaround:** Midsurface again with the walls listed and the cap left out, and the force put on the channel's end. |
| 6 | Solve | Runs. The channel's sheets are joined to the end plate node for node. |

## The model and the hand check

A cantilever. The section is the U's mid-thickness line with the bends at 4.5 mm radius:
A = 390.4 mm², neutral axis 12.91 mm above the outside of the web, I = 63,409 mm⁴ ([hand.py](hand.py)). The shells are clamped at
the plate's mid-plane (2.5 mm behind its face), so the arm is 402.5 mm. Deflection by bending F a³ / (3EI) plus shear,
with the two straight sides as the shear area. Stress at the top edge σ = F (400 − x)(40 − 12.91) / I.

| | quad4, 4 mm | quad4, 3 mm | quad4, 2 mm | tri3, 4 mm | By hand |
|---|---|---|---|---|---|
| Built with | PR 1563 | PR 1563 | develop and PR 1563 alike | develop | |
| Unknowns | 48,498 | 74,394 | 121,830 (develop), 121,854 (PR 1563) | 41,904 | |
| Top edge stress near x = 150 mm | 53.91 MPa (x 148.4) | 53.96 MPa (x 148.4) | 53.51 MPa (x 150.0) | 51.58 MPa (x 148.4) | 53.73 / 53.73 / 53.40 MPa |
| The same near x = 250 mm | 32.72 MPa | 32.22 MPa | 32.41 MPa (x 250.6) | 31.26 MPa | 32.24 / 32.24 / 31.90 MPa |
| Free end moves | 0.846 mm | 0.842 mm | 0.850 mm | 0.842 mm | 0.829 mm |
| Support force, moment (*Reaction Sums*) | 500 N, 200,430 N mm | 500 N, 200,396 N mm | 500 N, 200,397 N mm | 500 N, 200,422 N mm | 500 N, 201,250 N mm |

- **Quadrilaterals** agree with the beam within 1.6 % in stress. The triangles (linear tri3) read 4 % low.
- **The deflection is 2 % above the beam** on every mesh. The hand value leaves out the six lightening holes, and the solid
  mesh shows the same 1.3 % to 2 % (below).
- **The moment** that *Reaction Sums* reports is 0.4 % below 500 N × 402.5 mm. **That readout is wrong, not the
  solve:** it leaves out the moments the held shell nodes carry themselves (their rotations are held). Added from the
  nodes' own reaction moments (−828 N mm on the tri3 mesh), the sum is 201,250 N mm, exactly the applied moment. With
  our PR 1956 (#1955), *Reaction Sums* itself gives 201,250 N mm on the tri3 mesh.

**The solid mesh, as a consistency check:** the same STEP file, Partitioned Mesh *Auto* at 2 mm. It falls back to
tetrahedra, because the end plate and holes fit no brick method: 210,445 tet10, **1,100,586 unknowns**, *Max factor entries*
raised to 1.2 billion, cap included and the force on its outer face. Top edge stress 54.01 MPa at x 150.0 (beam: 53.85 MPa
for the solid section, I = 64,128 mm⁴, load at 403 mm), 32.69 MPa at x 250.0 (32.56 MPa), the top edge at the end moves
0.824 mm (beam 0.814 mm). Shell and solid agree within 1 % once the shells' 2.5 mm longer arm is allowed for. The solid
took 1.1 million unknowns for what 48,000 shell unknowns did.

## The eight rules

Applied from [Before you trust a result](../trust/rules.md):

1. **Elements that bend:** quad4 shells, which bend through their thickness; tri3 reads low here (row above).
2. **Layers:** shells, none needed.
3. **Half the size:** 4, 3 and 2 mm quads agree within 1 % in stress and deflection.
4. **Reactions:** 500 N, equal to the load.
5. **Sharp corner:** where the channel meets the end plate. Not read.
6. **Reference temperature:** no temperatures.
7. **Shell faces:** the midsurface's faces carry their own thickness, 3 and 5 mm, typed into two sections by hand.
8. **Yield and movement:** 54 MPa, 0.85 mm on 400 mm. A linear step is enough.

## Where a user gets stuck, misled or needs a workaround

The most important first.

| | What happens | Covered by |
|---|---|---|
| 1 | **On develop the quad mesh covers bolt holes with flat elements and says nothing** (whole part at 3 mm). At 4 and 5 mm it fails, and a plain plate with four such holes fails at every size tried | our PR 1563 fixes all three (evidence posted there) |
| 2 | **The end cap's midsurface stops 1.5 mm short of the sides and is joined to nothing.** Check Model says the model is ready, and the solve then fails on a singular stiffness. The midsurface's own warnings ("not joined yet") and the mesh's "slots" warning name curves like `mid:F1:face:16&F1:face:8~10`, which a user cannot find | **At the source:** SolidCraft does not extend a sheet whose outline has arcs (solidcraft#38546, PR 38640) or join a flat wall to a quarter-round bend (filed as solidcraft#44676 with a small model). **In FieldCraft:** our fork branch `claude/free-piece-check`, on PR 1656, names the loose piece, shows it and keeps Check Model from saying "ready" |
| 3 | **Shells cannot be tied:** ties bond solid faces only, so the loose cap could not be fixed by a tie | #1722 (a shell edge to a solid face) |
| 4 | **The fine solid mesh is refused** at the solver's default memory limit (1.1 million unknowns) | #883, #411; the meshing guide's size section |
| 5 | **The end plate's midsurface warns of a "boss or pocket"** where the channel stands on it. The fill is right, and the words send a user looking for a feature that is not there | no issue |
| 6 | **Thicknesses are typed by hand.** The midsurface reply lists each face with its thickness, but the sections are made separately, one per thickness | no issue |
| 7 | **Reaction Sums leaves out the moments held shell nodes carry**: 0.4 % here, all of it on a clamped beam | #1955, our PR 1956 |
| 8 | **A force on a node set is shared equally** between the nodes | documented; no issue |
| 9 | **The report picture has no colour scale** | #935, PR 1675 |

**Silently wrong:** the covered bolt holes (1) and the reaction moment (7). Our open PRs 1563 and 1956 already fix both.

## Run it

`python3 hand.py` prints the hand calculation. `FC=target/ci/fieldcraft-cli python3 job.py 4 quad4` solves one shell mesh
(sizes 2, 3, 4; `tri3` or `quad4`). With develop's CLI, quad4 works at 2 mm only; with PR 1563's, at all three.
`python3 solid.py 2` solves the solid mesh (1.1 million unknowns, with *Max factor entries* raised). `picture.py` draws the picture. The STEP file is made from
`part.json` by SolidCraft.
