# NAFEMS LE8 shell of revolution under pressure (axisymmetric shell)

A pressure vessel in one piece with its end: a cylinder (radius 0.25 m, half its length 0.5 m), a torus of radius 0.0625 m over the rim, and a dish of radius 0.25 m
curved inwards. 10 mm thick, 1 MPa inside, E = 210 GPa, ν = 0.3. D is where torus and dish meet. The drawing says 36°; the two arcs touch
without a kink at arcsin 0.6 = 36.87°.

| | Hoop stress at D, outside (MPa) |
|---|---|
| NAFEMS | 94.5 |
| thin-shell theory, our own solution | 87.9 |
| the vessel as a solid, `quad8` axisymmetric, 4 through the wall, two meshes | 86.71, 86.68 |
| this shell, 25, 50, **100**, 200, 800 elements to the metre of the cylinder's half | 88.5, 88.2, **87.9**, 87.7, 87.5 |

**The published target is not met, and we think it is off,** or belongs to a slightly different shape. "Our own solution" is a separate program of two
pages: a Kirchhoff shell on the true curved meridian, cubic displacements, 15 to 60 elements a piece (88.8, 88.1, 88.0 from the torus side and
88.1, 87.95, 87.9 from the dish side). It gives 100 MPa for a plain tube and 25 and 12.5 MPa at this vessel's foot, as it must.
