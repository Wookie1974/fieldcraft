# NAFEMS FV42 thick hollow sphere, uniform radial vibration (quad8)

Radii 1.8 and 6 m, E = 200 GPa, ν = 0.3, ρ = 8000 kg/m³. A wedge of 3° in an axisymmetric model; its two flat sides may only slide outwards.

**The published fourth value is 0.25 % low.** The radial modes have a closed form: with the potential φ = (A sin hr + B cos hr) / r and no
radial stress at either face, h follows from a 2 × 2 determinant (A. E. H. Love, *A Treatise on the Mathematical Theory of Elasticity*,
on the radial vibrations of a hollow sphere). It gives the targets to all digits, but 2116.96 Hz for the fourth.

| Hz, elements through the wall | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| Exact | 369.94 | 838.03 | 1451.19 | 2116.96 | 2795.81 |
| NAFEMS | 369.91 | 838.03 | 1451.2 | 2111.7 | 2795.8 |
| `tri3` 40 | 370.10 | 838.58 | 1453.00 | 2121.97 | 2806.71 |
| `quad4` 40 | 370.07 | 838.42 | 1452.87 | 2122.10 | 2807.63 |
| `quad8` 10 | 369.95 | 838.04 | 1451.31 | 2118.00 | 2800.18 |
| `quad8` 40 | 369.94 | 838.03 | 1451.19 | 2116.96 | 2795.83 |

With a wider wedge (10°) another mode, in which the slice bends, slips in between the third and the fourth.
