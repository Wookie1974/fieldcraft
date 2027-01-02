# Portal frame, 30 m span

> **In the official release v0.11.0:** ✔ works as written. Clicked through. [All pages](../release.md)

**Source:** *Steel Buildings in Europe, Single-Storey Steel Buildings, Part 4: Detailed Design of
Portal Frames*, Appendix D (steelconstruction.info, SBE_SS4).

**Task.** Pinned bases, 6 m to the eaves, 5° roof, frames 7.2 m apart. IPE 500 columns, IPE 450
rafters, haunches 3.02 m long cut from IPE 550. Load 1.35 G + 1.5 S: 9.59 kN/m on the roof plus
1.35 times self-weight, and 0.6 kN sideways at each eaves.

## Build it in the app

[How to read the steps](../README.md#how-to-read-the-steps).

The frame without its haunches, in about ten minutes. Lengths are in mm, forces in N. After step 2
the view is still empty: nodes show once members join them.

1. Tools tab, **More**, **Units**: Unit system **mm, t, s, N, MPa, °C**. The app starts with it
2. Mesh workspace, Mesh tab, **Add Node**, 5 times:
   - Label **1**; Position (0, 0, 0)
   - Label **2**; Position (0, 6000, 0)
   - Label **3**; Position (15000, 7312.33, 0)
   - Label **4**; Position (30000, 6000, 0)
   - Label **5**; Position (30000, 0, 0)
3. Mesh tab, **Straight Member**, 4 times:
   - Start node **1**; End node **2**; Divisions **10**; Element kind **Beam**
   - Start node **5**; End node **4**; Divisions **10**; Element kind **Beam**
   - Start node **2**; End node **3**; Divisions **20**; Element kind **Beam**
   - Start node **4**; End node **3**; Divisions **20**; Element kind **Beam**

   Nothing shows yet, or only a dot. With the pointer over the view press F to see all of it

4. Geometry tab, **Set**, 6 times:
   - Name **columns**; **Elements**, **Ids**: 1-20
   - Name **rafters**; **Elements**, **Ids**: 21-60
   - Name **bases**; **Nodes**, **Ids**: 1, 5
   - Name **left**; **Nodes**, **Ids**: 1
   - Name **right**; **Nodes**, **Ids**: 5
   - Name **all**; **Elements**, **Ids**: 1-60

   Empty the *Ids* box each time (Ctrl+A) before you type, and read the number of nodes or elements in the form before you press *Create*

5. Model workspace, Materials tab, **Material**, **Custom**: Name **Steel**; Elasticity: Type **Isotropic**; Young's modulus **210000**; Poisson's ratio **0.3**; Density **7.85e-09**
6. Materials tab, **Section**, 2 times:
   - Name **IPE500**; Region **columns**; Material **Steel**; Kind: Type **Beam**; Profile: Type **General**; Area **11600**; I_y **482000000**; I_z **24100000**; J **1000000**; Shear area y **5987**; Shear area z **5987**; Orientation (0, 0, 1)
   - Name **IPE450**; Region **rafters**; Material **Steel**; Kind: Type **Beam**; Profile: Type **General**; Area **9880**; I_y **337400000**; I_z **16870000**; J **1000000**; Shear area y **5085**; Shear area z **5085**; Orientation (0, 0, 1)
7. Loads & BCs tab, **Support**: Name **pins**; Type **Displacement**; Set **bases**; U1, U2, U3, UR1, UR2 **0**
8. Loads & BCs tab, **Load**, 2 times:
   - Name **roof**; Type **Body force**; Region **rafters**; Force per volume (0, -0.00096705, 0)
   - Name **weight**; Type **Gravity**; Acceleration (0, -13243.5, 0); Region **all**
9. Steps tab, **Step**: Name **ULS**; Procedure: Type **Static, linear**; Boundary conditions pins; Loads roof, weight
10. Steps tab, **Solve**. It runs at once
11. Results workspace, Evaluate tab, **Reactions**: Step **ULS**; Sets left, right
12. Results workspace, Evaluate tab, **Probe**: Step **ULS**; Nodes, Ids: 1, 3, 5

**What to read.** The reactions of `left` are 113.5 kN sideways and 166.6 kN up, those of `right` the
same with the thrust reversed. The book has 116 and 168 kN for the frame with haunches; the
differences above say why. The probe gives 347 mm sag at the apex (node 3).

**Why these numbers.**
- *Roof load as a force per volume.* 9.59 kN/m along the slope is 9.555 N per mm of rafter; divided
  by its area, 9880 mm², it is 0.000967 N/mm³. FieldCraft has no load per length yet.
- *Gravity* is 1.35 × 9810 mm/s².
- *Orientation (0, 0, 1)* points local axis 1 out of the frame's plane, so the frame bends about the
  strong axis, I_y.
- Everything but UR3 is held at the base, so it can turn about Z: a pin.

**If you get stuck.** Without the sets `left` and `right` the two thrusts cancel in the sum and the
table shows 0. The contour says 0 MPa: beams have no stress at their nodes.

## The comparison with the source

**Models.** Beams on the centre lines with the book's section properties, the haunch in 16
steps from its Table 2 (`beam.py`). Shells of all flanges, webs, haunch plates and stiffeners,
without root fillets (`shell.py`).

| | Book | Beams | Shells |
|---|---|---|---|
| Vertical reaction, kN | 168 | 167.2 / 167.7 | 165.9 / 166.3 (roof load only between the columns) |
| Horizontal reaction, kN | 116 | 121.7 / 122.9 | 123.7 / 124.9 |
| Column moment at the haunch, kNm | 610 / 616 | 642 / 648 | |
| Rafter moment at the eaves, kNm | 693 / 701 | 730 / 737 | |
| Rafter moment at the haunch end, kNm | 292 / 298 | 329 / 335 | |
| Largest sagging moment, kNm | 356 | 307 | |
| Eaves sway under 0.84 kN per column, mm | 1.6 | 1.36 | 1.34 |

**Differences.** The frame has one unknown, the thrust; every moment follows from it by statics.
- An independent virtual-work calculation (`own.py`) gives 122.28 kN, FieldCraft's beams 122.28 kN
  on average.
- Without any haunch the thrust is 113.5 kN and the sway 1.66 mm. The book's 116 kN and 1.6 mm lie
  close to that. A uniform haunch would need I ≈ 430 × 10⁶ mm⁴, a quarter more than the plain
  rafter, while the book's Table 2 has 2005 × 10⁶ mm⁴ at the column. The book does not say how its
  program modelled the haunch. Its eaves moment is about 5 % low and its sagging moment 16 % high.
- Shells sink 252 mm at the apex, beams of the same plates 275 mm. Centre-line beams ignore the size
  of the knee. With a rigid knee they give 238 mm, so the shells lie between, as they should.
