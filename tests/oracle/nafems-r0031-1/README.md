# NAFEMS R0031/1 laminated strip in three-point bending (hex20, one layer of elements a ply)

Seven plies, 0/90/0/90/0/90/0, 0.1 mm each and 0.4 mm the middle one; 50 × 10 × 1 mm, supported 30 mm apart, 10 N/mm across the middle. Along the fibres
100 GPa, across 5 GPa, ν₁₂ = 0.4, ν₁₃ = ν₂₃ = 0.3, G₁₂ = 3, G₁₃ = G₂₃ = 2 GPa. A quarter is modelled. D is read halfway between support and load.

| | w at E (mm) | σ at E (MPa) | τ at D (MPa) |
|---|---|---|---|
| NAFEMS | −1.06 | 684 | −4.1 |
| laminate theory | −1.03 without shear | 683.9 | −4.10 |
| `hex8`, 20 × 4 | −1.009 | 634 | −2.6 |
| `hex8`, incompatible modes, 20 × 4 | −1.056 | 666 | −3.1 |
| **`hex20`, 10 × 2** | −1.058 | 692 | −4.22 |
| `hex20`, 20 × 4 | −1.058 | 697 | −4.14 |
| `hex20`, reduced, 20 × 4 | −1.059 | 698 | −4.18 |

Layered shells do not exist here yet (#887), so every ply is a layer of bricks.
