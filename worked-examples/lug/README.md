# Pin in a hole, with contact

> **In the official release v0.11.0:** ✔ works as written. Clicked through; all 24 cases give the same numbers. [All pages](../release.md)

**Source:** J. H. Crews, C. S. Hong, I. S. Raju, *Stress-Concentration Factors for Finite Orthotropic
Laminates With a Pin-Loaded Hole*, NASA TP-1862, 1981.

**Task.** A plate pulled against a steel pin that fits its hole exactly, without friction. The number
wanted is the largest stress along the edge of the hole over the bearing stress (load / diameter /
thickness), for a steel-like material and five carbon laminates and four plate widths.
`lug.py` builds half of it in plane stress with 120 elements around the half hole, `all.py` runs
all 24 cases.

## Build it in the app

[How to read the steps](../README.md#how-to-read-the-steps).

One case: the steel-like plate, five hole diameters wide. Half of it, in plane stress, 1 mm thick, with
a hole of 1 mm. Lengths in mm, stresses in MPa. Ten blocks; the last four are the pin.

1. Tools tab, **More**, **Units**: Unit system **mm, t, s, N, MPa, °C**. The app starts with it
2. Mesh tab, Volume menu, **Mesh Block**, 10 times:
   - Body **Plate**; Element **quad4**; Corners (0.5, 0, 0), (2.5, 0, 0), (2.5, 2.5, 0), (0.3, 0.4, 0); Divisions (20, 30); Bias (12, 1); Curved and named edges: corners 4 to 1, arc about (0, 0, 0), named hole; corners 1 to 2, named mid
   - Body **Plate**; Element **quad4**; Corners (0.3, 0.4, 0), (2.5, 2.5, 0), (0, 2.5, 0), (0, 0.5, 0); Divisions (20, 30); Bias (12, 1); Curved and named edges: corners 4 to 1, arc about (0, 0, 0), named hole
   - Body **Plate**; Element **quad4**; Corners (0, 0.5, 0), (0, 2.5, 0), (-2.5, 2.5, 0), (-0.3, 0.4, 0); Divisions (20, 30); Bias (12, 1); Curved and named edges: corners 4 to 1, arc about (0, 0, 0), named hole
   - Body **Plate**; Element **quad4**; Corners (-0.3, 0.4, 0), (-2.5, 2.5, 0), (-2.5, 0, 0), (-0.5, 0, 0); Divisions (20, 30); Bias (12, 1); Curved and named edges: corners 4 to 1, arc about (0, 0, 0), named hole; corners 3 to 4, named mid
   - Body **Plate**; Element **quad4**; Corners (2.5, 0, 0), (10, 0, 0), (10, 2.5, 0), (2.5, 2.5, 0); Divisions (15, 30); Curved and named edges: corners 1 to 2, named mid
   - Body **Plate**; Element **quad4**; Corners (-10, 0, 0), (-2.5, 0, 0), (-2.5, 2.5, 0), (-10, 2.5, 0); Divisions (15, 30); Curved and named edges: corners 1 to 2, named mid; corners 4 to 1, named end
   - Body **Pin**; Element **quad4**; Corners (0.12, 0, 0), (0.5, 0, 0), (0.3, 0.4, 0), (0.072, 0.096, 0); Divisions (15, 30); Curved and named edges: corners 2 to 3, arc about (0, 0, 0), named rim; corners 4 to 1, arc about (0, 0, 0), named core; corners 1 to 2, named mid; Merge distance **0**
   - Body **Pin**; Element **quad4**; Corners (0.072, 0.096, 0), (0.3, 0.4, 0), (0, 0.5, 0), (0, 0.12, 0); Divisions (15, 30); Curved and named edges: corners 2 to 3, arc about (0, 0, 0), named rim; corners 4 to 1, arc about (0, 0, 0), named core; Merge distance **0**
   - Body **Pin**; Element **quad4**; Corners (0, 0.12, 0), (0, 0.5, 0), (-0.3, 0.4, 0), (-0.072, 0.096, 0); Divisions (15, 30); Curved and named edges: corners 2 to 3, arc about (0, 0, 0), named rim; corners 4 to 1, arc about (0, 0, 0), named core; Merge distance **0**
   - Body **Pin**; Element **quad4**; Corners (-0.072, 0.096, 0), (-0.3, 0.4, 0), (-0.5, 0, 0), (-0.12, 0, 0); Divisions (15, 30); Curved and named edges: corners 2 to 3, arc about (0, 0, 0), named rim; corners 4 to 1, arc about (0, 0, 0), named core; corners 3 to 4, named mid; Merge distance **0**
3. Geometry tab, **Set**, 2 times:
   - Name **plate**; press **Bodies**, click the body **Plate**
   - Name **pin**; press **Bodies**, click the body **Pin**
4. Mesh workspace, Mesh tab, Edit menu, **Merge Nodes**: Set **pin**
5. Geometry tab, **Set**, 5 times:
   - Name **hole**; press **Edges**, click the hole, on the plate
   - Name **rim**: the four outer arcs of the pin. They cannot be clicked, see *Picking hole and rim* below
   - Name **core**; press **Edges**, click the inner edge of the pin
   - Name **end**; press **Edges**, click the edge at x = -10
   - Name **line**; press **Edges**, click the line y = 0 on the plate, then with Shift on the pin. The form has to list both
6. Model workspace, Materials tab, **Material**, **Custom**, 2 times:
   - Name **Plate**; Elasticity: Type **Isotropic**; Young's modulus **57890**; Poisson's ratio **0.31**
   - Name **Steel**; Elasticity: Type **Isotropic**; Young's modulus **210000**; Poisson's ratio **0.3**
7. Materials tab, **Section**, 2 times:
   - Name **plate**; Region **plate**; Material **Plate**; Kind: Type **Plane stress**; Thickness **1**; Formulation: Incompatible modes **on**
   - Name **pin**; Region **pin**; Material **Steel**; Kind: Type **Plane stress**; Thickness **1**; Formulation: Incompatible modes **on**
8. Interactions tab, Contact group, **Pair**: Name **fit**; Main surface **rim**; Secondary surface **hole**
9. Loads & BCs tab, **Support**, 3 times:
   - Name **half**; Type **Displacement**; Set **line**; U2 **0**; empty U1 and U3
   - Name **axle**; Type **Displacement**; Set **core**; U1, U2 **0**; empty U3
   - Name **pull**; Type **Displacement**; Set **end**; U1 **-0.01**; empty U2 and U3
10. Steps tab, **Step**: Name **Pull**; Procedure: Type **Static, nonlinear**; Nonlinear geometry **off**; Initial increment **1**; Iterations per increment **60**; Boundary conditions half, axle, pull
11. Steps tab, **Solve**. It runs at once
12. Results workspace, Evaluate tab, **Reactions**: Step **Pull**; Sets end
13. Results workspace, Evaluate tab, **Probe**: Step **Pull**; Set **hole**

**What to read.** The reaction of the set *end* along X is -91.62 N, so the whole plate is pulled with
183.2 N, and the bearing stress is 183.2 / (1 x 1) = 183.2 MPa. In the probe of the hole the largest
principal stress is 224.5 MPa. Their ratio is 1.225; NASA has 1.22.

**Why incompatible modes.** Four-node elements are too stiff when they bend, unless this option is on.
Here the elements are small and the plate is mostly pulled, so it changes little: without it the ratio is
1.235. In a beam of the same elements it can be a third or more of the deflection. Turn it on for every
section with quad4 or hex8 elements; it costs almost nothing. (`lug.py` and the table above ran without it.)

**Why these numbers.** The pin's blocks have merge distance 0, or they would grow together with the
plate where they touch. Step 4 then joins the four parts of the pin to each other. The corners
(0.3, 0.4) lie on the circle of radius 0.5 exactly; rounded ones are refused. The solve needs
more than the usual 16 iterations, so the step allows 60.

**Picking hole and rim:** they lie on top of each other, and a click always finds the hole. So the rim has to be typed: press Ctrl+K and paste
`model.set.create {"name": "rim", "geometry": [{"body": "Pin", "edge": "rim"}]}`

**If all stresses are 0,** the set *rim* is the hole's edge as well. The contact is then between the hole and itself, the plate slides off the pin, and the program says nothing.

## The comparison with the source

| Material | FieldCraft over NASA, four widths |
|---|---|
| Isotropic | +0.3 to +3.1 % |
| 0° | −0.5 to +4.8 % |
| 0/90° | 0.0 to +3.3 % |
| 0/±45° | +1.4 to +4.2 % |
| ±45° | about +9 % |
| 90° | +11.7 to +13.1 % |

**The last two rows.** There the largest stress lies under the pin, where contact and stress meet.
`lekh.py` checks it without elements: it takes FieldCraft's contact pressure and works out the
stress with the exact theory of a hole in a wide plate (S. G. Lekhnitskii, *Anisotropic Plates*,
1968). It first reproduces the known factors of an open hole. Plate 20 diameters wide:

| Material | FieldCraft | Exact theory with the same pressure |
|---|---|---|
| Isotropic | 0.975 | 0.975 |
| 90° | 2.238 | 2.303 |
| ±45° | 1.668 | 1.743 |
| 0° | 2.268 | 2.163 (2.074 against FieldCraft's 2.097 at 40 diameters) |

So under the pin the true value is a little above FieldCraft's, and NASA's is further below. NASA's
model is coarse there and joins pin and plate by single springs; FieldCraft's value no longer
changes from 120 to 360 elements for 90°. The 0° plate spreads its load so slowly that 20
diameters are not wide yet.

**Bug found.** With 300 or more elements the ±45° case stopped with "the residual grows" although it
was nearly solved. Issue #2064, fixed by pull request #2065.
