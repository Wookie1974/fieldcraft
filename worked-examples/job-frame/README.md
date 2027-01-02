# Job: a frame under a motor and pump, with all its load combinations

> **In the official release v0.11.0:** ✔ works as written. Same numbers. [All pages](../release.md)

*Example report, written as for a client. The frame, the machine and the loads are ours. FieldCraft develop 816c2382 (December 2026), without our open pull requests. AI-assisted.
It shows a way of working; it does not replace a check by the engineer who signs.*

> **Not checked against the standards:** the load factors (EN 1990), the 0.8 g and 0.5 g for road transport (EN 12195-1, as quoted [on this page](https://sicurezzadelcarico.it/index.php/en/laws-regulations/technical-standards/en-12195-1/)), the extra 1.35 on transport and the factor 1.0 for the emergency stop. Look them up before anybody signs: [list](../code-values.md).

## Result

**Do not build the frame on four feet. Put four more feet right under the two cross members that carry the machine. Then it is strong enough and does not shake.**

| | Allowed | Four feet, first proposal | Eight feet |
|---|---|---|---|
| Natural frequencies, the lowest three | not between 19.8 and 29.6 Hz (running speed 24.7 Hz ± 20 %) | 17, **27, 27** Hz | 55, 56, 117 Hz |
| The same if the feet hold less well than assumed | | 15, **20, 24** Hz | 51, 53, 104 Hz |
| Highest stress, emergency stop | 235 MPa | **239** MPa | 145 MPa |
| Highest stress, transport | 235 MPa | 200 MPa | 111 MPa |
| Machine moves in operation | our own limit 0.5 mm | 0.4 mm | 0.03 mm |

- **A thicker tube is the wrong cure.** With 100 × 100 × 5 mm instead of 80 × 80 × 4 mm the sideways swing goes up from 17 to 23 Hz, or 26 Hz with pads as wide as the tube: right at the running speed. The frame weighs half as much again and shakes more.
- **The feet decide, not the tube.** With four feet the rails bend between them. With eight the load goes straight down.
- **Anchor the four feet under the machine.** In an emergency stop one of them is pulled up with 2.6 kN and another is pushed sideways with 8 kN.
- **All eight feet have to touch the floor.** Pack or grout them after setting up. If only the four under the machine touch, that is enough too: the frequencies stay the same.

**The tubes as members, added on 1 January 2027.** The frame drawn with beams ([`members.py`](members.py)), every combination, each tube against the [sheet for hollow sections](../steel/README.md#square-rectangular-and-round-tubes):

| Use, at most 1 is allowed | Four feet | Eight feet |
|---|---|---|
| Rails | 0.33 | 0.03 |
| Cross members | 0.19 | 0.17 |

So the tubes themselves are far from their limit. The 145 and 239 MPa above are local, in the wall beside a pad or a foot. That is why a thicker tube does not help, and the recommendation stays.

**The client has to confirm:** the pipe force of 3 kN, five times the running torque and 8 kN along the shaft in an emergency stop, the machine's centre 450 mm above the frame, and a stiff concrete floor.

**Not finished:** fatigue from the running machine (its unbalance is not known), the bolts of the machine and of the anchors, lifting by crane, and earthquake.

![The frame on four feet swings sideways](sideways.png)

*The first proposal in its slowest swing, 17 Hz, drawn far too large.*

## The frame and the loads

Two rails 2 m long, 800 mm apart, and four cross members, square tube 80 × 80 × 4 mm, S235, 66 kg. The motor and pump weigh 800 kg, 75 kW at 1,480 turns a minute, and stand on four pads of 57 × 57 mm on the two middle cross members.

| Load | Value |
|---|---|
| Weight | 8.5 kN with the frame |
| Operation | torque 484 N m, pipes push 3 kN sideways, both ways |
| Emergency stop | torque 2,420 N m, 8 kN along the shaft, both ways |
| Transport by road | 0.8 g along, 0.5 g across, both ways, with the weight |

**All combinations, eight feet.** Each was solved as a step of its own. Largest stress of both faces of every wall; forces of the worst foot.

| Combination | Stress, MPa | Foot pushed down, kN | Foot pulled up, kN |
|---|---|---|---|
| 1.35 weight ± 1.5 operation | 74 | 3.9 | – |
| 1.0 weight ± 1.5 operation | 62 | 3.2 | – |
| weight ± stop torque ± push along the shaft (four) | **145** | **6.7** | **2.6** |
| 1.35 (weight ± 0.8 g along) | 111 | 5.9 | 0.4 |
| 1.35 (weight ± 0.5 g across) | 97 | 4.7 | – |
| weight + operation, no factors | 53 | 2.8 | – |

![Emergency stop on eight feet](stop.png)

*Emergency stop on eight feet. The highest stress is beside one pad of the machine, in the wall of the tube.*

## How far the numbers can be trusted

| | By hand | FieldCraft |
|---|---|---|
| Sum of the foot forces against the loads, every combination | equal | equal |
| Up and down on four feet, feet that hold the rails | 30 Hz | 27 Hz (the tube walls give way too) |
| Emergency stop, four feet under the machine: most pushed, most pulled | 7.2 kN down, 2.9 kN up | 6.7 down, 2.6 up (the end feet help) |
| Five combinations added up from single loads, every stress in every element | equal | equal to 10⁻¹⁰ MPa |

- **The highest stress is not final.** It sits at the edge of a pad, which is rigid in the model, and grows with a finer mesh: 89, 115, 145 MPa with elements of 10, 6 and 5 mm. That does no harm. A pad presses with 8 kN; by hand (yield lines) the wall carries 53 kN.
- **The edge of a held foot is left out** of the stresses above, because the peak there has no limit either. On four feet it was 311 MPa and rising.
- **Welds:** a fillet weld with a throat of 4 mm all round is as strong as the 4 mm wall (by hand 3.7 mm; the rule is unchecked).

Flat shells (quad4), 67,560 nodes, a few seconds a step. `job.py` does all combinations, `hand.py` the hand calculation, `members.py` the check of the tubes, `picture.py` the pictures. Variants are set from outside, for example `FEET=150,700,1300,1850 python3 job.py 16`.

## What had to be done outside FieldCraft

| | What | How much work | Who closes it |
|---|---|---|---|
| 1 | Multiply every load by its factor and sign | 28 loads typed for 12 combinations, where 7 single loads would do. One wrong sign goes unnoticed | [PR 1793](https://github.com/tangency-labs/fieldcraft/pull/1793) by maxwxyz: named combinations of solved steps. Changes asked for |
| 2 | Find the worst combination and the place | a script over all elements and both faces | half: [PR 1670](https://github.com/tangency-labs/fieldcraft/pull/1670) by AXKore. It gives the worst value and its step, but **for the top face only**, and has to be rebased |
| 3 | The largest stress of a step | **the program shows too little:** 129 MPa for the emergency stop on four feet with 10 mm elements, 155 beside the pad. It leaves out the underside and averages between elements | our [PR 1940](https://github.com/tangency-labs/fieldcraft/pull/1940) for the underside |
| 4 | Compare with the limits, one line for each combination | by hand | our [PR 1807](https://github.com/tangency-labs/fieldcraft/pull/1807), waits for a maintainer. It does not take named combinations yet |
| 5 | Keep the natural frequencies away from the running speed | by hand | PR 1807 has a lowest or highest frequency, but not "outside this range" |
| 6 | Foot forces of all combinations in one table, largest and smallest | a script | ours, see below |
| 7 | Compare designs: four or eight feet, three tubes | a script that builds the model again each time | partly [PR 1709](https://github.com/tangency-labs/fieldcraft/pull/1709) by smathles, see below |
| 8 | The report itself | all of this page | [PR 1898](https://github.com/tangency-labs/fieldcraft/pull/1898) by AXKore: tables of the model, the steps, support forces and pictures. Changes asked for. The judgement on top stays with the engineer |
| 9 | A colour scale in the picture | missing above | [PR 1675](https://github.com/tangency-labs/fieldcraft/pull/1675) by AXKore. Changes asked for |

## The same job with our prototype

The missing pieces that are ours are built on a fork branch, [`claude/load-case-tools`](https://github.com/Wookie1974/fieldcraft/tree/claude/load-case-tools), on top of all our open pull requests. There is no pull request for them yet; they build on others that are still open. `limits.py` does the job with them:

```
Resonance Modes   not_met     2.59 of    4.93 Hz   margin  -0.47   mode 2
Strength  Stoppp  met       128.69 of  235.00 MPa  margin   0.83   top
Strength  Typ     met       101.24 of  235.00 MPa  margin   1.32   bottom
```

| | Then |
|---|---|
| 2, 3, 4 | **gone.** A limit is checked in every combination, on both faces of each shell, and the row names the place and the face. The value is still the average of the elements at a node: 129 MPa where a single element has 155 |
| 5 | **gone.** The distance of the nearest natural frequency from the running speed is a limit of its own. If the step has too few modes to know, it says so instead of passing |
| 6 | **gone.** One table with the forces of every foot in every combination, and the largest and smallest with the step that gives them |
| 1, 8, 9 | wait for PRs 1793, 1898 and 1675. Limits for named combinations are the one piece we have only planned, because they need the code of 1793 |
| 7 | stays. [PR 1709](https://github.com/tangency-labs/fieldcraft/pull/1709) by smathles runs a model over the values of one input, such as a wall thickness. It does not move feet or change the shape |

**So four of the nine steps remain, and one once those three pull requests are merged.**
