# Buckling of a stiffened plate

**Source:** P. Seide and M. Stein, *Compressive Buckling of Simply Supported Plates with
Longitudinal Stiffeners*, NACA TN 1825, 1949.

**Task.** A steel plate 2000 × 1000 × 10 mm, simply supported on all edges, with one 100 × 10 mm flat
along its middle, centred on the plate. Uniform compression along the stiffener. In the report's
terms a/d = 4, EI/(dD) = 18.2, A/(dt) = 0.2.

**Theory.** `p.py` solves the report's energy equations: k = 2.244, σ = 170.4 MPa, one half-wave with
the stiffener bending. It reproduces the curves of the report's Fig. 2(b) as closely as they can
be read (about 2 %).

| Model | σcr, MPa | Theory for the same cross-section, MPa |
|---|---|---|
| Shells, 50 mm | 177.3 | 169.9 |
| Shells, 25 mm | 171.6 | 169.9 |
| Shells, 12.5 mm | 170.0 | 169.9 |
| Solids, hex20, 33 mm | 173.1 | 173.2 (172.8 with shear) |

**Differences.** Where stiffener and plate cross, shells count the material twice, as the theory does;
solids count it once, which raises the stress by 1.6 %. The theory column allows for that, and for
the stiffener's shear (0.3 %) in the shell rows. Coarse shells are 4 % too stiff: refine until
the buckling stress settles.

FieldCraft does not take beams in buckling steps yet (#694) and says so, so the stiffener could
not be modelled as a beam.
