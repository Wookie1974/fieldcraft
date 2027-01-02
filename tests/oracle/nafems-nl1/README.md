# NAFEMS NL1 prescribed biaxial strain history in plane strain, plasticity (quad4)

A unit square in plane strain is stretched along x, then along y, and back, in eight stretches of ε = 0.25·10⁻⁴; E = 250 GPa, ν = 0.25,
yield stress 5 MPa, without hardening and with isotropic hardening of 62.5 GPa. The von Mises stress after each stretch:

| MPa | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| No hardening, NAFEMS | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 3.917 | 5.000 |
| exact | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 3.916 | 5.000 |
| 1 increment per stretch | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 3.214 | 5.000 |
| 10 | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 3.824 | 5.000 |
| **50** | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 3.897 | 5.000 |
| Hardening, NAFEMS | 5.000 | 5.862 | 5.482 | 6.362 | 6.640 | 7.322 | 4.230 | 5.673 |
| exact | 5.000 | 5.862 | 5.482 | 6.361 | 6.635 | 7.313 | 4.189 | 5.623 |
| 1 increment per stretch | 5.000 | 5.862 | 5.482 | 6.352 | 6.582 | 7.220 | 3.677 | 4.991 |
| 10 | 5.000 | 5.862 | 5.482 | 6.359 | 6.626 | 7.297 | 4.114 | 5.532 |
| **50** | 5.000 | 5.862 | 5.482 | 6.361 | 6.633 | 7.310 | 4.174 | 5.605 |

All elements give the same numbers (`tri3`, `quad4`, `quad8`, `tet4`, `hex8`, `tet10`, `hex20`), as the strain is even.

"Exact" is our own integration of the same law with 4,000 steps per stretch. **The published values with hardening are up to 1 % high** for the
last stretches. Where the direction of the strain changes while the material yields, the radial return is first-order accurate: one
increment per stretch is 18 % off in the seventh.
