# Calculation report: machine cover of sheet metal, 1,000 × 1,600 mm

> **In the official release v0.11.0:** ✔ works as written. Made with it, the way through the app clicked through. [All pages](../release.md)

*Example report, written as for a client, in our [template](../report/README.md). The cover, its loads and its limits are ours. Everything was calculated with the official release, FieldCraft v0.11.0. AI-assisted. It shows a way of working; it does not replace a check by the engineer who signs.*

| | | | |
|---|---|---|---|
| Client, project | example | Report, revision | 1, draft |
| CAD files | [cover.step](cover.step) as drawn, [cover-better.step](cover-better.step) | Done | 2 January 2027 |
| Program | FieldCraft v0.11.0 | **Checked by, date** | **nobody yet** |

## 1. Result

**As drawn the cover is not fit: it swings at 24.9 Hz, and the motor beside it shakes at 25 Hz.** It also has a weak spot where its three stiffeners end 68 mm short of the folded edge. **With five stiffeners that reach to 4 mm from the edge it is fit.** Same sheet, same bolts, 1.6 kg more.

| | Requirement | As drawn | Better design | Limit | Use, better design | Worked out by |
|---|---|---|---|---|---|---|
| R1 | Lowest own frequency | **24.9 Hz** | 36.6 Hz | at least 30 Hz | 0.82 (as drawn **1.20**) | FieldCraft, two kinds of model |
| R2 | Wind 0.8 kN/m²: stress in sheet and stiffeners | 55 MPa in the stiffeners; **at their ends 104 to 184, rising with every finer mesh** | 61 MPa, in a fold near a bolt | 157 MPa | 0.39 | FieldCraft; stiffeners by hand too |
| R3 | Wind: movement | 2.4 mm | 1.0 mm | 5 mm | 0.20 | FieldCraft |
| R4 | A person leans on it, 1 kN: no lasting dent | as R2, **not settled** | 213 MPa | 235 MPa | 0.91 | FieldCraft; by hand 264, see 7 |
| R5 | The same: it must not touch the parts behind | 6.6 mm | 5.4 mm | 20 mm | 0.27 | FieldCraft |
| R6 | One bolt M8, sheet pulled over the washer, and pushed sideways | | 0.7 kN out, 4.4 kN sideways | 9.2 and 9.7 kN | 0.46 | forces FieldCraft × 1.5, strength by hand from memory |

*Use = value / limit; for R1 limit / value. Above 1.00 is not fit.*

![The first swing of the cover as drawn](first-swing.png)

*First swing as drawn: the sheet between two stiffeners moves out while its neighbour moves in. Blue stands still, red moves most; the size of the movement in the picture means nothing.*

![A person leans on the middle stiffener, better design](person-better.png)

*Better design, 1 kN on the middle stiffener. Blue 0 to red 200 MPa, moved 15 times too far. The red spots at the two nearest bolts are not results, see 6.*

## 2. Purpose and limits

A cover on the outside of a machine, in the open. It is taken off for service, so it hangs on six bolts.

| | Requirement | Limit | From |
|---|---|---|---|
| R1 | away from the motor, 1,500 rpm = 25 Hz | 20 % above: 30 Hz | assumed |
| R2 | wind pulls at it with 0.8 kN/m² | yield 235 MPa / 1.5 = 157 MPa | assumed pressure; 235 from memory, EN 10025-2 |
| R3 | looks and rattling | 5 mm, width / 200 | assumed |
| R4 | 1 kN on 200 × 200 mm, at the worst place | yield, 235 MPa | assumed |
| R5 | pipes behind it | 20 mm | assumed |

**The client has to confirm:** all five limits, the motor's speed and whether it always runs at it, and that the frame behind the bolts is stiff.

## 3. Geometry, and what was simplified

Front sheet 2 mm, all four edges folded back by 30 mm. Flat bars 30 × 3 mm welded upright on its back: three, 860 mm long, 530 apart; in the better design five, 988 mm long, 320 apart. Six holes Ø 9, 30 mm from the long edges, 40 mm beside a bar or between two.

| In the drawing | In the model | Why that is allowed |
|---|---|---|
| Folds with a radius | sharp folds | the stress there is low (61 MPa at most) |
| Corners of the folds welded | joined | |
| Bars welded with short welds | joined along their whole length | **not on the safe side for the welds; they are not checked** |
| Bolts with washers | the edge of each hole held, free to turn | with the turn held as well the frequency rises by 1 to 4 % |
| The frame behind the cover | left out | a person presses the cover against it; without it the cover bends more |

