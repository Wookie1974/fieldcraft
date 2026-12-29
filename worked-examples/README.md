# Worked examples of whole structures

Five published examples, each modelled from start to finish in FieldCraft and compared with
everything the source gives. They use FieldCraft develop 816c2382 (December 2026). Each folder has
the scripts that build the model. Run them inside the folder with `FC` set to the command line
tool, for example `FC=target/ci/fieldcraft-cli python3 beam.py`. The meshes are our own; the
sources are cited, not copied.

| Example | Source | Models | Result |
|---|---|---|---|
| [Portal frame](portal/README.md) | Steel Buildings in Europe, Single-Storey Part 4, Appendix D | beams, shells | thrust 122 to 124 kN; the book has 116 kN |
| [Crane runway beam](runway/README.md) | New Steel Construction, March 2015, pp. 26–27 | beams, shells, solids | the three agree within 2 % on deflection |
| [Bolted bracket](bracket/README.md) | Brandt, AISC Engineering Journal, 2nd quarter 1982, Example 2 | springs, shells, solids | exact under the paper's assumption |
| [Stiffened plate](plate/README.md) | NACA TN 1825 (1949) | shells, solids | buckling stress within 0.2 % |
| [Vessel with nozzle](vessel/README.md) | ORNL-4553 (1972), strain gauge test | shells, solids | 13 load cases against the gauges |

What a learner can take from them:

- **Two models that agree say more than one.** Shells and solids are built differently, so an
  agreement within 1 or 2 % is a real check.
- **A hand calculation has assumptions too.** Three of the five differences are the source's:
  shear left out of a deflection, a rigid plate, a haunch weaker than drawn.
- **Tests scatter.** Opposite sides of the same machined vessel differ by up to 70 %.
