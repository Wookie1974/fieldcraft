# Cook's tapered panel, small strain (quad8, plane stress)

A panel clamped at its left edge, 44 high there and 16 at the right, 48 long, 1 thick; E = 1, ν = 1/3, a shear force of 1 spread over the right edge.

| Elements along each side | 2 | 4 | 8 | 16 | 32 | 64 | 128 |
|---|---|---|---|---|---|---|---|
| `tri3` | 6.74 | 11.25 | 17.33 | 21.59 | 23.28 | 23.77 | 23.91 |
| `quad4` | 11.85 | 18.30 | 22.08 | 23.43 | 23.82 | 23.93 | 23.96 |
| `quad4`, incompatible modes | 21.05 | 23.02 | 23.69 | 23.88 | 23.94 | 23.96 | 23.964 |
| `tri6` | 21.65 | 23.48 | 23.86 | 23.93 | 23.95 | 23.96 | 23.965 |
| `quad8` | 22.72 | 23.71 | 23.88 | **23.94** | 23.96 | 23.96 | 23.966 |
