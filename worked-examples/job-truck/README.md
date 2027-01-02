# Job: a bracket that carries an equipment box on a truck

> **In the official release v0.11.0:** ✔ works as written. Same numbers. [All pages](../release.md)

*Example report, written as for a client. The bracket and the box are ours; the loads are from a public standard. FieldCraft develop 816c2382 (December 2026), without our open pull requests. AI-assisted.
It shows a way of working; it does not replace a check by the engineer who signs.*

## Result

**Make it 8 mm thick, not 5.** The 5 mm bracket is strong enough for every single load, but its life at the bolt holes cannot be shown.

| Check | Limit | 5 mm | 8 mm |
|---|---|---|---|
| One shock of 20 g with the weight, MPa | 276 (yield) | 148 | 79 |
| Truck vibration, three times its rms, with the weight, MPa | 276 | 59 | 24 |
| Life at the bolt holes, hours on the road test | 10 (10,000 miles) | **0.2 to 360** | 610 or more |
| Box swings up and down, three times its rms | free space, to be given | 1.4 mm | 0.4 mm |
| Mass of the bracket | | 0.56 kg | 0.88 kg |

**Why the life is so uncertain:** it follows the stress to the power of ten. Nobody knows the damping before a test, and between 1 % and 5 % the stress changes by a factor of 2.2. That is a factor of 2,000 in life.

**The client has to confirm:** the shock (20 g, 11 ms, a common value and ours here), the distance, and whether the box itself stands 1.9 g rms and a shock of up to 32 g. The 10,000 miles are our assumption too. The box feels more than the truck does.

**Not finished:** the bolts, the washers' edges in detail, and vibration in all three directions at once.

![The bracket under weight](bracket.png)

*Stress under the weight alone, blue 0 to red 7 MPa. The movement is drawn 100 times larger. The most loaded places are the bend and the wall just below the lower bolts.*

## The part and its loads

An angle of 6061-T6, 160 mm wide, wall leg 120 mm, shelf 150 mm, inner radius 10 mm. Four M6 bolts to the truck. The box weighs 4 kg, its centre is 70 mm above the shelf.

| What | Value | Source |
|---|---|---|
| Truck vibration, up and down | 0.015 g²/Hz from 5 to 40 Hz, falling to 0.00015 at 500 Hz: 1.08 g rms | [MIL-STD-810H](https://cvgstrategy.com/wp-content/uploads/2019/08/MIL-STD-810H-Method-514.8-Vibration.pdf), Table 514.8C-I |
| How long | 1 hour in each direction for 1,000 miles | the same, Method 514.8 |
| Fatigue of 6061-T6 | log N = 20.68 − 9.84 log(S (1 − R)^0.63), S in ksi | [MMPDS-04](https://files.engineering.com/files/49c1ee2a-17b1-4ab6-80ff-8e30dcd95171/Pages_from_04sect3.pdf), Figure 3.6.2.2.8, a mean curve |
| Damping | 3 % of critical, 1 and 5 % tried | our assumption |
| Bolt holes | stress three times that beside them | the textbook value for a small hole in a pulled plate, on the safe side in bending |

**Unchecked:** the yield stress of 276 MPa, from memory. The value a maker guarantees may be near 240; the shock is then at 0.62 instead of 0.54 ([list](../code-values.md)).

## Step 1: can the model be trusted?

| | By hand or another way | FieldCraft |
|---|---|---|
| Weight on the supports | 44.74 N | 44.74 N |
| Weight: stress inside the bend, mean over the width | 6.00 MPa (curved beam) | 6.01 MPa |
| First natural frequency | 24.2 to 25.6 Hz (bent beam; it leaves out that the round corner is shorter) | 27.1 Hz |
| Vibration table, rms | 1.08 / 0.76 / 0.21 g as printed in the standard | 1.08 / 0.76 / 0.21 g |
| Vibration: rms movement of a foot of the box | 0.1038 mm, from a sweep of 360 frequencies without using the modes | 0.1037 mm |
| Sudden load, one mode | 1.91 times the weight | 1.83; the first mode carries only 85 % of this movement |

**Mesh:** with 8 mm elements in two layers the frequencies are within 1 % and the stress away from the bolts within 2 % of the finer mesh (5 mm, three layers).
**The largest stress the program shows is not one of these:** it sits at the edge of a bolt's washer and grows with every finer mesh (6.2, 6.7, 8.3 MPa). We read the stress one thickness away and multiply it.

## Step 2: vibration

| Thickness | First frequencies | Stress, rms | Box moves, rms | Box feels, rms | Life at the holes: damping 1 / 3 / 5 % |
|---|---|---|---|---|---|
| 4 mm | 19, 38 Hz | 22.7 MPa | 0.74 mm | 1.9 g | 0.02 / 3 / 33 h |
| **5 mm** | 27, 53 Hz | 17.3 MPa | 0.45 mm | 1.9 g | 0.2 / 33 / 360 h |
| 6 mm | 36, 70 Hz | 14.0 MPa | 0.29 mm | 2.0 g | 1 / 200 / 2,200 h |
| **8 mm** | 55, 107 Hz | 7.2 MPa | 0.12 mm | 1.9 g | 610 / 100,000 / 1,000,000 h |

- **Stiffer does not mean calmer for the box.** It feels about the same in every version. Only movement and stress fall.
- **The other directions matter less:** 9.3 MPa along the truck and 1.6 across it, against 17.3 up and down.
- **Tests scatter by a factor of 3 around the curve,** and it is a mean curve. A margin of 60 (610 hours for 10) covers that. A margin of 3 does not.

## Step 3: one shock

A half sine of 20 g for 11 ms. The slower the bracket swings, the less it feels:

| Thickness | Box feels | Stress with the weight |
|---|---|---|
| 5 mm | 21 g | 148 MPa |
| 8 mm | 32 g | 79 MPa |

FieldCraft has no load that changes over time in a linear step. We solved a load that is there at once, and folded its answer with the pulse outside the program. The sum of 20 modes gives the same movement (0.670 and 0.669 mm).
The table uses the first mode by hand times the stress under weight, which is a little on the safe side.

## Results that look right but are not

`traps.py` runs them. On develop the program warns about none; our PR 2100 now warns about the first two and shows the input in g.

| | Stress shown | Right |
|---|---|---|
| The vibration table typed in without its unit. In millimetres 0.015 then means (mm/s²)²/Hz, not g²/Hz | **0.002 MPa** | 17.3 |
| The table starts at 40 Hz, above the bracket's first frequency of 27 | **3.8 MPa** | 17.3 |
| The box is forgotten; the bracket alone swings at 143 Hz | **1.1 MPa** | 17.3 |
| The box's centre is put on the shelf instead of 70 mm above it | 23.3 MPa | 17.3 |
| The box is a point without its own inertia | 18.2 MPa | 17.3 |

**What helps:** compare the input rms the program prints with the one in the standard (it is given in mm/s², so divide by 9,810), and the total mass with the scales.

Also: the number shown is the rms value. About six in ten peaks are higher, and three times the rms is the usual value for strength.

## What had to be done outside the program

| | On its way |
|---|---|
| How many g the box feels | PR 1748, from another contributor |
| Life under vibration | PR 2036, from another contributor |
| A shock, or any load that changes over time, in a linear step | asked for in #1309, the first version came without it; shock spectra are PR 1744, from another contributor |
| Reading the box's own movement in *Random Vibration*: its reference point is refused, "not in step" | no issue |

## Run it

`python3 job.py check sizes axes sweep shock`, then `traps.py` and `picture.py`. Set `FC` to the command line tool. All of it takes about five minutes.
