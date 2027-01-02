# Square plate buckling under shear along its edges, simply supported (quad4 shells)

A plate 100 × 100 × 1 mm, E = 200 GPa, ν = 0.3, a shear force along every edge, τ = 1 MPa. τ_cr = k π² D / (a² t).

| k | `quad4` 16 | **32** | 64 | `tri3` 32 | 64 | thin plate |
|---|---|---|---|---|---|---|
| simply supported | 9.61 | **9.36** | 9.29 | 9.33 | 9.29 | 9.3245 |
| clamped | 15.47 | **14.80** | 14.64 | 14.77 | 14.63 | 14.642 |

**The exact values are our own.** The energy D/2 ∫(w_xx + w_yy)² = τ t ∫ w_x w_y over the square −1…1, with w = (1 − x²)^s (1 − y²)^s times Legendre polynomials in x and y, s = 1 for
a simple support and 2 for a clamp. With 4, 6, 8, 10 and 12 polynomials each way: k = 9.8322, 9.3282, 9.3247, 9.3245, 9.3245 and 14.7016, 14.6424, 14.6421, 14.6420, 14.6420. The
rounded 9.34 and 14.71 often quoted are older approximations.
