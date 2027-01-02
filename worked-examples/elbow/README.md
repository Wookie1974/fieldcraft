# Pipe elbows: how soft, how much stressed, how fine the mesh

> **In the official release v0.11.0:** ✔ works as written. One size run again, same numbers. [All pages](../release.md)

An elbow goes oval when it is bent. So it is several times softer than a straight pipe and several times more stressed. Piping programs put in two factors for that. This page asks whether FieldCraft finds them by itself, in shells and in solids. 1 January 2027, develop. AI-assisted.

**Yes.** The softness of a bend is within 2 % of the theory in solids and within 3 % in shells, and the largest stress within 6 % of strain gauges on a real elbow. **Shells are enough** up to a wall of about a sixth of the pipe's radius; for thicker walls take solids.

**What you need:** 48 elements round the pipe and 36 along a bend of 90 degrees for the stress. For the softness alone 24 and 18 do.

**It is no check to a piping code.** The factors below were read in reports of the 1970s and 80s that quote the code of their time. We did not have today's codes.

## The five elbows

All 90 degrees, with straight pipes of five diameters at both ends. h = wall × bend radius / pipe radius².

| | Pipe | Bend radius | h |
|---|---|---|---|
| A, large and thin | 609.6 × 9.53 mm | 914 mm | 0.10 |
| B, short radius | 323.9 × 9.53 mm | 305 mm | 0.12 |
| C, the one with strain gauges | 272 × 9.91 mm | 381 mm | 0.22 |
| D, thick | 114.3 × 8.56 mm | 152 mm | 0.47 |
| E, very thick | 60.3 × 8.74 mm | 76 mm | 1.00 |

## 1. Against strain gauges: elbow C

Oak Ridge machined this elbow round and true and measured the stress half-way round the bend, inside and outside the wall. Multiples of moment / (π r² t):

| | Measured | Shells, 48 × 36 | Solids, 32 × 24 |
|---|---|---|---|
| Bent in its plane: round the pipe, inside | 5.45 ¹ | 5.11 (64 × 48: 5.19) | 5.06 (48 × 40: 5.28) |
| Bent out of its plane: round the pipe, inside | 3.15 and 3.12 | 3.07 | 3.10 |
| round the pipe, outside | 2.49 and 2.65 | 2.65 | 2.79 |
| along the pipe, outside | 2.75 | 2.85 | 2.80 |
| along the pipe, inside | 1.4 | 1.48 | 1.46 |
| largest of all, at the middle | 3.24 | 3.17 | 3.22 |

¹ The gauge nearest to the peak had failed. Another table of the same report has 5.40.

**Out of plane the largest stress is not at the middle** but at about 63 of the 90 degrees, towards the loaded end: 3.4.

## 2. Softness

How many times softer than a straight pipe of the same length, as a multiple of 1/h:

| | A | B | C | D | E |
|---|---|---|---|---|---|
| **Bend without ends**, theory (Rodabaugh and George) | 1.65 | 1.65 | 1.65 | 1.57 | 1.65 |
| FieldCraft, shells | 1.65 | 1.66 | 1.66 | 1.62 | **1.79** |
| FieldCraft, solids | 1.63 | 1.64 | 1.64 | 1.58 | 1.68 |
| **90 degrees with pipes**, in plane, shells | 1.50 | 1.45 | 1.46 | 1.42 | 1.65 |
| in plane, solids | 1.48 | 1.44 | 1.45 | 1.38 | 1.54 |
| out of plane, shells | 1.38 | 1.27 | 1.34 | 1.31 | 1.57 |
| out of plane, solids | 1.37 | 1.26 | 1.33 | 1.27 | 1.44 |
| *Rule in the reports, both ways* | *1.65* | *1.65* | *1.65* | *1.65* | *1.65* |

- **The pipes beside it hold a real elbow back.** Elbows A to D are 9 to 16 % less soft in their plane than the rule says, and 16 to 24 % out of it. A piping program with the plain rule gives anchor forces that are a little too low, in our [pipe job](../job-pipe/README.md) by 3 to 5 %.
- A later report proposes 1.30 / h in plane and 1.25 / h out of plane for 90 degrees. They were drawn from another program's results, on coarse meshes with shorter pipes, so we do not take them as a measure. Ours are softer: 1.4 to 1.5 in plane, 1.3 to 1.4 out of plane.

## 3. Stress

Largest stress round the pipe, multiples of moment / (π r² t), finest mesh:

| | A | B | C | D | E |
|---|---|---|---|---|---|
| In plane, shells | 9.00 | 7.62 | 5.19 | 3.06 | 1.76 |
| In plane, solids | 8.92 | 7.78 | 5.28 | 3.12 | 1.73 |
| *Rule 1.95 / h^⅔* | *9.25* | *8.13* | *5.36* | *3.24* | *1.95* |
| Out of plane, shells | 5.43 | 4.53 | 3.41 | 2.27 | 1.36 |
| Out of plane, solids | 5.33 | 4.65 | 3.45 | 2.26 | 1.28 |
| *Rule 1.71 / h^0.53* | *5.89* | *5.32* | *3.82* | *2.56* | *1.71* |

