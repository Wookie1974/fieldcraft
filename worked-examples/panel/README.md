# Panel with a hole, pulled to full yield and let go

**Source:** G. E. Griffith, *Experimental Investigation of the Effects of Plastic Flow in a Tension
Panel With a Circular Hole*, NACA TN 1705, 1948. Theory: E. Z. Stowell, NACA TN 2073, 1950.

**Task.** Aluminium sheet 24 in wide and 0.089 in thick with a 4 in hole, pulled with up to
91,000 lbf. By then the whole section beside the hole has yielded. The strain is measured inside
the hole, over 1/2 in, at the point of highest stress.

**Collapse load.** `limit.py` gives the sheet a yield stress and no hardening. The strips beside the
hole can then carry the net section times the yield stress, 89,200 lbf, and no less.

| Elements around the quarter hole | Reduced integration | Full integration |
|---|---|---|
| 12 | 0.882 | 1.000 |
| 24 | 1.001 | 1.002 |
| 48 | 1.001 | 1.001 |

Load reached over 89,200 lbf. The one bad value is a coarse mesh of reduced elements, one layer
thick, which can fold without strain (hourglass). **At collapse, check with full integration or a
second mesh.**

**With the real material.** `hole.py` uses the report's average tension curve and each panel's own
thickness; strains in thousandths.

| Load, kips | Test | FieldCraft | Stowell's theory, wide sheet | Left after letting go: test | FieldCraft |
|---|---|---|---|---|---|
| 40 | 5.9 | 5.8 | 5.7 | | |
| 50 | 8.6 | 8.1 | 8.0 | | |
| 57 | 11.5 | 10.3 | 10.1 | | |
| 64 | 14.8 | 13.0 | 12.8 | 5.0 | 4.0 |
| 73 | 19.3 | 17.2 | 17.2 | 8.2 to 8.7 | 6.9 |
| 82 | 24.6 | 22.3 | 22.6 | 12.4 to 13.1 | 10.7 |
| 91 | 37.3 | 34.6 | 29.1 | 24.2 to 26.1 | 21.4 |

**Differences.** Once the hole yields, FieldCraft is 6 to 12 % below the test. It agrees with
Stowell's independent theory within about 2 % up to 82 kips, and Stowell already noted that the theory's
strains are somewhat below the measured ones. The material explains part of it: with the weakest
and the strongest of the report's coupons FieldCraft gives 26.8 to 40.9 at 91 kips, but at 64 kips
even the weakest gives only 12.9. The rest is not explained by the report.

**What it shows.** Near full yield 1 % more load is several per cent more strain, so give the strain
with a range, not as one number.

**Plane stress.** FieldCraft develop refuses plane stress elements that yield, so this example uses
one layer of solids. Branch `claude/plane-stress-nonlinear` (issue #2066) adds them. On the same
mesh they give the same strains as the solids (34.8 against 34.7 at 91 kips) in about a tenth of
the time, and a collapse load within 0.5 % of the net section's with 24 elements around. In the
scripts, `q='CPS8'` selects them.
