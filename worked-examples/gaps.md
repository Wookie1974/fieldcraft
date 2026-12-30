# How close is FieldCraft to professional use?

Three whole jobs, done as for a client and checked by hand: a [welded lifting bracket](job-bracket/README.md), a
[stepped shaft](job-shaft/README.md), and a [post on a base plate](job-post/README.md) taken from a STEP assembly of
three parts through cleanup, connection and a brick mesh. December 2026, FieldCraft develop 816c2382.

**What can be signed today:** deflections, support forces, natural frequencies, stresses away from corners, and peak stresses in
real fillets on a fine mesh. In both jobs they agree with the hand calculation or published tables within about 2 %.

**What cannot be signed from the program alone:** a weld, and a fatigue life. Both jobs were decided by a number worked out beside it.

The gaps, the most important first:

| | Gap | Which job | Covered by |
|---|---|---|---|
| 1 | Fatigue at the root of a fillet weld. It decided the bracket, and nothing in the program hints at it | bracket | first step on the fork branch `claude/weld-root`, proposed on #1785 |
| 2 | Fatigue life read in a sharp corner, where it falls with every finer mesh | bracket | #2227, PR 2234 |
| 3 | Fatigue from loads that do not go up and down together, such as turning bending with a steady torque. The program picks the wrong place | shaft | #1723, PR 1893 |
| 4 | Weld strength: stress in the throat | bracket, post | #2145, PR 2146 |
| 5 | Fatigue at the weld toe | bracket, post | #1785, PR 1817 |
| 6 | Load combinations with their factors | bracket | #1779, PR 1793 |
| 7 | Limits and use for every load case in one table: stress, deflection, slope, safety | both | #1783, PR 1807 |
| 8 | Bolts with preload | bracket, post | #882, PR 1736, #1784, PR 1864 |
| 9 | Press fits | shaft | #1780, PR 1799 |
| 10 | A report made from the model | both | #1732, PR 1898 |
| 11 | The force on a cut through the part | bracket | PR 2215 |
| 12 | Fatigue data as standards and textbooks give them: stress range, partial factor, surface, size, notch | both | damage below the knee: #1901, PR 2096; the rest: a prototype on the fork branch `claude/fatigue-data`, not offered yet |
| 13 | Critical speed with the gyroscopic effect | shaft | #1790, PR 1805 |
| 14 | Buckling and section class rules of the standard | bracket | no issue |

Only 14 has nobody working on it. Most of the distance is review and merging, not new work.

**The meshing route** (from the post job): import, check, absorb, mesh in bricks and join the parts all worked, and
every number agreed with the hand calculation. What slowed a user down or could mislead, the most important first:

| | Gap | Covered by |
|---|---|---|
| 1 | Small details of a STEP file cannot be removed: Propose Defeaturing finds nothing without a feature tree, only Absorb Faces (for meshing) helps | #1903, PR 1914, 1933, 1936, 1949 |
| 2 | A finer brick mesh is refused by the solver's memory limit; the way round, *Max factor entries* under Advanced, is hard to find | #883, #411; the meshing guide's size section |
| 3 | Absorb Faces from the check says "run geometry.check first" after a check that ran and found nothing | no issue |
| 4 | Save Image draws a contour without its colour scale | #935, PR 1675 |
| 5 | A tie's symbols cover its whole main face, not the part the other body touches | no issue |
| 6 | Find Bonds finds touching parts, but bonds work only in the grid solve; for a mesh, Partitioned Mesh ties or merges the parts itself | no issue |
