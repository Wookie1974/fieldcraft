# Sideways buckling of a narrow cantilever under a force at its end (quad4 shells)

A strip 100 × 5 × 0.2 mm standing on edge, clamped at one end, a downward force at the middle of the other; E = 10,000 MPa, ν = 0. NAFEMS follows its path
beyond the buckling load with an initial bow; its published path was computed with a program, so it is not used. Here only the buckling load.

| | P (N) | against the theory with the clamp |
|---|---|---|
| Textbook, the root free to warp | 0.018677 | −2.1 % |
| with the root clamped against warping (Γ = b³ t³ / 144) | 0.019073 | |
| `quad4` 20 × 2, 40 × 4, **80 × 8**, 160 × 16, 240 × 32 | 0.01946, 0.01931, **0.01924**, 0.01917, 0.01911 | +2.0, +1.2, **+0.9**, +0.5, +0.2 % |
| `hex20` 20 × 1, 40 × 2, 80 × 4, one through the thickness | 0.01960, 0.01936, 0.01924 | +2.8, +1.5, +0.9 % |

For longer strips the clamp counts less: +2.1, 1.0, 0.5 and 0.3 % above the textbook for 100, 200, 400 and 800 mm by the equation; `quad4` with 4 elements across the
height +3.2, 2.1, 1.6 and 1.3 %, of which 1.1 % is that mesh.
