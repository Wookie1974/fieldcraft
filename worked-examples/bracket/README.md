# Bolted bracket with an off-centre load

> **In the official release v0.11.0:** ✔ works as written. Clicked through. [All pages](../release.md)

**Source:** G. D. Brandt, "Rapid determination of ultimate strength of eccentrically loaded bolt
groups", *AISC Engineering Journal*, 2nd quarter 1982, Example 2 (elastic part).

**Task.** Six equal bolts in two columns 6 in apart and rows 3 in apart. A load with components
0.6 P to the right and 0.8 P down acts 20 in to the right of and 5 in above the group's centre. How
much does each bolt carry?

## Build it in the app

[How to read the steps](../README.md#how-to-read-the-steps).

The rigid plate on springs, the case of the hand calculation. P is 1000 N, so forces read directly
as shares of P in thousandths. Lengths in mm (1 in = 25.4 mm).

1. Tools tab, **More**, **Units**: Unit system **mm, t, s, N, MPa, °C**. The app starts with it
2. Mesh workspace, Mesh tab, **Add Node**, 7 times:
   - Label **1**; Position (-76.2, -76.2, 0)
   - Label **2**; Position (-76.2, 0, 0)
   - Label **3**; Position (-76.2, 76.2, 0)
   - Label **4**; Position (76.2, -76.2, 0)
   - Label **5**; Position (76.2, 0, 0)
   - Label **6**; Position (76.2, 76.2, 0)
   - Label **7**; Position (508, 127, 0)
3. Mesh tab, **Straight Member**, 6 times:
   - Start node **1**; End node **7**; Divisions **1**; Element kind **Beam**
   - Start node **2**; End node **7**; Divisions **1**; Element kind **Beam**
   - Start node **3**; End node **7**; Divisions **1**; Element kind **Beam**
   - Start node **4**; End node **7**; Divisions **1**; Element kind **Beam**
   - Start node **5**; End node **7**; Divisions **1**; Element kind **Beam**
   - Start node **6**; End node **7**; Divisions **1**; Element kind **Beam**

   With the pointer over the view press F to see all of it

4. Geometry tab, **Set**, 3 times:
   - Name **arms**; **Elements**, **Ids**: 1-6
   - Name **bolts**; **Nodes**, **Ids**: 1-6
   - Name **hook**; **Nodes**, **Ids**: 7

   Empty the *Ids* box each time (Ctrl+A) before you type, and read the number of nodes or elements in the form before you press *Create*

5. Model workspace, Materials tab, **Material**, **Custom**: Name **Rigid**; Elasticity: Type **Isotropic**; Young's modulus **2e+13**; Poisson's ratio **0.3**
6. Materials tab, **Section**: Name **arms**; Region **arms**; Material **Rigid**; Kind: Type **Beam**; Profile: Type **Rectangle**; Width **100**; Height **100**; Orientation (0, 0, 1)
7. Interactions tab, **Spring**, 2 times:
   - Name **kx**; Type **Spring**; First end **Set**, **bolts**; Direction **DOF**, **1**; Stiffness **200000**
   - Name **ky**; Type **Spring**; First end **Set**, **bolts**; Direction **DOF**, **2**; Stiffness **200000**
8. Loads & BCs tab, **Support**: Name **plane**; Type **Displacement**; Set **bolts**; U3, UR1, UR2 **0**; empty U1 and U2
9. Loads & BCs tab, **Load**: Name **P**; Type **Force**; Set **hook**; Force (600, -800, 0)
10. Steps tab, **Step**: Name **Pull**; Procedure: Type **Static, linear**. Support and load are ticked already; leave them
11. Steps tab, **Solve**. The window changes to *Results*. The first picture says 0 MPa: that is the beams being left out, not a result
12. Results workspace, Evaluate tab, **Probe**: Step **Pull**; Set **bolts**; **Run**. Fold the *Results* panel with the arrow at its right end to see the table

**What to read.** Each bolt's force is its displacement times the spring stiffness: √(u_x² + u_y²) ×
200000 N/mm. Node 6 moves by 0.005305 mm, so its bolt carries 1061 N, 1.061 P as in the paper. The
table's columns can be too narrow to read the movements; the *Export* tab writes them in full as a CSV file.

**Check it with [the eight rules](../trust/rules.md).**
- *Rule 4, reactions:* **Reactions** shows 0 N, although 1000 N pull on the hook. Nothing is wrong with your model: the
  bracket stands on springs, and their forces are missing from the reactions today. Add them up yourself:
  200000 N/mm times the movements of the six nodes gives −600.0 N along X and +800.0 N along Y, the load with its sign turned.
- *Rule 7* does not apply: there are no shells. *Rules 1 to 3* do not either: a beam element bends exactly, however few there are.
- *Rule 8:* the largest movement is 0.02 mm, so a linear step is enough. The bolts' stress is not
  in this model. Work it out from their forces.

**Why these numbers.**
- The six arms stand for the rigid plate, so their material is 100 times stiffer than any real one.
  FieldCraft warns that the modulus is not plausible. Here that is intended.
- All springs are equal, so their stiffness does not change the shares.
- U3, UR1 and UR2 are held so that the plate stays in its plane. The springs hold the rest.

## The comparison with the source

| Bolt (x, y in) | Paper, elastic | Rigid plate on springs | 1 in shell plate, springs 55 kN/mm | the same, 500 kN/mm | Solids, bolts 3 in long | Solids, 1.5 in |
|---|---|---|---|---|---|---|
| (−3, −3) | 0.731 | 0.731 | 0.725 | 0.681 | 0.688 | 0.684 |
| (−3, 0) | 0.510 | 0.510 | 0.504 | 0.464 | 0.479 | 0.471 |
| (−3, 3) | 0.888 | 0.888 | 0.881 | 0.828 | 0.844 | 0.834 |
| (3, −3) | 0.934 | 0.934 | 0.941 | 1.005 | 0.905 | 0.963 |
| (3, 0) | 0.773 | 0.773 | 0.766 | 0.714 | 0.740 | 0.724 |
| (3, 3) | 1.061 | 1.061 | 1.073 | 1.173 | 1.038 | 1.117 |

Forces are shares of P.

**Differences.** The elastic method assumes a rigid plate. Under that assumption FieldCraft gives the
paper's numbers. A real plate stretches, and the stiffer the bolts are against it, the more the
corner bolts nearest the load take: about 10 % more than the hand calculation in the worst bolt. In the
solid model the bolts also resist twisting at their fixed ends, which takes a few per cent off all
six. The moment about the group's centre balances to eleven digits.

`b.py` has the rigid and the solid model, `sh.py` the shell one.
