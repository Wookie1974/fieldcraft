# Crane runway beam

**Source:** "Eurocode verification of a runway beam subject to wheel loads, Part 2", *New Steel
Construction*, March 2015, pp. 26–27.

**Task.** A 406 × 178 × 60 beam spans 6 m. A hoist hangs from the lower flange on four wheels,
300 mm apart along the beam and 8.5 mm from the flange edges, 37.5 kN in all at midspan.

**Models.** Beam elements; shells (`shellbeam.py`); a quarter model in hex20 solids with root
fillets (`solid.py`). Each wheel presses on 17 × 17 mm.

| | Source | Beam | Shells | Solids |
|---|---|---|---|---|
| Deflection at midspan, mm | 3.7 | 3.98 (no fillets) | 3.91 | 3.92 |
| Stress along the beam under the wheel, underside, MPa | 184.7 | | 179.7 | 178.6 |
| The same at the flange edge, MPa | 177.0 | | 178.2 | 183.1 |
| Across the flange at the root, MPa | −108.6 | | −122 | −124 |
| Across the flange under the wheel, MPa | 31.4 | | 12 | 15 |

**Differences.**
- The source's 3.7 mm is bending only. Shear adds 0.2 mm (6 %).
- The source adds the local stresses of EN 1993-6 Table 5.2 to the beam stress. That formula is for
  one pair of wheels. A solid model of one pair (`solid1.py`) gives local stresses of 129.5 MPa under
  the wheel (formula 131.8), 134 MPa at the edge (124.1) and −124 MPa at the root (−108.6). So the
  wheel spacing is not the reason: the formula is about 12 % low at the root, where shells and solids
  agree with each other within 2 %.

## Build it in the app

[How to read the steps](../README.md#how-to-read-the-steps).

The beam model only. Lengths in mm, forces in N.

1. Tools tab, File menu, **Units**: Unit system **mm, t, s, N, MPa, °C**. The app starts with it
2. Mesh workspace, Mesh tab, **Add Node**, 3 times:
   - Label **1**; Position (0, 0, 0)
   - Label **2**; Position (3000, 0, 0)
   - Label **3**; Position (6000, 0, 0)
3. Mesh tab, **Straight Member**, 2 times:
   - Start node **1**; End node **2**; Divisions **10**; Element kind **Beam**
   - Start node **2**; End node **3**; Divisions **10**; Element kind **Beam**

   Nothing shows yet, or only a dot. Press the frame button in the bar under the view (or F) to see the beam

4. Geometry tab, **Set**, 4 times:
   - Name **beam**; Elements, Ids: 1-20
   - Name **left**; Nodes, Ids: 1
   - Name **right**; Nodes, Ids: 3
   - Name **hoist**; Nodes, Ids: 2
5. Model workspace, Materials tab, **Material**, **Custom**: Name **Steel**; Elasticity: Type **Isotropic**; Young's modulus **210000**; Poisson's ratio **0.3**; Density **7.85e-09**
6. Materials tab, **Section**: Name **UB406**; Region **beam**; Material **Steel**; Kind: Type **Beam**; Profile: Type **I-beam**; Height **406.4**; Width **177.9**; Web **7.9**; Flange **12.8**; Orientation (0, 1, 0)
7. Loads & BCs tab, **Support**, 2 times:
   - Name **pin**; Type **Displacement**; Set **left**; Values (0, 0, 0, 0, empty, empty)
   - Name **roller**; Type **Displacement**; Set **right**; Values (empty, 0, 0, empty, empty, empty)
8. Loads & BCs tab, **Load**: Name **hoist**; Type **Force**; Set **hoist**; Force (0, 0, -37500)
9. Steps tab, **Step**: Name **Lift**; Procedure: Type **Static, linear**; Boundary conditions pin, roller; Loads hoist
10. Steps tab, **Solve**. It runs at once

**What to read.** In the *Results* panel set *Contours* to **Displacement magnitude**: the largest value, at node 2, is 4.000 mm. (A click on a beam shows no values; with solids and shells it does.)
The first picture says 0 MPa everywhere. That is not the beam's stress: beams are left out of it. Bending alone, F L³ / (48 E I), gives 3.78 mm for this
section without root fillets; the rest is shear.

**Tried** on 30 December in the app of that day, by a script that clicks, types and picks in the app's own window code: 4.000 mm.

**Why these numbers.**
- *Orientation (0, 1, 0)* points local axis 1 sideways, so the web stands up along Z. With
  (0, 0, 1) the beam lies on its side and sinks 17 times as far: look at the profile in the view
  after step 6.
- The pin also holds the rotation about X. Without it the beam can roll, and the solve says that
  the model can move.
