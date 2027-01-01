# Plate heated along its middle

**Source:** R. R. Heldenfels and W. M. Roberts, *Experimental and Theoretical Determination of
Thermal Stresses in a Flat Plate*, NACA TN 2769, 1952.

**Task.** An aluminium plate 36 × 24 × 1/4 in, free all round, hot along the middle line and cold at
two edges, with a straight-line temperature between them: 150 °F difference. `heat.py` models a
quarter, in plane stress and in solids.

## Build it in the app

[How to read the steps](../README.md#how-to-read-the-steps).

A quarter of the plate in plane stress. Lengths in inches, stresses in psi, temperatures in °F. In
step 3 click the face or the edge in the view instead of typing.

1. Tools tab, **More**, **Units**: Unit system **in, lbf·s²/in, s, lbf, psi, °F**
2. Mesh tab, Volume menu, **Mesh Block**: Body **Plate**; Element **quad8**; Corners (0, 0, 0), (18, 0, 0), (18, 12, 0), (0, 12, 0); Divisions (36, 24); Curved and named edges: corners 4 to 1 named left; corners 1 to 2 named bottom
3. Geometry tab, **Set**, 3 times:
   - Name **plate**; click the face
   - Name **left**; press **Edges**, click the edge at x = 0
   - Name **bottom**; press **Edges**, click the edge at y = 0
4. Model workspace, Materials tab, **Material**, **Custom**: Name **Aluminium**; Elasticity: Type **Isotropic**; Young's modulus **10400000**; Poisson's ratio **0.3333**; **+ Add behaviour**, Thermal: Expansion **1.27e-05**; Stress-free temperature **80**
5. Materials tab, **Section**: Name **plate**; Region **plate**; Material **Aluminium**; Kind: Type **Plane stress**; Thickness **0.25**
6. Loads & BCs tab, **Support**, 2 times:
   - Name **sx**; Type **Symmetry**; Set **left**; Plane normal **X**
   - Name **sy**; Type **Symmetry**; Set **bottom**; Plane normal **Y**
7. Loads & BCs tab, **Load**: Name **heat**; Type **Temperature field** (scroll the list); Set **plate**; T(x, y, z) **80 + 150*(1 - y/12)**; Length unit **in**; Temperature unit **°F**
8. Steps tab, **Step**: Name **Hot**; Procedure: Type **Static, linear**; Boundary conditions sx, sy; Loads heat
9. Steps tab, **Solve**. It runs at once
10. Results workspace, Evaluate tab, **Probe**: Step **Hot**; Points (0, 0, 0), (18, 0, 0), (7.2, 1.5, 0)

**What to read.** The first point, the plate's centre, has −8,671 psi along X. The second, the middle
of the short edge, has 11,865 psi along Y. The third is a gauge point: −5,104 psi where the test
measured −5,000.

**Check it with [the eight rules](../trust/rules.md).**
- *Rule 3, a finer mesh:* repeat step 2 with Divisions (72, 48). The centre stays at −8,672 psi, so it was good enough. The
  short edge goes from 11,865 to 12,003 psi and is still climbing by half as much each time. It ends near 12,140, 2 % above this mesh.
- *Rule 4, reactions:* zero, and that is right. Nothing pushes on the plate, it only wants to grow.
- *Rule 6, stress-free temperature:* clear the field in step 4 and solve again. No stress changes, but the plate now moves
  0.0350 in instead of 0.0240, because it is measured from 32 °F (0 °C) instead of 80 °F.
- *Rule 1:* quad8 is quadratic. With quad4 the centre reads −8,875 and the edge 11,215 psi.

**Why these numbers.** The two symmetry planes stand for the other three quarters. The expression is
230 °F on the middle line and 80 °F at the edge, 12 in away; 80 °F is also where the plate is free
of stress.

**If you get stuck in step 7.** [Which version do you have?](../README.md#which-version-do-you-have) Only our test version creates a temperature field in the form.
- On *develop* the button *Create* stays grey. Press Ctrl+K, paste this line and press Enter:
  `model.load.create {"name": "heat", "type": "temperature_field", "target": {"set": "plate"}, "expression": "80 + 150*(1 - y/12)", "length_unit": "in", "temperature_unit": "°F"}`
- In the download of 23 December it does not work at all.

## The comparison with the source

| Stress | Range measured, ksi | Scatter, test against FieldCraft | Scatter, test against the report's theory |
|---|---|---|---|
| Along the plate | −6.6 to 5.0 | 0.23 ksi | 0.34 ksi |
| Across the plate | −1.5 to 3.5 | 0.32 ksi | 0.36 ksi |
| Shear | −2.2 to 0.4 | 0.23 ksi | 0.20 ksi |

The scatter is the root mean square over the 12 gauge points; the measured values are read from the
report's figures to about 0.1 ksi. The largest single difference is 0.8 ksi. Solids and plane
stress agree within 0.3 %, and the stress at the centre does not change with the mesh. At the
middle of the short edge it still grows by 1 % from 1/2 in to 1/4 in elements.

**What it shows.** Nothing holds this plate, and it still carries nearly 9 ksi. An uneven
temperature is enough.