The rules are on the safe side everywhere, by 2 to 7 % in plane where the wall is not very thick, and by 8 to 17 % out of plane. In E the stress *along* the pipe is the largest, 2.0 in plane and 1.8 out of plane, a little above the rules.

## 4. Pressure alone

Round stress at the middle of the bend, multiples of pressure × inner radius / wall. Theory: a ring-shaped tube without bending (Lorenz 1910).

| Elbow C | Theory | Shells | Solids |
|---|---|---|---|
| inner side of the bend | 1.26 | 1.23 | 1.28 |
| top and bottom | 1.00 | 1.00 | 1.01 |
| outer side | 0.87 | 0.86 | 0.88 |

The other four: solids within 4 %, shells within 5 %. At the inner side of the short elbow B it is 1.5.

**A real elbow is never quite round, and that matters more than the mesh.** Oak Ridge flattened one by 5 %: its wall bent, with 2.3 times the simple stress on top of it. Put the real shape in when you know it.

## 5. Pressure and bending together

Pressure rounds the pipe and so makes the elbow stiffer. Only solids can show it today, in a *Nonlinear static* step with *Nonlinear geometry*. Bend without ends, times softer than a straight pipe, in theory (between the lines of the report's table) / FieldCraft; ψ = pressure × bend radius² / (E × radius × wall):

| ψ | C | pressure in C |
|---|---|---|
| 0 | 7.52 / 7.40 | 0 |
| 0.002 | 7.06 / 6.90 | 3.6 MPa |
| 0.008 | 6.01 / 5.76 | 14.5 MPa |
| 0.032 | 3.99 / 3.65 | 58 MPa |

With pipes and lids, at the 9 MPa of the test, elbow C gets 13 % stiffer and has 15 % less bending stress. The simple theory says 14 % stiffer. **The strain gauges did not see the relief:** 5.40 without and 5.70 with pressure. The report calls that an open question. So do not count on it.

**A trap.** Put the force on a closed end as a *Force*, and it keeps its direction when the pipe moves. At 9 MPa it then holds the pipe back like a rope: 2.9 times softer came out instead of 5.5. The real force turns with the lid. Model the lid and put the pressure on it, or leave *Nonlinear geometry* off.

## How fine?

Error against the finest mesh, elbows A to D:

| Shells round × along 90 degrees | Softness | Largest stress in plane |
|---|---|---|
| 16 × 12 | −4 to −10 % | **−19 to −38 %** |
| 24 × 18 | −2 to −4 % | −10 to −20 % |
| 32 × 24 | −1 to −2 % | −4 to −12 % |
| **48 × 36** | less than 1 % | −1 to −4 % |

| Solids (hex20), one through the wall | Softness | Largest stress in plane |
|---|---|---|
| 16 × 10 | −4 to **−40 %** | −9 to **−61 %** |
| 24 × 16 | −1 to −14 % | −4 to −26 % |
| 32 × 24 | 0 to −5 % | −1 to −9 % |

Measured against 48 × 40. For a large thin pipe take that, or shells.

- **All errors are on the unsafe side for the stress,** and the thinnest pipe is the worst. Nothing warns.
- The pipes beside the elbow need short elements too, about as long as wide near it; long shells are [far too stiff](../job-pipe/README.md#two-traps).
- More elements through the wall or along the bend change nothing: what counts is the number round the pipe.

## Where it can be used

| | |
|---|---|
| Softness of an elbow for a beam model of a pipe | yes. Put it into the beam model as a [softer piece](../job-pipe/README.md#step-1-by-hand) |
| Stress from bending, for a judgement by stress | yes, with 48 elements round the pipe |
| Pressure, round elbow | yes |
| Walls thicker than about a fifth of the radius | solids; shells are 9 % too soft for elbow E |
| Fatigue or a limit of a piping code | not by this alone: the codes' factors contain the weld and the scatter of tests |
| Yielding, collapse | not tried |
| Bends of 45 or 180 degrees, flanges beside the elbow, an oval or uneven wall | not tried |

## What we could not check

- **Today's piping codes.** The rules 1.65 / h and 1.95 / h^⅔ stand in the reports as part of the code of 1978. The factor 0.9 / h^⅔ in the [pipe job](../job-pipe/README.md) is from memory. How today's codes count pressure in the softness: not seen.
- Any **measured softness.** The reports we could open give stresses only, so the softness rests on theory.
- The inside stress at the peak of elbow C, where the gauge had failed.

## Sources, all open

- [ORNL/TM-8845](https://www.osti.gov/biblio/5565183) (1984), strain gauges: tables 2.1, 4.2, 4.3 and 4.5 to 4.7.
- [ORNL-TM-3658](https://www.osti.gov/biblio/4666852) (1972), Dodge and Moore: theory for bends without ends after Rodabaugh and George, table 1.
- [ORNL/Sub-2913/7](https://www.osti.gov/biblio/6768250) (1978), Rodabaugh, Iskander and Moore: the rules for 90 degrees with pipes.

## Run it

Set `FC` to the command line tool. `python3 elbow.py ME1 shell na=48 ne=36` for one model, `study.py ME1` for one elbow in all meshes, `pressure.py alone ME1`, `pressure.py endless ME1` and `pressure.py ME1` for the pressure. The names of the elbows A to E are `thin24`, `short12`, `ME1`, `heavy4`, `thick2`.
