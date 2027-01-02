# Z-shaped strip pulled nearly straight (hex20)

Three pieces of a strip 20 × 1.7 mm: 60 along, 60 along and 30 up, 60 along. E = 205 GPa, clamped at one end, 4000 N up at the other.
NAFEMS has ν = 0.3; then a strip this wide is neither a bar nor a plate, so the case takes ν = 0, for which the elastica is exact.

| Movement (mm) | 104.5 N | 1263 N | 4000 N |
|---|---|---|---|
| elastica | 79.43 | 132.79 | 143.15 |
| `hex20`, 8, 16, 32 along each piece | 79.20, 79.36, 79.40 | 132.42, 132.81, 132.84 | 142.49, 143.20, 143.27 |
| ν = 0.3: `hex20`, 32 | 78.42 | 132.12 | 142.66 |
| ν = 0.3, elastica as a bar, as a wide plate | 79.43, 75.60 | 132.79, 131.81 | 143.15, 142.44 |
| printed for NAFEMS, computed with a program | 80.42 | 133.1 | 143.5 |

The printed 80.42 at the first load is 1 to 2.5 % above all of these. At 4000 N the elastica has three equilibria; the one reached from rest is meant.
