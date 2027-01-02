# Crane runway beam

> **In the official release v0.11.0:** ✔ works as written. Clicked through; the mass is read as a weight. [All pages](../release.md)

**Source:** "Eurocode verification of a runway beam subject to wheel loads, Part 2", *New Steel
Construction*, March 2015, pp. 26–27.

**Task.** A 406 × 178 × 60 beam spans 6 m. A hoist hangs from the lower flange on four wheels,
300 mm apart along the beam and 8.5 mm from the flange edges, 37.5 kN in all at midspan.

## Build it in the app

The simplest model of it: a line of beam elements, 30 minutes. [How to read the steps](../README.md#how-to-read-the-steps) comes first: it says how a form is finished. Lengths in mm, forces in N.

**By hand, before you start:** it sinks F L³ / (48 E I) = 3.78 mm, each end carries 18,750 N, and the stress in the middle is F L / (4 W) = 54 MPa.

1. Check the units: Tools tab, **More**, **Units**, Unit system **mm, t, s, N, MPa, °C**. A new model has them already
2. Mesh workspace, Mesh tab, **Add Node**, 3 times:
   - Label **1**; Position (0, 0, 0)
   - Label **2**; Position (3000, 0, 0)
   - Label **3**; Position (6000, 0, 0)
3. Mesh tab, **Straight Member**, 2 times:
   - Start node **1**; End node **2**; Divisions **10**; Element kind **Beam**
   - Start node **2**; End node **3**; Divisions **10**; Element kind **Beam**

   Nothing shows yet, or only a dot. Press the frame button in the bar under the view (or F) to see the beam

4. Geometry tab, **Set**, 4 times:
   - Name **beam**; **Elements**, **Ids**: 1-20
   - Name **left**; **Nodes**, **Ids**: 1
   - Name **right**; **Nodes**, **Ids**: 3
   - Name **hoist**; **Nodes**, **Ids**: 2

   Empty the *Ids* box each time (Ctrl+A) before you type. The form must say *20 elements* for the first and *1 node* for the others

5. Model workspace, Materials tab, **Material**, **Custom**: Name **Steel**; Elasticity: Type **Isotropic**; Young's modulus **210000**; Poisson's ratio **0.3**; Density **7.85e-09**
6. Materials tab, **Section**: Name **UB406**; Region **beam**; Material **Steel**; Kind: Type **Beam**; Profile: Type **I-beam**; Height **406.4**; Width **177.9**; Web **7.9**; Flange **12.8**; Orientation (0, 1, 0)
7. Loads & BCs tab, **Support**, 2 times. Look at *Set*: the form may open with another one. 0 means held, an empty box means free:

   | Name | Type | Set | U1 | U2 | U3 | UR1 | UR2 | UR3 |
   |---|---|---|---|---|---|---|---|---|
   | **pin** | **Displacement** | **left** | 0 | 0 | 0 | 0 | empty | empty |
   | **roller** | **Displacement** | **right** | empty | 0 | 0 | empty | empty | empty |

8. Loads & BCs tab, **Load**: Name **hoist**; Type **Force**; Set **hoist**; Force (0, 0, -37500)
9. Steps tab, **Step**: Name **Lift**; Procedure: Type **Static, linear**; Boundary conditions pin, roller; Loads hoist
10. Steps tab, **Solve**. It runs at once

**What to read.** Four numbers, each beside the hand calculation:

| | Where | By hand | FieldCraft |
|---|---|---|---|
| How far it sinks | *Results* panel, *Contours*: **Displacement magnitude**. The largest value stands in the legend | 3.78 mm | 4.000 mm |
| Force at each end | Results workspace, Evaluate tab, **Reactions**: Step **Lift**; Sets left, right; **Run** | 18,750 N | 18,750 N |
| Mass | as a weight, see below; later versions: Model workspace, Steps tab, *Run* menu, **Mass Properties** | 7,562 mm² × 6,000 mm × 7.85e-9 = 0.356 t | 0.3562 t |
| Stress in the middle | with our pull requests: Evaluate tab, **Beam Stress**. Today: by hand | 53.7 MPa | 53.71 MPa |

- The hand formula for the movement is bending only. The other 0.2 mm is shear.
- **The first picture says 0 MPa on today's version.** That is not the beam's stress: beams are left out of it, without a word. With our pull requests the first picture shows the movement.
- **The mass in the release v0.11.0.** It has no *Mass Properties*, so let the beam stand on its supports under its own weight, in a second step. Three more minutes, and a good habit for every model:
  1. Model workspace, Loads & BCs tab, **Load**: Name **weight**; Type **Gravity**; Acceleration (0, 0, -9810); Region **beam**. The form opens with *hoist* there: change it
  2. Steps tab, **Step**: Name **Weight**; Type **Static, linear**; tick pin, roller and weight. Nothing is ticked by itself in a second step
  3. **Solve**, click **Weight** in the *Browser* under *Results*, then **Reaction sums**: 1,747 N at each end, 3,494 N in all. Divided by 9,810 that is **0.3562 t**

**Why these numbers.**
- *Orientation (0, 1, 0)* points local axis 1 sideways, so the web stands up along Z. With
  (0, 0, 1) the beam lies on its side and sinks 17 times as far: look at the profile in the view
  after step 6.
- The pin also holds the turn about X (UR1). Without it the beam can roll, and the solve says that
  the model can move.

**Tried** on 30 December and 1 January by scripts that click, type and pick in the app's own window code, and by a reader who did not know the program.

## Against the source, with finer models

**Models.** Beam elements, here with the load at the two places of the wheels, which is why the beam sinks 3.98 and not 4.00 mm; shells (`shellbeam.py`); a quarter model in hex20 solids with root
fillets (`solid.py`). Each wheel presses on 17 × 17 mm.

| | Source | Beam | Shells | Solids |
|---|---|---|---|---|
| Deflection at midspan, mm | 3.7 | 3.98 | 3.91 | 3.92 |
| Stress along the beam under the wheel, underside, MPa | 184.7 | | 179.7 | 178.6 |
| The same at the flange edge, MPa | 177.0 | | 178.2 | 183.1 |
| Across the flange at the root, MPa | −108.6 | | −122 | −124 |
| Across the flange under the wheel, MPa | 31.4 | | 12 | 15 |

**Differences.**
- The source's 3.7 mm is bending only. Shear adds 0.2 mm (6 %).
- None of the models has the small root fillets, except the solids.
- The source adds the local stresses of EN 1993-6 Table 5.2 to the beam stress. That formula is for
  one pair of wheels. A solid model of one pair (`solid1.py`) gives local stresses of 129.5 MPa under
  the wheel (formula 131.8), 134 MPa at the edge (124.1) and −124 MPa at the root (−108.6). So the
  wheel spacing is not the reason: the formula is about 12 % low at the root, where shells and solids
  agree with each other within 2 %.
