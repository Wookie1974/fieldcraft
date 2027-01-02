# NAFEMS R0016 Test 21H: thick simply supported plate under a harmonic pressure (MITC4 shells)

A plate 10 × 10 × 1 m, simply supported on its four edges (also against turning along them); E = 200 GPa, ν = 0.3, ρ = 8000 kg/m³.
A pressure of 1 MN/m² swings over the whole plate; 2 % damping. A quarter is modelled.

| | Largest amplitude (mm) | at (Hz) |
|---|---|---|
| NAFEMS | 58.33 | 45.90 |
| exact, Mindlin | 60.01 | 45.89 |
| `quad4`, 4 × 4 on the quarter | 59.53 | 46.65 |
| **8 × 8** | 59.88 | 46.10 |
| 16 × 16 | 59.98 | 45.95 |
| `tri3` 16 × 16 | 59.82 | 46.00 |

"Exact" is the double series of a Mindlin plate (shear factor 5/6) with 400 terms and Rayleigh damping α = 5.772 1/s, β = 6.929·10⁻⁵ s (2 % in the first mode).

**The published target is the estimate with one mode:** 2.333 mm / (2 × 0.02) = 58.33 mm. The other modes add 2.9 %.

The random test of the same series, 21R, asks for the peak of the response spectrum under a white pressure: that is this amplitude squared
(58.33² = 3,402; published 3,401.8 mm²/Hz). 5R and 13R belong to 5H and 13H in the same way.
