# NAFEMS LE9 branched shell of revolution under pressure (axisymmetric shell)

A cylinder of radius 1/√2 m, 2 m high, with a dish of radius 1 m in its middle; 10 mm thick, held at its foot; 1 MPa on the dish and inside the upper half.
E = 210 GPa, ν = 0.3. Three walls meet at C.

| Element size at C (mm), growing to 20 | 2 | 1 | 0.5 | **0.2** | 0.1 |
|---|---|---|---|---|---|
| axial stress, upper cylinder, outside (MPa) | −304.9 | −310.0 | −313.1 | −315.3 | −316.2 |

NAFEMS: −319.9. Our own thin-shell solution (see `nafems-le8`) gives −306.6, −315.6, −317.9 with 30, 60 and 120 elements a piece, on the way to −318.6. This
element also gives way in shear and settles near −317.3.
