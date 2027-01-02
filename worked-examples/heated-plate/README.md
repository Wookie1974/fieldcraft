# Plate heated along its middle

> **In the official release v0.11.0:** ✔ works as written. Clicked through, with the steps in bricks. The temperature as a formula needs a later version. [All pages](../release.md)

**Source:** R. R. Heldenfels and W. M. Roberts, *Experimental and Theoretical Determination of
Thermal Stresses in a Flat Plate*, NACA TN 2769, 1952.

**Task.** An aluminium plate 36 × 24 × 1/4 in, free all round, hot along the middle line and cold at
two edges, with a straight-line temperature between them: 150 °F difference. `heat.py` models a
quarter, in plane stress and in solids.

## Build it in the app

[How to read the steps](../README.md#how-to-read-the-steps). Works in every version, the official release v0.11.0 included.

A quarter of the plate in bricks, one layer thick. The program works out the temperature by itself from the hot and the cold edge, and then the stress. Lengths in inches, stresses in psi, temperatures in °F.

1. Tools tab, **More**, **Units**: Unit system **in, lbf·s²/in, s, lbf, psi, °F**
2. Mesh tab, Volume menu, **Mesh Block**: Body **Plate**; Element **hex20**; Corners (0, 0, 0), (18, 0, 0), (18, 12, 0), (0, 12, 0), (0, 0, 0.25), (18, 0, 0.25), (18, 12, 0.25), (0, 12, 0.25); Divisions (36, 24, 1); Face names: Face 1 (1-2-3-4) **under**; Face 3 (1-2-6-5) **middle**; Face 5 (3-4-8-7) **edge**; Face 6 (4-1-5-8) **left**
3. Geometry tab, **Set**, 5 times. The plate is thin, so turn it with the axis cross until the side lies flat before you click:
   - Name **plate**; press **Bodies**, click the plate
   - Name **left**; press **Faces**; press the ring opposite **X**, then click the long thin strip
   - Name **middle**; press the ring opposite **Y**, click the strip
   - Name **edge**; press the ball **Y**, click the strip
   - Name **under**; press the lowest ring, without a letter, and click the plate

   The form shows the name of the face you hit: *middle · on Plate*
4. Model workspace, Materials tab, **Material**, **Custom**: Name **Aluminium**; Elasticity: Type **Isotropic**; Young's modulus **10400000**; Poisson's ratio **0.3333**; **+ Add behaviour**, Thermal: Conductivity **15**; Expansion **1.27e-05** (the box stands one line below each word); Reference temperature **80** (later versions call it *Stress-free temperature*)
5. Materials tab, **Section**: Name **plate**; Region **plate**; Material **Aluminium**; Kind: Type **Solid**
6. Loads & BCs tab, **Support**, 5 times:
   - Name **sx**; Type **Symmetry**; Set **left**; Plane normal **X**
   - Name **sy**; Type **Symmetry**; Set **middle**; Plane normal **Y**
   - Name **sz**; Type **Symmetry**; Set **under**; Plane normal **Z**
   - Name **hot**; Type **Temperature**; Set **middle**; Temperature **230**
   - Name **cold**; Type **Temperature**; Set **edge**; Temperature **80**
7. Steps tab, **Step**: Name **Hot**; Procedure: Type **Coupled temperature–displacement**; all five supports ticked
8. Steps tab, **Solve**. It runs at once
9. Results workspace, Evaluate tab, **Probe**: Step **Hot**; Points (0, 0, 0), (18, 0, 0), (7.2, 1.5, 0)

**What to read.** The first point, the plate's centre, has −8,762 psi along X. The second, the middle
of the short edge, has 11,752 psi along Y. The third is a gauge point: −5,104 psi where the test
measured −5,000.

**Check it with [the eight rules](../trust/rules.md).**
- *Rule 3, a finer mesh:* repeat step 2 with Divisions (72, 48, 1). The centre goes to −8,790 psi, so it was good enough. The
  short edge goes from 11,752 to 11,908 psi and is still climbing. It ends near 12,140, 3 % above this mesh.
- *Rule 4, reactions:* zero, and that is right. Nothing pushes on the plate, it only wants to grow.
- *Rule 6, stress-free temperature:* clear *Reference temperature* in step 4 and solve again. No stress changes, but the plate now moves
  0.0350 in instead of 0.0240, because it is measured from 32 °F (0 °C) instead of 80 °F.
- *Rule 1:* hex20 is quadratic. With hex8 the centre reads −9,075 and the edge 11,019 psi.

**Why these numbers.** The symmetry planes stand for the other three quarters and the other half of the thickness. The
temperature is 230 °F on the middle line and 80 °F at the edge, 12 in away, and a straight line between: heat flows
that way through a plate that loses none at its faces. So the conductivity does not matter here, any number gives the same stress. 80 °F is also where the plate is free of stress.

### Later versions: the same with a temperature typed as a formula

In plane stress, with the temperature as a load. It gives −8,671, 11,865 and −5,104 psi; the two models differ by 1 %, because each reads the stress at a corner a little differently. **It does not work in the release v0.11.0.** On *develop* the form does not create the load, and a line has to be pasted.

<details><summary>The steps</summary>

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

**Step 7:** only our test version creates a temperature field in the form.
- On *develop* the button *Create* stays grey. Press Ctrl+K, paste this line and press Enter:
  `model.load.create {"name": "heat", "type": "temperature_field", "target": {"set": "plate"}, "expression": "80 + 150*(1 - y/12)", "length_unit": "in", "temperature_unit": "°F"}`
- In the release and the preview of 23 December it does not work at all.

</details>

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
