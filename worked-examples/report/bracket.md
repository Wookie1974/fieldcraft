# Calculation report: welded lifting bracket

> **In the official release v0.11.0:** ✔ works as written. Made with it. [All pages](../release.md)

*Example, the [template](template.md) filled in with [a job we already had](../job-bracket/README.md). There every number has its derivation. Calculated with the official release, FieldCraft v0.11.0. AI-assisted; not checked by a second engineer.*

| | | | |
|---|---|---|---|
| Client, project | example | Report, revision | 1, draft |
| Drawing | sizes in section 3 | Done | 2 January 2027 |
| Program | FieldCraft v0.11.0 | **Checked by, date** | **nobody yet** |

## 1. Result

**Not fit for 2,000,000 lifts as drawn.** The fillet welds of the upper flange crack from the root after about 180,000. Strength and stiffness are fine. **Weld the upper flange with full penetration, and make the lower flange's fillet welds 6 mm instead of 5.** The change was worked out by hand, not modelled.

| | Requirement | Load case | Value | Limit | Use | Worked out by |
|---|---|---|---|---|---|---|
| R1 | Stress in the arm | LC2 | 205 MPa | 355 MPa | 0.58 | by hand; FieldCraft 180 to 205 along the flange |
| R2 | Flange welds, 5 mm | LC2 | 423 MPa | 418 to 436 MPa | **0.97 to 1.01** | by hand, flange force by FieldCraft within 1 % |
| R3 | Arm tips over sideways | LC2 | factor 25.6 | | 0.61 | FieldCraft |
| R4 | Deflection at the hook | Service | 1.18 mm | 2.0 mm | 0.59 | both |
| **R5** | **2,000,000 lifts, weld root** | Fatigue | **59.4 MPa** | **26.7 MPa** | **2.23** | by hand |

![LC2](../job-bracket/lc2.png)

*LC2, von Mises stress, blue 0 to red 250 MPa, moved 60 times too far.*

## 2. Purpose and limits

A hoist hangs on the arm's end. The report has to show that the bracket carries it, once and two million times.

| | Limit | From |
|---|---|---|
| R1 | yield 355 MPa, factor 1.0 on the steel, loads × 1.5 and × 1.35 | EN 1993-1-1, from memory |
| R2 | strength 490 or 470 MPa, 0.9, factor 1.25 | EN 1993-1-8, read in open sources that quote it |
| R4 | length / 500 | assumed |
| R5 | category 36, factor 1.35 | EN 1993-1-9, read in open sources that quote it |

**The client has to confirm:** the loads, the deflection limit, and "safe life, high consequence".

## 3. Geometry, and what was simplified

Arm 1,000 mm long, 300 mm deep, flanges 150 × 15, web 10. Back plate 200 × 400 × 20, end plate 10 mm.

| In the drawing | In the model | Why that is allowed |
|---|---|---|
| Fillet welds 5 mm, with a gap at the root | arm and plate are one piece | the force in the flange is right. **The weld itself is not in the model,** so it is done by hand |
| Bolts and column | the back of the plate held rigidly | not checked here |
| Hook and eye | the load spread over the end plate | not checked here |

Mass: own weight in *Service* 584 N, so 59.6 kg for the arm; by hand 59.5.

## 4. Materials

| Material | Young's modulus | Poisson's ratio | Density | Yield | Strength | Source |
|---|---|---|---|---|---|---|
| S355 | 210,000 MPa | 0.3 | 7,850 kg/m³ | 355 MPa | 490 MPa | from memory; no certificate |

## 5. Supports and loads

Back of the plate held. Hoist 60 kN down, in LC2 also 6 kN sideways, own weight.

| Load case | By hand | Reactions | Difference |
|---|---|---|---|
| LC1: 60 kN × 1.5 + weight × 1.35 | 90,788 N up | 90,788 N | 0 |
| LC2: the same, and 6 kN × 1.5 sideways | 90,788 and 9,000 N | 90,788 and 9,000 N | 0 |
| Fatigue: 30 kN on and off | 30,000 N | 30,000 N | 0 |

## 6. Mesh, and a second and third one

Bricks hex20, one through each wall, half as large over the first 100 mm.

| | 50 mm | 25 mm | 12.5 mm |
|---|---|---|---|
| Unknowns | 7,002 | 29,208 | 106,182 |
| Deflection, Service | 1.168 mm | 1.174 mm | 1.177 mm |
| Flange stress, LC1, 100 mm from the plate | 112.3 MPa | 112.3 MPa | 112.1 MPa |
| Flange force beside the weld, LC2 | 3,054 N/mm | 3,013 N/mm | 2,974 N/mm |
| **Largest stress anywhere, LC2** | 221 MPa | 253 MPa | 297 MPa |

**The last row doesn't settle and is not used:** it is read in the sharp corner between arm and plate.

## 7. Check by hand

| | By hand | FieldCraft | Difference |
|---|---|---|---|
| Deflection, Service | 1.161 mm | 1.177 mm | 1.4 %: the plate gives a little |
| Flange stress, LC1, 300 mm from the plate | 87.9 MPa | 87.9 MPa | 0 |
| Flange force beside the weld, LC2 | 2,988 N/mm | 2,974 N/mm | 0.5 % |

## 8. Is the kind of calculation right?

- [x] Below yield: 297 MPa at most on these meshes, even in the corner
- [x] Movement small: 1.2 mm on 1,000
- [x] Pressed flange: first buckling factor 25.6
- [ ] Shaking: not asked for
- [x] Joints: glued in the model, welded in reality. What a weld can't do that solid steel can is R2 and R5
- [x] The program gave no warnings. **It gave no hint of R5 either**

## 9. What this report does not cover

Bolts, bending of the back plate, the column, the hook and its eye, rust, a blow. The improved welds have to be drawn and checked again.

## 10. For the reviewer

`job.py 50 25 12.5` and `hand.py` in [job-bracket](../job-bracket/README.md), two minutes. **Not looked up in the standards themselves:** everything in 2 and 4; [what hangs on each](../code-values.md).
