# MacNeal–Harder rectangular plates, thickness 1/20,000 of the width (MITC4 shells)

Plates 2 × 2 and 2 × 10 in, 0.0001 in thick, E = 1.7472·10⁷ psi, ν = 0.3, simply supported or clamped, under 10⁻⁴ psi or a force of
4·10⁻⁴ lbf in the middle. A quarter of each is modelled; the thickness is 1/20,000 of the width, so an element that locks shows it at once.

Deflection of the middle over the theory, elements along the short half:

| | | 2 | 4 | 8 | **16** |
|---|---|---|---|---|---|
| Simply supported 2 × 2, even load (4.062 in) | `quad4` | 0.977 | 0.995 | 0.999 | 1.000 |
| | `tri3` | 0.748 | 0.930 | 0.982 | 0.996 |
| force (11.60) | `quad4` | 0.992 | 0.995 | 0.998 | 1.000 |
| | `tri3` | 0.786 | 0.923 | 0.976 | 0.993 |
| Simply supported 2 × 10, even load (12.97) | `quad4` | 0.903 | 0.976 | 0.994 | 0.999 |
| force (16.96) | `quad4` | 0.903 | 0.970 | 0.991 | 0.998 |
| Clamped 2 × 2, even load (1.26) | `quad4` | 0.961 | 0.993 | 1.001 | 1.004 |
| force (5.60) | `quad4` | 0.865 | 0.965 | 0.992 | 0.999 |
| Clamped 2 × 10, even load (2.56) | `quad4` | 0.791 | 0.954 | 1.001 | 1.013 |
| force (7.23) | `quad4` | 0.715 | 0.918 | 0.978 | 0.995 |
| | `tri3` | 0.517 | 0.694 | 0.863 | 0.952 |

**The published 2.56 for the clamped long plate is low.** A clamped strip of the same width bends by q a⁴ / (384 D) = 2.604 in, and at an
aspect ratio of 5 the ends no longer matter. Our 2.594 in is on its way there.

**Where the numbers come from.** The deflections are coefficients times q a⁴ / D = P a² / D = 1,000 in. The four supported values were summed again
from Navier's series (4.06, 11.60, 12.97, 16.96 in). The four clamped ones, and that the paper prints all eight, are from memory and still to
be read in it; meshes of 64 elements give 1.265, 5.611, 2.604 and 7.239 in for them.
