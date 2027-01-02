# NAFEMS R0031/3 sandwich plate under pressure (hex20, faces and core as solids)


10 × 10 in, faces 0.028 in, core 0.75 in, 100 psi, simply supported. Faces: 10⁷ and 4·10⁶ psi, ν₁₂ = 0.3, G = 1.875·10⁶ psi. Core: 10 psi in the plane,
G₁₃ = 30,000, G₂₃ = 12,000 psi. A quarter is modelled, a face is one element thick, the core four. Through its thickness the core gets 10⁷ psi: the test
leaves out that it is squeezed.

| | w at C (in) | σ₁ at C | σ₂ at C | τ₁₂ at E (psi) |
|---|---|---|---|---|
| NAFEMS | −0.123 | 34,449 | 13,350 | −5,068 |
| sandwich theory, middle of the face | −0.1222 | 34,345 | 13,412 | −5,079 |
| the same, outer surface | | 35,581 | 13,895 | −5,262 |
| `hex8`, incompatible modes, 8 × 8, face in 2 layers | −0.1222 | 34,254 | 13,386 | −5,040 |
| `hex20`, 4 × 4 | −0.1221 | 34,962 | 13,615 | −5,162 |
| **`hex20`, 8 × 8** | −0.1222 | 34,492 | 13,461 | −5,097 |
| `hex20`, 16 × 16 | −0.1222 | 34,376 | 13,424 | −5,083 |

**The published stresses are those in the middle of the face,** not on its surface, where they are 3.6 % higher. The guide doesn't say so; the theory shows
it. It is the series of a simply supported plate that also shears, the core carrying the shear (stiffness G (c + t)² / c). E is taken at a quarter of each side:
the drawing has no number for it, and there the theory gives the target.

