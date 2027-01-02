# NAFEMS R0016 Test 21T: thick simply supported plate under a sudden pressure (MITC4 shells)

A plate 10 × 10 × 1 m, simply supported on its four edges (also against turning along them); E = 200 GPa, ν = 0.3, ρ = 8000 kg/m³.
1 MN/m² put on at once and held; 2 % damping. A quarter is modelled.

| | Largest deflection (mm) | at (ms) |
|---|---|---|
| NAFEMS | 4.524 | 10.8 |
| exact, Mindlin | 4.601 | 10.64 |
| `quad4`, 4 × 4 on the quarter | 4.529 | 10.7 |
| **8 × 8** | 4.579 | 10.6 |
| 16 × 16 | 4.596 | 10.6 |
| `tri3` 16 × 16 | 4.583 | 10.6 |

"Exact" is the double series of a Mindlin plate (shear factor 5/6) with 100 terms and Rayleigh damping α = 5.772 1/s, β = 6.929·10⁻⁵ s (2 % in the first mode).
