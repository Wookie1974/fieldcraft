# NAFEMS R0031/2 wrapped thick cylinder under pressure and warming (quad8, axisymmetric)

A steel tube, radii 23 and 25 mm, wound with fibre round it up to 27 mm, 200 mm long; half of the length is modelled. Steel: 210 GPa, 0.3, 2·10⁻⁵ per K.
Winding: 130 GPa round the tube, 5 GPa along and through it, ν₁₂ = ν₁₃ = 0.25, ν₂₃ = 0, G₁₂ = G₁₃ = 10 GPa, G₂₃ = 5 GPa, 3·10⁻⁶ round and 2·10⁻⁵ per K
along and through. An orthotropic material in an axisymmetric model has its axes along r, y and round the axis.

Hoop stress at mid-length (MPa):

| | 200 MPa: r = 23 | 25, steel | 25, winding | 27 | and 130 K: r = 23 | 25, steel | 25, winding | 27 |
|---|---|---|---|---|---|---|---|---|
| NAFEMS | 1565 | 1430 | 875 | 759 | 1381 | 1260 | **1096** | 936 |
| exact | 1565.1 | 1429.5 | 880.1 | 755.6 | 1380.5 | 1259.2 | **1062.4** | 932.5 |
| `quad4`, 4 through a layer | 1578.4 | 1417.4 | 882.0 | 753.5 | 1392.3 | 1248.2 | 1064.7 | 929.9 |
| the same, incompatible modes | 1572.4 | 1422.4 | 881.9 | 753.5 | 1387.0 | 1252.6 | 1064.6 | 929.9 |
| **`quad8`, 2** | 1564.4 | 1429.0 | 876.9 | 753.2 | 1380.0 | 1258.7 | 1058.6 | 929.6 |
| `quad8`, 4 | 1564.9 | 1429.4 | 879.3 | 755.1 | 1380.4 | 1259.0 | 1061.4 | 931.8 |

**One published value is 3 % high.** "Exact" is our own solution for a long tube: the equations of equilibrium through the two walls, integrated
with 4,000 steps, plane sections and no force along. It meets seven of the eight targets within 0.6 %.
