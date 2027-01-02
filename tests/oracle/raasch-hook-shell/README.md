# Raasch's hook under a shear force across its end (quad4)

A strip 20 in wide and 2 in thick, clamped, curved by 60° on a radius of 14 in and then by 150° the other way on 46 in; E = 3300 psi, ν = 0.35, a force of 1 lb spread
along its free end, across the strip. It bends and, above all, twists. (The numbers stand in millimetres, newtons and megapascals here; the movement is the same number.)

| Elements along × across | 18 × 3 | 36 × 5 | 72 × 10 | 144 × 20 | 288 × 40 |
|---|---|---|---|---|---|
| `hex20` reduced, one layer (two at 144) | 4.948 | 4.985 | 4.990 | 5.020 | |
| the same, **36 × 6**, this case | | 4.985 | | | |
| `quad4` | 4.841 | 4.967 | 5.083 | 5.153 | 5.179 |
| `tri3` | | | 5.023 | 5.124 | |

As a plain curved bar (bending, St Venant twist, shear) it would move by 5.27. Shells against solids for other thicknesses: 2 in +3.2 %, 1 in +0.9 %, 0.5 in −0.0 %.
