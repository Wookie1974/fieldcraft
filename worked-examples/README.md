# Worked examples of whole structures

Nine published examples, each modelled from start to finish in FieldCraft and compared with
everything the source gives. They use FieldCraft develop 816c2382 (December 2026). Each folder has
the scripts that build the model. Run them inside the folder with `FC` set to the command line
tool, for example `FC=target/ci/fieldcraft-cli python3 beam.py`. The meshes are our own; the
sources are cited, not copied.

## How to use them

- **Build one by hand.** The portal frame, the runway beam, the bolted bracket and the heated plate
  have a section *Build it in the app*: ten to twelve numbered steps with the buttons and fields as
  the app names them, what to read at the end, and why each number is what it is. Start with the
  runway beam, the shortest.
- **Open a finished one.** The others are too large to type. Run the script with `SAVE` set and open
  the file with *File, Open*:
  `SAVE=panel.fieldcraft FC=target/ci/fieldcraft-cli python3 limit.py 24`. A script that solves
  several models keeps the last one. The *Results* branch of the browser lists the solved steps;
  click one to see it, choose the contour in the results panel, and click the model to read a node.
- `steps.json` in a folder is the same model as a script: `fieldcraft-cli run steps.json --results`.
  `steps.py` turns it into the numbered steps.

| Example | Source | Models | Result |
|---|---|---|---|
| [Portal frame](portal/README.md) | Steel Buildings in Europe, Single-Storey Part 4, Appendix D | beams, shells | thrust 122 to 124 kN; the book has 116 kN |
| [Crane runway beam](runway/README.md) | New Steel Construction, March 2015, pp. 26–27 | beams, shells, solids | the three agree within 2 % on deflection |
| [Bolted bracket](bracket/README.md) | Brandt, AISC Engineering Journal, 2nd quarter 1982, Example 2 | springs, shells, solids | exact under the paper's assumption |
| [Stiffened plate](plate/README.md) | NACA TN 1825 (1949) | shells, solids | buckling stress within 0.2 % |
| [Vessel with nozzle](vessel/README.md) | ORNL-4553 (1972), strain gauge test | shells, solids | 13 load cases against the gauges |
| [Twenty-storey building](tower/README.md) | Benchmark building, Spencer et al., 1999 | beams | sideways frequencies and earthquake response within about 1 % |
| [Heated plate](heated-plate/README.md) | NACA TN 2769 (1952), strain gauge test | plane stress, solids | as close to the gauges as the report's theory |
| [Pin in a hole](lug/README.md) | NASA TP-1862 (1981) | plane stress with contact | 24 cases; within 5 % except under the pin, where NASA is too low |
| [Panel to full yield](panel/README.md) | NACA TN 1705 (1948), strain gauge test | solids with plasticity | collapse load within 0.2 %; strains 6 to 12 % below the test |

What a learner can take from them:

- **Two models that agree say more than one.** Shells and solids are built differently, so an
  agreement within 1 or 2 % is a real check.
- **A hand calculation has assumptions too.** In the first five, three are the source's:
  shear left out of a deflection, a rigid plate, a haunch weaker than drawn.
- **Tests scatter.** Opposite sides of the same machined vessel differ by up to 70 %.
