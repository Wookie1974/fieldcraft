# Panel with a hole, pulled to full yield and let go

> **In the official release v0.11.0:** ✔ works as written. Clicked through. [All pages](../release.md)

**Source:** G. E. Griffith, *Experimental Investigation of the Effects of Plastic Flow in a Tension
Panel With a Circular Hole*, NACA TN 1705, 1948. Theory: E. Z. Stowell, NACA TN 2073, 1950.

**Task.** Aluminium sheet 24 in wide and 0.089 in thick (0.0892 in the calculation) with a 4 in hole, pulled with up to
91,000 lbf. By then the whole section beside the hole has yielded. The strain is measured inside
the hole, over 1/2 in, at the point of highest stress.

## Build it in the app

[How to read the steps](../README.md#how-to-read-the-steps).

The limit load only. The model is half the width, half the length and half the thickness of the panel, in one layer of solids. Lengths in
inches, forces in lbf, stresses in psi.

**By hand first:** the net section times the yield stress, (24 − 4) × 0.0892 × 50,000 = 89,200 lbf.

1. Tools tab, **More**, **Units**: Unit system **in, lbf·s²/in, s, lbf, psi, °F**
2. Mesh tab, Volume menu, **Mesh Block**, 3 times, one column of this table for each:

   |  | block 1 | block 2 | block 3 |
   | --- | --- | --- | --- |
   | Body, Element | **Panel**, **hex20** | **Panel**, **hex20** | **Panel**, **hex20** |
   | Corner 1 | 2, 0, 0 | 1.2, 1.6, 0 | 0, 12, 0 |
   | Corner 2 | 12, 0, 0 | 12, 12, 0 | 12, 12, 0 |
   | Corner 3 | 12, 12, 0 | 0, 12, 0 | 12, 29, 0 |
   | Corner 4 | 1.2, 1.6, 0 | 0, 2, 0 | 0, 29, 0 |
   | Corner 5 | 2, 0, 0.0446 | 1.2, 1.6, 0.0446 | 0, 12, 0.0446 |
   | Corner 6 | 12, 0, 0.0446 | 12, 12, 0.0446 | 12, 12, 0.0446 |
   | Corner 7 | 12, 12, 0.0446 | 0, 12, 0.0446 | 12, 29, 0.0446 |
   | Corner 8 | 1.2, 1.6, 0.0446 | 0, 2, 0.0446 | 0, 29, 0.0446 |
   | Divisions | 10, 12, 1 | 10, 12, 1 | 12, 8, 1 |
   | Bias | 6, 1, 1 | 6, 1, 1 |  |
   | *Curved and named edges* | 4 to 1, arc about (0, 0, 0); 8 to 5, arc about (0, 0, 0.0446) | 4 to 1, arc about (0, 0, 0); 8 to 5, arc about (0, 0, 0.0446) |  |
   | *Face names* | Face 1 (1-2-3-4) **middle**; Face 3 (1-2-6-5) **y0** | Face 1 (1-2-3-4) **middle**; Face 5 (3-4-8-7) **x0** | Face 1 (1-2-3-4) **middle**; Face 6 (4-1-5-8) **x0**; Face 5 (3-4-8-7) **top** |

3. Geometry tab, **Set**, 5 times. Press F first, or the third block runs out of the picture. Each set needs one click; for the faces the form then says *1 face*:
   - Name **all**; press **Bodies**, click the body **Panel**
   - Name **x0**; press **Faces**, press the ring opposite **X**, click the thin face at x = 0
   - Name **y0**; press **Faces**, press the ring opposite **Y**, click the thin face at y = 0
   - Name **middle**; press **Faces**, press the lowest ring (opposite **Z**), click the large face
   - Name **top**; press **Faces**, press the ball **Y**, click the thin face at y = 29
4. Model workspace, Materials tab, **Material**, **Custom**: Name **Aluminium**; Elasticity: Type **Isotropic**; Young's modulus **10500000**; Poisson's ratio **0.3333**; **+ Add behaviour**, Plasticity: Type **Bilinear**; Yield stress **50000**
5. Materials tab, **Section**: Name **sheet**; Region **all**; Material **Aluminium**; Kind: Type **Solid**
6. Loads & BCs tab, **Support**, 4 times:
   - Name **sx**; Type **Displacement**; Set **x0**; U1 **0**; empty U2 and U3
   - Name **sy**; Type **Displacement**; Set **y0**; U2 **0**; empty U1 and U3
   - Name **sz**; Type **Displacement**; Set **middle**; U3 **0**; empty U1 and U2
   - Name **pull**; Type **Displacement**; Set **top**; U2 **0.4**; empty U1 and U3
7. Steps tab, **Step**: Name **Collapse**; Procedure: Type **Static, nonlinear**; Nonlinear geometry **off** (click the box, not the words); Initial increment **0.05**; Max increment **0.05**; Iterations per increment **30**; Boundary conditions sx, sy, sz, pull
8. Steps tab, **Solve**. It runs at once
9. Results workspace, Evaluate tab, **Reactions**: Step **Collapse**; Sets top

**What to read.** The force of the set *top* along Y is 22,355 lbf. The model has half the width and half the thickness, so the panel carries four times that, 89,420 lbf. (Half the length makes no difference to a force.)
By hand it is 89,200: 0.2 % apart. Drag *Increment* in the
results panel to see the yielding start at the hole and cross to the edge.

**Why these numbers.** The three supports at x = 0, y = 0 and z = 0 stand for the rest of the panel. The
top is moved, not pulled with a force, because past the limit load no force balances. The corner (1.2, 1.6)
lies on the circle of radius 2 exactly; a rounded corner at 45 degrees is refused.

**If you read 19,081 lbf** instead, *Nonlinear geometry* was left on, as the form has it. The panel then gets thinner as it stretches, and carries less than the formula.

**Do not be misled:** the contours show up to 55,000 psi although the material yields at 50,000. Stresses
are exact inside the elements; at the nodes they are extended outwards and can overshoot.

## The comparison with the source

**Collapse load.** `limit.py` gives the sheet a yield stress and no hardening. The strips beside the
hole can then carry the net section times the yield stress, 89,200 lbf, and no less.

| Elements around the quarter hole | Reduced integration | Full integration |
|---|---|---|
| 12 | 0.882 | 1.000 |
| 24 | 1.001 | 1.002 |
| 48 | 1.001 | 1.001 |

Load reached over 89,200 lbf. The one bad value is a coarse mesh of reduced elements, one layer
thick, which can fold without strain (hourglass). **At collapse, check with full integration or a
second mesh.**

**With the real material.** `hole.py` uses the report's average tension curve and each panel's own
thickness; strains in thousandths.

| Load, kips | Test | FieldCraft | Stowell's theory, wide sheet | Left after letting go: test | FieldCraft |
|---|---|---|---|---|---|
| 40 | 5.9 | 5.8 | 5.7 | | |
| 50 | 8.6 | 8.1 | 8.0 | | |
| 57 | 11.5 | 10.3 | 10.1 | | |
| 64 | 14.8 | 13.0 | 12.8 | 5.0 | 4.0 |
| 73 | 19.3 | 17.2 | 17.2 | 8.2 to 8.7 | 6.9 |
| 82 | 24.6 | 22.3 | 22.6 | 12.4 to 13.1 | 10.7 |
| 91 | 37.3 | 34.6 | 29.1 | 24.2 to 26.1 | 21.4 |

**Differences.** Once the hole yields, FieldCraft is 6 to 12 % below the test. It agrees with
Stowell's independent theory within about 2 % up to 82 kips, and Stowell already noted that the theory's
strains are somewhat below the measured ones. The material explains part of it: with the weakest
and the strongest of the report's coupons FieldCraft gives 26.8 to 40.9 at 91 kips, but at 64 kips
even the weakest gives only 12.9. The rest is not explained by the report.

**What it shows.** Near full yield 1 % more load is several per cent more strain, so give the strain
with a range, not as one number.

**Plane stress.** FieldCraft develop refuses plane stress elements that yield, so this example uses
one layer of solids. Branch `claude/plane-stress-nonlinear` (issue #2066) adds them. On the same
mesh they give the same strains as the solids (34.8 against 34.7 at 91 kips) in about a tenth of
the time, and a collapse load within 0.5 % of the net section's with 24 elements around. In the
scripts, `q='CPS8'` selects them.
