# Calculation report: motor bracket, milled from aluminium

> **In the official release v0.11.0:** ✔ works as written. Made with it, by commands; not clicked through in the app. [All pages](../release.md)

*Example report, written as for a client, in our [template](../report/README.md). The bracket, its loads and its limits are ours. Everything was calculated with the official release, FieldCraft v0.11.0. AI-assisted. It shows a way of working; it does not replace a check by the engineer who signs.*

| | | | |
|---|---|---|---|
| Client, project | example | Report, revision | 1, draft |
| CAD files | [bracket.step](bracket.step) as drawn, [better.step](better.step) | Done | 2 January 2027 |
| Program | FieldCraft v0.11.0 | **Checked by, date** | **nobody yet** |

## 1. Result

**As drawn the bracket is not fit.** It swings at 44 to 49 Hz, and its motor turns at 50. Its wall would also crack at the foot: the stress there goes up and down by 94 MPa, and 55 are allowed.

**With a wall of 20 mm instead of 12, and a 6 mm rounding all round its foot, it is fit, but only just.** 0.36 kg more.

| | Requirement | As drawn | Better design | Limit | Use, better design | Worked out by |
|---|---|---|---|---|---|---|
| R1 | Lowest own frequency | **44 to 49 Hz** | 73 to 99 Hz | at least 60 Hz | 0.83 (as drawn **1.35**) | FieldCraft and by hand |
| R2 | 1,000,000 changes of direction: stress swing in the foot's rounding | **94 MPa** | 52 MPa | 55.5 MPa | 0.93 (**1.70**) | FieldCraft, by hand between 64 and 111; limit from a published curve |
| R3 | The same at the lower edge of the motor's seat | **110 MPa** | 55 MPa | 55.5 MPa | 0.99 (**1.98**) | FieldCraft |
| R4 | Highest stress, away from the bolts | 140 MPa in the rounding; **at its sharp ends 228 to 318, rising with a finer mesh** | 99 MPa | 161 MPa | 0.62 | FieldCraft |
| R5 | The shaft's end moves | 1.5 mm | 0.6 mm | 1 mm | 0.61 (**1.49**) | FieldCraft |
| R6 | Bolts M8, sideways, held by friction | | 1.6 of 1.7 kN | | 0.94 | by hand, strengths from memory |

*Use = value / limit; for R1 limit / value. Above 1.00 is not fit.*

**To gain room in R3:** leave out the 1 mm step round the motor's seat. Elsewhere, outside the rounding, the swing is at most 39 MPa. That change was not calculated as a part of its own.

![The first swing as drawn](first-swing.png)

*The first swing as drawn: the wall nods, with the motor on it. Blue stands still, red moves most; the size of the movement means nothing. "MOTOR" is the motor's centre of gravity.*

![Stress swing as drawn](swing-stress.png)

*As drawn: the stress swing when the drive changes direction. Blue 0 to red 100 MPa, moved 20 times too far.*

## 2. Purpose and limits

A gear motor of 12 kg hangs on an upright wall. The bearing of its output shaft sits in the wall, and a belt pulls at the shaft. The helical gear pushes the shaft along, one way or the other, depending on the direction of turning. The drive changes direction all day.

