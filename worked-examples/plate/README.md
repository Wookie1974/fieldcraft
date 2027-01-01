# Buckling of a stiffened plate

**Source:** P. Seide and M. Stein, *Compressive Buckling of Simply Supported Plates with
Longitudinal Stiffeners*, NACA TN 1825, 1949.

**Task.** A steel plate 2000 × 1000 × 10 mm, simply supported on all edges, with one 100 × 10 mm flat
along its middle, centred on the plate. Uniform compression along the stiffener. In the report's
terms a/d = 4, EI/(dD) = 18.2, A/(dt) = 0.2.

**Theory.** `p.py` solves the report's energy equations: k = 2.244, σ = 170.4 MPa, one half-wave with
the stiffener bending. It reproduces the curves of the report's Fig. 2(b) as closely as they can
be read (about 2 %).

| Model | σcr, MPa | Theory for the same cross-section, MPa |
|---|---|---|
| Shells, 50 mm | 177.3 | 169.9 |
| Shells, 25 mm | 171.6 | 169.9 |
| Shells, 12.5 mm | 170.0 | 169.9 |
| Solids, hex20, 33 mm | 173.1 | 173.2 (172.8 with shear) |

**Differences.** Where stiffener and plate cross, shells count the material twice, as the theory does;
solids count it once, which raises the stress by 1.6 %. The theory column allows for that, and for
the stiffener's shear (0.3 %) in the shell rows. Coarse shells are 4 % too stiff: refine until
the buckling stress settles.

FieldCraft does not take beams in buckling steps yet (#694) and says so, so the stiffener could
not be modelled as a beam.

## Build it in the app

[How to read the steps](../README.md#how-to-read-the-steps).

The plate and its stiffener as five blocks of solids that share their faces. Lengths in mm, stresses in MPa.

1. Tools tab, **More**, **Units**: Unit system **mm, t, s, N, MPa, °C**. The app starts with it
2. Mesh tab, Volume menu, **Mesh Block**, 5 times:
   - Body **Plate**; Element **hex20**; Corners (0, 0, -5), (2000, 0, -5), (2000, 495, -5), (0, 495, -5), (0, 0, 5), (2000, 0, 5), (2000, 495, 5), (0, 495, 5); Divisions (30, 8, 1); Face names: Face 6 (4-1-5-8) **x0**; Face 4 (2-3-7-6) **x1**; Curved and named edges: corners 1 to 4, named rim; corners 2 to 3, named rim; corners 1 to 2, named rim; Corner names: Corner 1 **A**; Corner 2 **B**
   - Body **Plate**; Element **hex20**; Corners (0, 495, -5), (2000, 495, -5), (2000, 505, -5), (0, 505, -5), (0, 495, 5), (2000, 495, 5), (2000, 505, 5), (0, 505, 5); Divisions (30, 1, 1); Face names: Face 6 (4-1-5-8) **x0**; Face 4 (2-3-7-6) **x1**; Curved and named edges: corners 1 to 4, named rim; corners 2 to 3, named rim
   - Body **Plate**; Element **hex20**; Corners (0, 505, -5), (2000, 505, -5), (2000, 1000, -5), (0, 1000, -5), (0, 505, 5), (2000, 505, 5), (2000, 1000, 5), (0, 1000, 5); Divisions (30, 8, 1); Face names: Face 6 (4-1-5-8) **x0**; Face 4 (2-3-7-6) **x1**; Curved and named edges: corners 1 to 4, named rim; corners 2 to 3, named rim; corners 3 to 4, named rim
   - Body **Plate**; Element **hex20**; Corners (0, 495, 5), (2000, 495, 5), (2000, 505, 5), (0, 505, 5), (0, 495, 50), (2000, 495, 50), (2000, 505, 50), (0, 505, 50); Divisions (30, 1, 2); Face names: Face 6 (4-1-5-8) **x0**; Face 4 (2-3-7-6) **x1**
   - Body **Plate**; Element **hex20**; Corners (0, 495, -50), (2000, 495, -50), (2000, 505, -50), (0, 505, -50), (0, 495, -5), (2000, 495, -5), (2000, 505, -5), (0, 505, -5); Divisions (30, 1, 2); Face names: Face 6 (4-1-5-8) **x0**; Face 4 (2-3-7-6) **x1**
3. Geometry tab, **Set**, 6 times:
   - Name **all**; press **Bodies**, click the body **Plate**
   - Name **x0**; press **Faces**, click the three faces at x = 0 (hold Shift for the second and the others)
   - Name **x1**; press **Faces**, click the three faces at x = 2000 (hold Shift for the second and the others)
   - Name **rim**; press **Edges**, click the lower edge all round the plate (hold Shift for the second and the others)
   - Name **A**; press **Vertices**, click the corner at (0, 0, -5)
   - Name **B**; press **Vertices**, click the corner at (2000, 0, -5)
4. Model workspace, Materials tab, **Material**, **Custom**: Name **Steel**; Elasticity: Type **Isotropic**; Young's modulus **210000**; Poisson's ratio **0.3**
5. Materials tab, **Section**: Name **plate**; Region **all**; Material **Steel**; Kind: Type **Solid**
6. Loads & BCs tab, **Support**, 3 times:
   - Name **rim**; Type **Displacement**; Set **rim**; U3 **0**; leave U1, U2, UR1, UR2, UR3 empty
   - Name **cornerA**; Type **Displacement**; Set **A**; U1, U2 **0**; leave U3, UR1, UR2, UR3 empty
   - Name **cornerB**; Type **Displacement**; Set **B**; U2 **0**; leave U1, U3, UR1, UR2, UR3 empty
7. Loads & BCs tab, **Load**, 2 times:
   - Name **push_x0**; Type **Pressure**; Region **x0**; Pressure **1**
   - Name **push_x1**; Type **Pressure**; Region **x1**; Pressure **1**
8. Steps tab, **Step**: Name **Buckling**; Procedure: Type **Buckling**; Modes **3**; Boundary conditions rim, cornerA, cornerB; Loads push_x0, push_x1
9. Steps tab, **Solve**. It runs at once

**What to read.** The results panel lists the modes. The first load factor is 173.5: the plate buckles at
173.5 MPa, where the theory for this cross-section has 173.2. Its shape is one half-wave with the
stiffener bending in the middle. The next two, 310 and 323, are far above.

**Why these numbers.** The pressure is 1 MPa, so the load factor is the stress itself. The five blocks
join because their divisions agree where they touch. The support holds only the lower edge line, so
the plate can turn there and can get thicker as it is pressed. Try holding the whole edge faces
instead: the plate then cannot thicken at its rim, and this mesh gives 166 MPa.

**If a warning says that loads and reactions differ:** the two pressures balance each other, so the
supports carry nothing and the ratio means nothing. With our pull requests the warning is gone.
