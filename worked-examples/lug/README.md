# Pin in a hole, with contact

**Source:** J. H. Crews, C. S. Hong, I. S. Raju, *Stress-Concentration Factors for Finite Orthotropic
Laminates With a Pin-Loaded Hole*, NASA TP-1862, 1981.

**Task.** A plate pulled against a steel pin that fits its hole exactly, without friction. The number
wanted is the largest stress along the edge of the hole over the bearing stress (load / diameter /
thickness), for a steel-like material and five carbon laminates and four plate widths.
`lug.py` builds half of it in plane stress with 120 elements around the half hole, `all.py` runs
all 24 cases.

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
