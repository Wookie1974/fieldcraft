# Pressure vessel with a nozzle

> **In the official release v0.11.0:** ✔ works as written. Same numbers. [All pages](../release.md)

**Source:** *Theoretical and Experimental Stress Analysis of ORNL Thin-Shell Cylinder-to-Cylinder
Model No. 1*, ORNL-4553, 1972 (osti.gov/biblio/4610729). Its appendix lists every strain gauge.

**Task.** A machined steel cylinder, 10 in outside diameter and 0.1 in thick, with a nozzle of 5 in
and 0.05 in, no fillets. One end is clamped. Thirteen load cases: 50 psi inside, and three forces and
three moments each on the nozzle and on the free end.

**Models.** Shells of the whole vessel, 6,000 to 12,000 nodes, with nodes at the gauges (`v.py`). A
quarter in hex20 solids for the pressure (`sol.py`).

**Shells against solids, pressure.** The largest gauge-point stress is 17.8 ksi in shells and 18.0 ksi
in solids. Of 256 stresses at the gauges, nine in ten differ by less than 3 % of that largest
stress; the worst, right beside the joint, by 8 %.

**Against the gauges** (`gstat.py`; only rows whose scanned text agrees with its own strains, within
2 in of the joint, stresses along and across the gauge lines). The slope is measured over FieldCraft.

| Load | Stresses compared | Slope | Correlation |
|---|---|---|---|
| Pressure | 390 | 1.03 | 0.93 |
| Nozzle, out-of-plane moment | 320 | 0.98 | 0.96 |
| Nozzle, torsion | 190 | **1.63** | 0.89 |
| Nozzle, in-plane moment | 374 | 0.93 | 0.94 |
| Nozzle, in-plane force | 198 | 0.80 | 0.91 |
| Nozzle, axial force | 288 | 1.10 | 0.95 |
| Nozzle, out-of-plane force | 162 | 0.89 | 0.92 |
| Cylinder, torsion | 94 | **0.53** | 0.93 |
| Cylinder, out-of-plane moment | 308 | 0.95 | 0.86 |
| Cylinder, in-plane moment | 218 | **0.47** | 0.96 |
| Cylinder, axial force | 182 | 0.81 | 0.88 |
| Cylinder, in-plane force | 334 | 1.03 | 0.98 |
| Cylinder, out-of-plane force | 354 | 1.03 | 0.97 |

## The three cases that do not fit

In these three the pattern is right (correlation 0.89 to 0.96) and only the size is off. Statics
settles them without any finite elements (`section.py`): cut the vessel through the nozzle's axis and
add up what the gauges say the cylinder wall carries there, the outside and inside readings averaged.

| Load | Stated | Carried by the wall, from the gauges | FieldCraft's own sum over the cut |
|---|---|---|---|
| Cylinder, torsion | 20,000 in-lb | 9,300 (47 %) | 20,300 |
| Cylinder, in-plane moment | 20,000 in-lb | 8,400 (42 %) | 20,300 |
| Cylinder, in-plane force, moment at the cut | 42,000 in-lb | 37,100 (88 %) | 42,700 |
| Cylinder, axial force | 5,000 lb | 5,400 (109 %) | not summed |

The nozzle's wall, which the first three rows of gauges leave out, carries little. (FieldCraft's sums
are 1.5 % high because the script adds up straight pieces of a coarse mesh at the bottom.)

- **Torsion and in-plane moment on the cylinder:** the gauges carry less than half of the stated load,
  while the same sum comes within 12 % in the two force cases. The load in those two tests was
  about half of what the report states.
- **Torsion on the nozzle:** away from the joint the nozzle is a plain tube, whose shear stress is
  T / (2π r² t) = 1,039 psi. The gauges there read about 1,700 psi inside and out, 1.6 times as much, the
  same factor as in the table. The report's own calculation was off by even more (5.1 against 12.5).
- **FieldCraft in torsion** (`plain.py`): a plain tube of the same size gives the closed form's shear
  stress to 0.01 % and its angle of twist to 0.03 % on the finest mesh. The vessel's sum over the cut
  changes by less than 0.1 % between 12,000 and 32,000 nodes.

What is not known is why the loads were off. The report does not say.

## Other differences

- **Pressure:** right beside the joint on the vessel's axis the gauges read up to 35 % more than both
  models, and further away they agree. The report's own calculation was low there too. It found
  opposite sides, which should be equal, up to 13,000 against 9,000 psi, and blames wall thickness
  that varies by up to 15 %.
- **Nozzle in-plane force and cylinder axial force** read about 20 % below FieldCraft overall. The
  axial case's sum over the cut is 9 % above the stated load, so this is scatter and not a wrong load.
- **At the joint itself** shells of zero thickness overshoot: their peak lies inside the real wall. Read
  shell stresses at the edge of the other wall, not at the line where the middle surfaces meet.

An earlier version of this page had two stress components swapped in the comparison script on the
slanted gauge lines. FieldCraft's order is xx, yy, zz, xy, xz, yz.

## Open it in the app

The joint of the two cylinders needs a curved mesh that the block form cannot make. Inside this folder, the
pressure case:

```
SAVE=vessel.fieldcraft FC=... python3 v.py
```

1. *File, Open*, choose `vessel.fieldcraft`.
2. In the browser, open *Results* and click **Sp**; choose *Von Mises stress* as the contour.
3. Evaluate tab, **Reactions**, Sets **fix**: the force along X is -3,771 lbf. By hand: the pressure on the closed
   end, 50 x pi x 4.9^2 = 3,771 lbf.
4. Evaluate tab, **Probe**, Step **Sp**, Points (-15, 4.95, 0), far from the nozzle: 2,378 psi around the cylinder and
   1,283 psi along it. By hand: 50 x 4.9 / 0.1 = 2,450 and half of it, 1,225.
5. The highest stress, 23,935 psi, lies on the line where the two shells meet. It is not a real stress: that line is
   inside the wall. Click a node one wall thickness away instead.

**What to take from it.** Check a model where the answer is known, far from the detail, before you believe it
at the detail.
