# NAFEMS R0016 Test 21: thick simply supported plate, natural frequencies (MITC4 shells)

A plate 10 × 10 × 1 m, simply supported on its four edges (also against turning along them); E = 200 GPa, ν = 0.3, ρ = 8000 kg/m³.

| Hz | 1 | 2, 3 | 4 | 5, 6 | 7, 8 |
|---|---|---|---|---|---|
| NAFEMS | 45.897 | 109.41 | 167.89 | 204.51 | 256.50 |
| exact, Mindlin | 45.911 | 109.53 | 168.07 | 204.78 | 256.91 |
| `quad4` 8 × 8 | 46.67 | 115.99 | 178.45 | 234.03 | 286.69 |
| 16 × 16 | 46.10 | 111.08 | 170.59 | 211.55 | 263.90 |
| **32 × 32** | 45.96 | 109.91 | 168.70 | 206.44 | 258.63 |
| `tri3` 32 × 32 | 46.02 | 110.12 | 169.51 | 206.76 | 260.23 |