Mass of the model: 29.1 kg, by hand 29.1. Better design 30.7 kg.

## 4. Materials

| Material | Young's modulus | Poisson's ratio | Density | Yield | Strength | Source |
|---|---|---|---|---|---|---|
| S235 | 210,000 MPa | 0.3 | 7,850 kg/m³ | 235 MPa | 360 MPa | **from memory,** EN 10025-2 |

## 5. Supports and loads

| Name | Where | What | Stands for |
|---|---|---|---|
| bolts | edges of the six holes | no movement | M8 bolts in a stiff frame |
| wind | front sheet, 1.6 m² | 0.8 kN/m² outwards | wind that sucks. Inwards the frame helps |
| panel | 200 × 200 mm in the middle of the sheet between two bars | 1 kN inwards | a person leaning |
| rib | the same, on the middle bar | 1 kN inwards | the same |

| Load case | By hand | Reactions | Difference |
|---|---|---|---|
| wind | 1,280 N | 1,275.6 N in shells, 1,279.7 N in bricks | 0.3 %: the shell model is 2 mm smaller all round |
| person | 1,000 N | 1,000.0 N | 0 |

## 6. Mesh, and a second mesh

Two kinds of model, because each can hide something: **shells** (quad4) on the middle surface that FieldCraft makes from the STEP file, and **bricks** (hex20), which FieldCraft pulls through the sheet by itself.

| As drawn | Shells 20 mm | Shells 10 mm | Bricks 20 mm |
|---|---|---|---|
| Nodes | 6,339 | 24,321 | 75,061 |
| Lowest frequency | 25.1 Hz | 24.9 Hz | 24.9 Hz |
| Wind, movement | 2.33 mm | 2.39 mm | 2.39 mm |
| Wind, stress in the bars | 53 MPa | 55 MPa | 55 MPa |
| **Wind, stress in the sheet at the end of a bar** | **104 MPa** | **147 MPa** | **184 MPa** |

| Better design | Shells 20 mm | Shells 10 mm | Bricks 20 mm | Bricks 15 mm |
|---|---|---|---|---|
| Nodes | 6,643 | 25,191 | 87,447 | 128,539 |
| Lowest frequency | 38.1 Hz | 37.1 Hz | 37.1 Hz | 36.6 Hz |
| Wind, movement | 0.85 mm | 0.94 mm | 0.94 mm | 0.96 mm |
| Wind, stress in the sheet | 58 MPa | 51 MPa | 49 MPa | 45 MPa |
| Person on the sheet, stress in the nearest bar | 205 MPa | 197 MPa | 210 MPa | 213 MPa |

**Two places don't settle and are not used:**
- within 25 mm of a bolt. The hole's edge is held like rock there; the bolts are checked by hand, R6.
- as drawn, in the sheet where a bar ends. That one is real: the bar's bending has to jump into 2 mm of sheet. Such an end cracks first. The longer bars bring it next to the fold, and the value settles.

## 7. Check by hand

`hand.py`. A bar with its strip of sheet, 940 mm between the bolts, as a beam on two supports.

| | By hand | FieldCraft | Why not the same |
|---|---|---|---|
| Wind, stress in a bar, as drawn | 56 MPa | 55 MPa | |
| the same, better design | 36 MPa | 36 MPa | |
| A person on a bar, better design | 264 MPa | 208 MPa | the neighbours carry some; by hand one bar carries all |
| Lowest frequency, sheet between two bars, as drawn | between 23 (hinged) and 40 Hz (held) | 24.9 Hz | the thin bars hardly hold the sheet against turning |
| the same, better design | sheet 54 to 109 Hz, a bar 49 Hz | 36.6 Hz | the long edges swing with them, between bolts 530 mm apart. From the movement under wind, √(pressure / (mass × movement)) / 2π: 33 Hz at least |

**Without the calculation by hand one would think more bars are all it takes.** The last line shows that the next step would be more bolts.

## 8. Is the kind of calculation right?

