# Bolted bracket with an off-centre load

**Source:** G. D. Brandt, "Rapid determination of ultimate strength of eccentrically loaded bolt
groups", *AISC Engineering Journal*, 2nd quarter 1982, Example 2 (elastic part).

**Task.** Six equal bolts in two columns 6 in apart and rows 3 in apart. A load with components
0.6 P to the right and 0.8 P down acts 20 in to the right of and 5 in above the group's centre. How
much does each bolt carry?

| Bolt (x, y in) | Paper, elastic | Rigid plate on springs | 1 in shell plate, springs 55 kN/mm | the same, 500 kN/mm | Solids, bolts 3 in long | Solids, 1.5 in |
|---|---|---|---|---|---|---|
| (−3, −3) | 0.731 | 0.731 | 0.725 | 0.681 | 0.688 | 0.684 |
| (−3, 0) | 0.510 | 0.510 | 0.504 | 0.464 | 0.479 | 0.471 |
| (−3, 3) | 0.888 | 0.888 | 0.881 | 0.828 | 0.844 | 0.834 |
| (3, −3) | 0.934 | 0.934 | 0.941 | 1.005 | 0.905 | 0.963 |
| (3, 0) | 0.773 | 0.773 | 0.766 | 0.714 | 0.740 | 0.724 |
| (3, 3) | 1.061 | 1.061 | 1.073 | 1.173 | 1.038 | 1.117 |

Forces are shares of P.

**Differences.** The elastic method assumes a rigid plate. Under that assumption FieldCraft gives the
paper's numbers. A real plate stretches, and the stiffer the bolts are against it, the more the
corner bolts nearest the load take: about 10 % more than the hand calculation in the worst bolt. In the
solid model the bolts also resist twisting at their fixed ends, which takes a few per cent off all
six. The moment about the group's centre balances to eleven digits.

`b.py` has the rigid and the solid model, `sh.py` the shell one.
