# NAFEMS T1 membrane with a hot spot (quad8, plane stress)

A plate 20 × 20 × 1 mm, E = 100 GPa, ν = 0.3. A disc of 2 mm diameter in its middle has a thermal strain of 10⁻³, the rest none:
both parts are warmed by 100 K, the disc expands by 10⁻⁵ per K, the plate not at all. A quarter is modelled.

The stress round the disc jumps from −50 MPa inside to +50 MPa outside, so the value is read in the outer element at D, not at the
node, which averages both sides.

| σ_yy at D (MPa), elements along the quarter disc's half: | 2 | 4 | 8 |
|---|---|---|---|
| `tri3` | 39.1 | 46.1 | 48.6 |
| `quad4` | 51.8 | 51.5 | 51.1 |
| `quad4`, incompatible modes | 48.0 | 50.3 | 50.6 |
| `tri6` | 52.8 | 51.1 | 50.6 |
| `quad8` | 52.4 | 50.9 | **50.6** |
| `quad8`, reduced | 52.7 | 51.0 | 50.6 |
