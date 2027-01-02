# What each job ran into

The long list behind [How close is FieldCraft to professional use?](gaps.md), job by job. December 2026 and 1 January 2027. AI-assisted.

**From the bolted joint (nonlinear)**, the most important first. The [hanger](job-bolt/README.md) could not be done on develop at all.

| | Gap | Covered by |
|---|---|---|
| 1 | Contact with friction stops at load 0 in a tightened joint: 0 of 8 single bolt models solve on develop, 8 of 8 with our PRs | #2018, #2151, #2168; PRs 2140, 2153, 2169, 2183 |
| 2 | Friction with large displacements stops early, even for one block pressed on another. PR 2169 now cures that simple case. A joint with several surfaces still stops while it is tightened | #2168: cause known, the cure is a choice for the maintainers; PR 2169 |
| 3 | Tighten a bolt to a force. Today: cool the shank with a made-up expansion and correct until the force fits | #882, PR 1736 (from another contributor, not tried) |
| 4 | A step says nothing when a tightening load was left out, when a joint has slipped, or when parts pass through each other | #2274 |
| 5 | The largest stress shown lies above what the material can carry (1,207 MPa at a yield stress of 900) | PR 2225 |

**From the bracket on a truck (vibration)**, the most important first. The [job](job-truck/README.md) can be done on develop, and what the program computes is right. These parts had to be done beside it:

| | Gap | Covered by |
|---|---|---|
| 1 | Life under random vibration | #1880, PR 2036 (from another contributor) |
| 2 | A vibration table typed without its unit is read in mm/s². The stress is then 10,000 times too small, and nothing is said | PR 2100 warns, and shows the input in g; PR 2111 names the units in the form |
| 3 | The table does not reach the first natural frequency (4 MPa instead of 17). Nothing is said | PR 2100 warns |
| 4 | A load that changes over time in a linear dynamic step, such as a half sine shock | asked for in #1309, the first version came without it; shock spectra are PR 1744 (from another contributor) |
| 5 | How many g a point feels | PR 1748 (from another contributor) |
| 6 | The movement of a reference point, here the box, in *Random Vibration* | no issue |

**From the arm between hot and cold (heat and stress)**: the [job](job-hot-arm/README.md) works on develop, all in one step.

| | Gap | Covered by |
|---|---|---|
| 1 | The temperature at which a part was built, left empty, is 0 °C, not 20. The force came out 59 % too high, and nothing is said | #2217, a question to the maintainers |
| 2 | Steel properties that change with temperature | #1787, PR 1816 |
| 3 | A hot wall that grows together with its bolts has to be typed in line by line | no issue |
| 4 | *Save Image* draws all load and support arrows over the picture | no issue |

**From the lifting lug (contact and yielding)**: with our open pull requests the [job](job-lug/README.md) solves in seconds to minutes. On develop only when the pin is moved instead of pushed.

| | Gap | Covered by |
|---|---|---|
| 1 | A pin in a larger hole touches along one line, and a step with a force on the pin is refused | PR 2153 |
| 2 | *Bearing load* refuses half a hole, so a model cut along its middle line cannot use it | no issue |
| 3 | The angle of the pull, the weld and the number of lifts have to be checked by hand | see 4, 9 and 12 [there](gaps.md) |

**From the hub on a shaft (press fit and friction)**: the [job](job-hub/README.md) needs our open pull requests as soon as there is friction.

| | Gap | Covered by |
|---|---|---|
| 1 | The fit alone solves on develop, the fit with friction does not | PRs 2140, 2153 |
| 2 | An interference cannot be typed in | #1780, PR 1799 |
| 3 | Contact in an axisymmetric slice takes linear elements only, and a slice cannot be turned in a nonlinear step | no issue |

**From the shelf under a shock**: the [job](job-shock/README.md) works on develop.

| | Gap | Covered by |
|---|---|---|
| 1 | The stress shown by an implicit dynamic step | #2349, PR 2350 |
| 2 | A load that follows a pulse in an implicit dynamic step | #1309, PR 1634 |
| 3 | An explicit step takes no reference points or couplings, so a device has to be modelled as a block | known limit, the manual says so |

**From the snap-fit hook (large movements, sliding, friction)**: the [job](job-clip/README.md) needs our open pull requests for its friction.

| | Gap | Covered by |
|---|---|---|
| 1 | A nonlinear step set to small movements lets a part slide and turn as far as it likes, with a wrong force and no word: 61 N that never falls, where 90 N and a snap are right | #2203 |
| 2 | A round edge on a soft thin part needs a softer contact (*Penalty scale* 0.05), and the message does not say so | no issue |

**From the hydraulic cylinder (pressure, yielding, life)**: the [job](job-cylinder/README.md) works on develop, in seconds per run, within 1 % of the exact solutions.

- The pressure at which the part gives way is the one at which the step stops, and has to be read from an error message.
- With *Nonlinear geometry* off the step goes on past that pressure and ends normally, with movements of metres (#2203).
- After unloading it warned of a difference between loads and reactions that is only rounding (PR 2001 cures it).

**From the hot pipe**: the [job](job-pipe/README.md) works on develop, in seconds per run.

- Beams and shells take no thermal strain (said; PR 1674 of another contributor). For an even temperature the anchor can be moved instead.
- The elbow has to be modelled in shells, and joined to the beams by reference points.

**From the tank (thin shells)**: the [job](job-tank/README.md) works on develop, in seconds per run, within 1 to 2 % of the formulas.

| | Gap | Covered by |
|---|---|---|
| 1 | Large movements and dents in shells | #1307, PR 1682 |
| 2 | A coarse mesh gives a buckling load far too high, and nothing is said | PR 2279 warns |
| 3 | A pressure that follows a formula round the tank took 90 separate loads | no issue |

**From the fan on a console**: the [job](job-fan/README.md) works on develop, in seconds per run, within 0.1 % of an exact solution.

- A harmonic step gives no stress. It was taken from two static steps with the force of inertia.
- A load cannot grow with the square of the speed, as an imbalance does. Each point was multiplied by hand.

**From the [motor bracket](job-motor/README.md)** (2 January, official release):

- No fatigue in the release. Half the difference between two load cases, by script, then a published curve by hand.
- The bolts of the foot: held, or held with the floor as well. The two enclose the truth; contact with tightened bolts would give it.
- A flange that gives way is refused on 68,000 nodes: *couplings tie too many nodes together*.
- Three quarters of the computing time is meshing, because of steps 1 mm deep.

**From the [column foot](job-foot/README.md)** (2 January):

- Plate and concrete only touch at the start: "the model can move without straining". PR 2153 cures it, after #2065 and #2140. Without friction, two soft springs do it today.
- An anchor as a spring pushes as well as it pulls. It was left out on the side that is pressed.
- A spring or its point cannot be tightened beforehand.
- The force of a spring to the ground is missing from the reaction sums (#1994, our draft 1995). It was worked out from how far its point moved.
- Glued instead of touching, the anchors carry 6 kN instead of 279. Nothing says that a glued face is pulled.