- [x] Below yield, but for the two places in 6.
- [x] **Movement against the thickness: no, for a person on the sheet.** A linear step says 18.5 mm for the cover as drawn. That is nine times the sheet's thickness, and then a sheet carries like a net. With *Nonlinear geometry*, in bricks: **6.6 mm** (6.5 with a coarser mesh). Better design: 5.4 mm linear, 4.1 with large movements; we use the 5.4.
- [x] **The linear step also hides what the bolts get.** With large movements the sheet pulls them sideways with up to 5.2 kN as drawn and 3.0 kN in the better design, if they don't slip in their holes. The linear step says nearly nothing.
- [x] Shells: both sides read. In bricks both sides are in the picture anyway.
- [x] Joints: bars joined along their whole length, as welded.
- [x] Warnings of the program: *filled over 7,740 mm² of openings* is where the bars stand, and right. *A joint was not made*: we counted the nodes that sheet and bars share, 149 with 20 mm, and the bricks agree. So it is joined.
- [ ] Buckling of the sheet under its own frame: no pressing load here.

## 9. What this report does not cover

The welds of the bars and how long they have to be, fatigue from wind and shaking, the bolts themselves and their loosening, the frame, rust, rain tightness, a blow, lifting the cover off. **Somebody has to do the welds and the bolts** before it is built.

**Could this be signed?** After a second engineer has checked it, and the client has confirmed the limits: R1, R2, R3 and R5 of the better design, yes. R4 at 0.91 with a load nobody measured: as an estimate. R6, no: its strengths are from memory.

## 10. For the reviewer

`door.py quad4 20` (shells), `bricks.py 20` and `bricks.py 20 large panel`, `faces.py quad4 20` (both sides of the shells), `hand.py`, `picture.py`, with `PART=cover-better.step` for the better design. Shells take ten seconds, bricks two minutes, large movements four. `part.py` writes the part for SolidCraft. **Not looked up:** strengths of S235; the sheet at a bolt after EN 1993-1-3, washer × thickness × strength / 1.25, and after EN 1993-1-8.

---

# What we learned about the program

Not part of a client's report.

## The same in the app

Tried by clicks in the release's own window, from the STEP file to the first two results, perhaps 20 minutes by hand; nobody has timed it. [How to read the steps](../README.md#how-to-read-the-steps).

1. Geometry tab, **Open**: cover.step
2. Press Ctrl+K, type **Midsurface**, Enter. Click the cover if it is not chosen. The form says *8 walls, 2–3 mm* and *Not covered: nothing*. Press **Make 8 surfaces**
3. Mesh tab, **Global**: Element size **20**, **Set**
4. Mesh tab, **Quad**: **Quadrilaterals (quad4)**, **Run**. About 6,200 elements
5. Geometry tab, **Set**, 4 times. Hold Shift for the second and every further click:
   - Name **bolts**; **Edges**, the edge of each of the six holes. The form says *6 edges*
   - Name **front**; **Faces**, the big sheet
   - Name **bars**; **Faces**, the three bars
   - Name **thin**; **Faces**, the big sheet and the four folds. *5 faces*
6. Model workspace, Materials tab, **Material**: Name **S235**; Young's modulus **210000**; Poisson's ratio **0.3**; Density **7.85e-9**
7. Materials tab, **Section**, 2 times: **thin**, Region **thin**, Type **Shell**, Thickness **2**; **bars**, Region **bars**, Type **Shell**, Thickness **3**
8. Loads & BCs tab, **Support**: Name **bolts**; Type **Displacement**; Set **bolts**; U1, U2, U3 **0**
9. Loads & BCs tab, **Load**: Name **wind**; Type **Body force**; Region **front**; Force per volume (0, 0, -0.0004). That is 0.0008 N/mm² on 2 mm of sheet
10. Steps tab, **Step**: Name **Wind**; Type **Static, linear**. Then **Step** again: Name **Own**; Type **Frequency**; tick **bolts**
11. **Solve**. In *Wind* **Reaction sums** must say 1,276 N along Z

## Five things worth knowing

| | |
|---|---|
| **Look at *Not covered* in the Midsurface form.** With five bars FieldCraft takes the 2 mm sheets for the rule and leaves all five 3 mm bars out. The form lists them (*3 mm thick, more than the largest thickness*), the command line says nothing | open *Advanced* and set *Max thickness* 4. Then look at the mass. Known, [#2280](https://github.com/tangency-labs/fieldcraft/issues/2280) |
| **Bars that touch the fold are joined to the sheet at some places only.** The stress there went to 950 MPa. The program warns that joints were not made | leave 4 mm between bar and fold, as here, or use bricks. Known, [#2193](https://github.com/tangency-labs/fieldcraft/issues/2193) |
| A pressure on a shell picked by its face is refused | *Body force* = pressure / thickness |
| Shells with large movements are refused | bricks. Four minutes for this cover |
| The brick mesh is found in 24 seconds at 20 mm; at 30 mm it had not finished after nine minutes | take another size |