| | Requirement | Limit | From |
|---|---|---|---|
| R1 | away from 3,000 rpm = 50 Hz | 20 % above: 60 Hz | assumed |
| R2, R3 | 1,000,000 changes of direction | 55.5 MPa, half of the whole range | **looked up:** [G. T. Yahr, Oak Ridge National Laboratory, *Fatigue design curves for 6061-T6 aluminum*](https://digital.library.unt.edu/ark:/67531/metadc1385799/), table 1. A safety of 2 on stress and 20 on life is already in it |
| R4 | no lasting bend | yield 241 MPa / 1.5 = 161 MPa | yield from the same report; 1.5 assumed |
| R5 | the belt runs true | 1 mm | assumed |
| R6 | no slip | friction 0.15, tightened to 16 kN | from memory |

**The client has to confirm:** all limits, the loads below, how often the drive turns round, and the weight and centre of gravity of the motor.

## 3. Geometry, and what was simplified

Base plate 160 × 130 × 16 mm. Wall 130 mm wide, 180 high, 12 mm thick; shaft 120 mm above the floor. Bearing seat Ø 55 × 13. The motor's flange sits on a raised ring, 1 mm, Ø 110. Rounding between wall and base 4 mm, along the front only. In the better design 6 mm on three sides, and 1 mm at the foot of the raised ring. Four holes Ø 9 with seats for the bolt heads, Ø 18.

| In the drawing | In the model | Why that is allowed |
|---|---|---|
| Bearing and shaft | left out, their forces put on the bearing's seat | |
| The motor | one point with its mass and inertia, its flange stiff | a real flange gives way a little, so the frequency is lower; how much was not worked out |
| Four threaded holes for the motor | left out | **not on the safe side; to be checked with the motor's drawing** |
| Bolts | the four seats held | see 5: two ways, which enclose the truth |

Mass of the model: 1.59 kg, by hand 1.59. Better design 1.95 kg.

## 4. Materials

| Material | Young's modulus | Poisson's ratio | Density | Yield | Strength | Source |
|---|---|---|---|---|---|---|
| 6061-T6 | 68,950 MPa | 0.33 | 2,700 kg/m³ | 241 MPa | 290 MPa | report above, but Poisson's ratio and density **from memory** |

## 5. Supports and loads

| Name | Where | What | Stands for |
|---|---|---|---|
| bolts | seats of the four bolt heads | no movement | the foot touches nothing else: **softest case** |
| floor | the whole underside as well | no movement up or down | the foot is glued to a stiff floor: **stiffest case** |
| belt | bearing seat | 3,000 N sideways, *Bearing load* | belt |
| thrust | shoulder behind the bearing | 2,000 N along the shaft, both ways | helical gear |
| torque | motor | 45 N m about the shaft, both ways | |
| weight | everything | 12 kg + bracket | |

**Forward** is belt + thrust + torque + weight, **reverse** the same with thrust and torque turned round. The *stress swing* is half the difference.

| Load | By hand | Reactions | Difference |
|---|---|---|---|
| belt | 3,000 N | 3,000.0 N | 0 |
| thrust, with its moment about the floor | 2,000 N, 240 N m | 2,000.0 N, 240.0 N m | 0 |
| weight | 133.3 N | 133.3 N | 0 |

## 6. Mesh, and a second mesh

tet10, from the STEP file. Held by the bolts only.

| | As drawn, 10 mm, rounding 2 mm | 6.5 mm, rounding 1 mm | Better, 10 and 3 mm | Better, 8 and 1.5 mm |
|---|---|---|---|---|
| Nodes | 68,116 | 123,373 | 106,877 | 154,479 |
| Lowest frequency | 44.3 Hz | 44.3 Hz | 72.7 Hz | 72.6 Hz |
| Swing in the rounding | 93 MPa | 94 MPa | 49 MPa | 52 MPa |
| Swing at the edge of the seat | 112 MPa | 110 MPa | 53 MPa | 55 MPa |
| **Sharp corner at the end of the rounding** | **228 MPa** | **318 MPa** | none | none |
| One run, most of it meshing | 2.5 minutes | 7.5 minutes, 11 GB | 2.5 minutes | 4 minutes, 12 GB |

With the floor held too: 49.0 and 98.7 Hz; swing in the rounding 91 and 43 MPa, at the seat 109 and 49.

**Two places don't settle and are not used:**
- the bolt seats, which are held like rock.
- as drawn, the two ends of the rounding, where the sides of the wall meet the base at a sharp corner. **That one is real, and a crack would start there.** So the better design has the rounding all round.

## 7. Check by hand

`hand.py`, written before the first model, but for one line (see below).

| | By hand | FieldCraft | Why not the same |
|---|---|---|---|
| Bending in the wall from the thrust, 12 mm above the base | 59.0 MPa | 60.9 MPa | more at the outside, less in the middle |
| the same, better design | 21.2 MPa | 21.7 MPa | |
| Swing in the rounding, as drawn | 77 to 83 MPa, **then 64 to 111** | 94 to 95 MPa | see below |
| the same, better design | 23 to 41 MPa | 35 to 45 MPa in the middle | the bolts sit 5 mm beside the rounding, and the base bends at them |
| Lowest frequency, as drawn | 44 to 54 Hz | 44.3 and 49.0 Hz | |
| the same, better design | 80 to 113 Hz | 72.6 and 98.7 Hz | the base bends between the bolts too |

**Our first value for the rounding was too low.** From memory we took a factor of 1.2 to 1.3, which is for a *straight* bar that gets thicker. Here the force turns a corner. A bar bent round that corner (Winkler's formula) has 1.73. The truth lies between, at 1.5. We added this line after the model had said 95.

**Life as drawn:** 94 MPa lies at about 25,000 changes on the curve, and 110 MPa at 14,000, both with the safety in them. That is days, not years.

**May the largest stress be used for the life?** In the [course](../course/README.md#session-8-one-whole-job-and-what-you-may-sign) it may not: there it sat in a sharp corner. **Here it may,** because the rounding is in the model and the value stays within 6 % on a finer mesh.

**Bolts.** Sideways each takes 3,000 and 2,000 N together, 0.9 kN, and 0.7 kN because the belt pulls beside their middle: 1.6 kN. Friction holds 0.15 × (16 − 4.5) = 1.7 kN. The 4.5 kN of pull are the worst bolt of the softest model; if the foot were stiff, it would be 1.3 kN. A washer under each head is needed on aluminium.

## 8. Is the kind of calculation right?

- [x] Below yield, but for the two places in 6.
- [x] Movement small: 1.5 mm at a height of 180.
- [x] Own frequencies known.
- [x] Steady stress beside the swing: 12 to 18 MPa. By Gerber's rule, which the report uses, it takes less than 1 % off the limit.
- [x] Warnings of the program: none that matters. *Load is not active in any step* comes while the steps are still being made.
- [ ] Joints: the foot is between "touches nothing" and "glued". With 16 kN in each bolt it stays pressed on round the bolts. Not calculated with contact.
- [ ] **The shake itself.** R1 keeps the bracket away from 50 Hz. What the motor still does at 50 Hz, and while it runs up, depends on its imbalance, which nobody has told us.

## 9. What this report does not cover

The motor's screws and their threads, the bearing's fit, the bolts' tightening, heat from the motor, the scratches of milling (the published curve is from test bars; ask for a smooth rounding), knocks, rust beside steel. **Somebody has to do the screws of the motor** before it is built.

**Could this be signed?** After a second engineer has checked it and the client has confirmed loads and limits:

| | |
|---|---|
| **Yes** | R1, R4 and R5 of the better design. That the bracket as drawn is **not** fit |
| **As an estimate** | R2 and R3. 0.93 and 0.99 leave no room, and the thrust of the gear was never measured. A safety of 2 is in the limit, no more |
| **No** | R6, from memory. The motor's screws, not calculated |

## 10. For the reviewer

`hand.py`; `job.py bracket.step 10 2` (four to five minutes, it meshes twice); `job.py bracket.step 10 2 floor`; `job.py better.step 10 3` with `CURV=40`; the finer meshes `6.5 1` and `8 1.5` with `MFE=9e8` and 12 GB, the last with `CURV=30`; `picture.py`. `part.py` writes the part for SolidCraft. Set `FC` to the command line tool.

---

# What we learned about the program

Not part of a client's report.

| | |
|---|---|
| **Small steps cost the most.** Seats only 1 mm deep give 74,000 nodes at 8 mm, and nearly as many at 10 mm. Rounding off a 1 mm step makes it 168,000 | leave such steps out of the model, or set *Curvature angle* to 40 |
| **Too fine a mesh is refused, in plain words.** At 5 mm the solver needs twice its limit | raise *Max factor entries*, if the computer has the memory; 6.5 mm took 11 GB |
| A motor flange that gives way (*Distributing* coupling) is refused on this mesh: *couplings tie too many nodes together* | *Kinematic*, a stiff flange. Then the frequency is a little too high |
| *Bearing load* does what it says: 3,000 N arrive, and no moment too many | |
| A material's name may not begin with a digit, so *6061-T6* is refused | *Al6061-T6* |
| Forward, reverse and the swing between them have to be added up by a script | in the app: one step with thrust and torque only shows the swing by itself |

**In the app:** the same commands have forms, and we have not clicked this job through. The order is that of the [cover](../job-cover/README.md#the-same-in-the-app), with *Tetrahedra* instead of *Midsurface*, and *Reference point*, *Coupling* and *Point mass* for the motor.
