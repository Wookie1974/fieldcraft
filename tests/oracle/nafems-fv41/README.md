# NAFEMS FV41 free cylinder, axisymmetric vibration (quad8)

A tube 10 m long, radii 1.8 and 2.2 m, held nowhere; E = 200 GPa, ν = 0.3, ρ = 8000 kg/m³. The first mode is the free slide along the axis.

| Hz, elements along the tube | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| NAFEMS | 243.53 | 377.41 | 394.11 | 397.72 | 405.28 |
| `quad4` 16 | 244.01 | 379.42 | 395.47 | 401.48 | 422.23 |
| `quad4` 64 | 243.53 | 377.53 | 394.32 | 398.05 | 406.32 |
| `quad4`, incompatible modes, 16 | 243.96 | 378.14 | 394.43 | 397.99 | 406.85 |
| `tri6` 16 | 243.50 | 377.39 | 394.22 | 397.85 | 405.47 |
| **`quad8` 16** | 243.50 | 377.39 | 394.22 | 397.85 | 405.41 |
