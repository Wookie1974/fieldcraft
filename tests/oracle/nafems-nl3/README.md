# NAFEMS NL3 bar on springs, load control (one hex20 bar with stiff ends)

A bar 2500 long and 25 high (A E = 5e7 N) is pushed at its lower end, which slides; its upper end slides upwards against a spring of 1.5 N/mm, the lower one against 2 N/mm.
The bar swings right over. Here it is a bar of four 20-node bricks, 100 × 100 mm, each end stiff on a reference point that may turn: this tests large turns, couplings
and springs at reference points.

| P (N) | NAFEMS: u, v | by hand | this model |
|---|---|---|---|
| 1100 | 0.1803, 10.37 | 0.1803, 10.374 | 0.1803, 10.374 |
| 2200 | 0.7160, 35.45 | 0.7160, 35.453 | 0.7160, 35.453 |
| 3300 | 8.515, 180.7 | 8.5149, 180.678 | 8.5149, 180.678 |
| 4400 | 1339, 2189 | 1339.32, 2189.16 | 1339.32, 2189.16 |
| 5500 | 3468, 2280 | 3468.48, 2279.72 | 3468.48, 2279.72 |
| 6600 | 4986, 236.3 | 4986.26, 236.32 | 4986.27, 236.26 |
