# Plate heated along its middle

**Source:** R. R. Heldenfels and W. M. Roberts, *Experimental and Theoretical Determination of
Thermal Stresses in a Flat Plate*, NACA TN 2769, 1952.

**Task.** An aluminium plate 36 × 24 × 1/4 in, free all round, hot along the middle line and cold at
two edges, with a straight-line temperature between them: 150 °F difference. `heat.py` models a
quarter, in plane stress and in solids.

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
