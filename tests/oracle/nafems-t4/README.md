# NAFEMS T4 two-dimensional heat transfer with convection (hex20)

A plate 0.6 × 1.0 m: 100 °C along the lower edge, insulated on the left, convection (750 W/(m²·K)) to 0 °C on the right and above;
k = 52 W/(m·K). One layer of solids.

| T at E (°C), elements per 0.2 m: | 1 | 2 | 4 |
|---|---|---|---|
| `tet4` | 15.92 | 17.56 | 18.09 |
| `hex8` | 8.50 | 17.95 | 18.09 |
| `wedge6` | 13.80 | 17.28 | 18.01 |
| `tet10` | 18.08 | 18.34 | 18.27 |
| `hex20` | 17.90 | 18.79 | **18.27** |

The temperature jumps where the held edge meets the cooled one, 0.2 m below E, which is why coarse meshes wander.
