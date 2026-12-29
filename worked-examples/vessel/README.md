# Pressure vessel with a nozzle

**Source:** *Theoretical and Experimental Stress Analysis of ORNL Thin-Shell Cylinder-to-Cylinder
Model No. 1*, ORNL-4553, 1972 (osti.gov/biblio/4610729). Its appendix lists every strain gauge.

**Task.** A machined steel cylinder, 10 in outside diameter and 0.1 in thick, with a nozzle of 5 in
and 0.05 in, no fillets. One end is clamped. Thirteen load cases: 50 psi inside, and three forces and
three moments each on the nozzle and on the free end.

**Models.** Shells of the whole vessel, 6,000 to 12,000 nodes, with nodes at the gauges (`v.py`). A
quarter in hex20 solids for the pressure (`sol.py`).

**Shells against solids, pressure.** The largest gauge-point stress is 17.8 ksi in shells and 18.0 ksi
in solids. Of 256 stresses at the gauges, nine in ten differ by less
than 2.5 % of that largest stress; the worst, right beside the joint, by 8 %.

**Against the gauges** (`gstat.py`; only rows whose scanned text agrees with its own strains, within
2 in of the joint). The slope is measured over FieldCraft.

| Load | Stresses compared | Slope | Correlation |
|---|---|---|---|
| Pressure | 390 | 1.08 | 0.88 |
| Nozzle, out-of-plane moment | 320 | 1.00 | 0.92 |
| Nozzle, torsion | 190 | 1.05 | 0.63 |
| Nozzle, in-plane moment | 374 | 0.93 | 0.86 |
| Nozzle, in-plane force | 198 | 0.74 | 0.80 |
| Nozzle, axial force | 288 | 1.15 | 0.92 |
| Nozzle, out-of-plane force | 162 | 0.88 | 0.86 |
| Cylinder, torsion | 94 | 0.47 | 0.74 |
| Cylinder, out-of-plane moment | 308 | 0.95 | 0.86 |
| Cylinder, in-plane moment | 218 | 0.47 | 0.94 |
| Cylinder, axial force | 182 | 0.81 | 0.85 |
| Cylinder, in-plane force | 334 | 1.04 | 0.96 |
| Cylinder, out-of-plane force | 354 | 1.03 | 0.88 |

**Differences.**
- **Pressure:** right beside the joint the gauges read up to 35 % more than both models along the
  vessel's axis, and further away they agree. The report's own calculation was low there too. It
  found opposite sides, which should be equal, up to 13,000 against 9,000 psi, and blames wall
  thickness that varies by up to 15 %.
- **In-plane moment on the cylinder:** the gauges show half of FieldCraft's stress, with a very regular
  pattern. The report's in-plane *force* on the same end makes 2.1 times that moment at the nozzle, so
  its stresses should be about 2.1 times as large. The gauges say 4.3 times. FieldCraft matches the force
  case (1.04), so the load in the moment case was probably about half of what is stated.
- **Torsion on the cylinder** is not explained. The report's calculation was also above the test
  (13.0 against 10.0). Fewer readable rows are left there than in any other case.
- **At the joint itself** shells of zero thickness overshoot: their peak lies inside the real wall. Read
  shell stresses at the edge of the other wall, not at the line where the middle surfaces meet.
