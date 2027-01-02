# NAFEMS NL7 Lee frame, snap-through (hex20, arc length)

Two bars of 1.2 m, 30 × 20 mm, joined stiffly at a right angle, hinged at both ends; a force down on the upper bar at a fifth of its length from the corner.
E = 71.74 GPa, ν = 0. The frame gives way at the first limit point and passes a second one, where the force points the other way.

| | first limit | second limit |
|---|---|---|
| NAFEMS | 18.552 | |
| elastica, our own solution (the two bars as bent lines, followed along their path) | 18.558 | −9.42 |
| `hex20`, 20 along each bar, one through | 18.71 | −9.51 |
| `hex20`, **40**, one | **18.56** | −9.25 |
| `hex20`, 40, one, and short arcs | 18.59 | −9.30 |
| `hex20`, 80, two, and short arcs | 18.56 | −9.29 |
