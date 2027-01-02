# NAFEMS NL4 bar on springs, snap-back (arc length)

NL3 with a softer spring beside the bar (0.25 N/mm) and a third one (1 N/mm) through which the load is put in. Under a moving end the load falls back.
The path was followed by arc length and read at the movements NAFEMS lists:

| End moved by | NAFEMS: P, u, v | by hand | this model |
|---|---|---|---|
| 650 | 649.9, 0.0904, 5.241 | 649.91, 0.0904, 5.241 | 649.91, 0.090, 5.242 |
| 1300 | 1300, 0.2328, 13.26 | 1299.77, 0.2328, 13.263 | 1299.77, 0.233, 13.264 |
| 1950 | 1949, 0.5149, 27.08 | 1949.49, 0.5149, 27.076 | 1949.49, 0.515, 27.079 |
| 2600 | 2599, 1.334, 56.50 | 2598.67, 1.3339, 56.502 | 2598.67, 1.334, 56.511 |
| 3250 | 3243, 7.089, 162.6 | 3242.91, 7.0889, 162.634 | 3242.91, 7.091, 162.653 |
| 3900, after the fall | −1099, 4999, 41.95 | −1099.07, 4999.07, **43.39** | −1099, 4999, 45.7 (long arcs, read between two stops) |

The last v of NAFEMS is 3 % low; the two equations leave no room for it.
