# Crane runway beam

**Source:** "Eurocode verification of a runway beam subject to wheel loads, Part 2", *New Steel
Construction*, March 2015, pp. 26–27.

**Task.** A 406 × 178 × 60 beam spans 6 m. A hoist hangs from the lower flange on four wheels,
300 mm apart along the beam and 8.5 mm from the flange edges, 37.5 kN in all at midspan.

**Models.** Beam elements; shells (`shellbeam.py`); a quarter model in hex20 solids with root
fillets (`solid.py`). Each wheel presses on 17 × 17 mm.

| | Source | Beam | Shells | Solids |
|---|---|---|---|---|
| Deflection at midspan, mm | 3.7 | 3.98 (no fillets) | 3.91 | 3.92 |
| Stress along the beam under the wheel, underside, MPa | 184.7 | | 179.7 | 178.6 |
| The same at the flange edge, MPa | 177.0 | | 178.2 | 183.1 |
| Across the flange at the root, MPa | −108.6 | | −122 | −124 |
| Across the flange under the wheel, MPa | 31.4 | | 12 | 15 |

**Differences.**
- The source's 3.7 mm is bending only. Shear adds 0.2 mm (6 %).
- The source adds the local stresses of EN 1993-6 Table 5.2 to the beam stress. That formula is for
  one pair of wheels. A solid model of one pair (`solid1.py`) gives local stresses of 129.5 MPa under
  the wheel (formula 131.8), 134 MPa at the edge (124.1) and −124 MPa at the root (−108.6). So the
  wheel spacing is not the reason: the formula is about 12 % low at the root, where shells and solids
  agree with each other within 2 %.
