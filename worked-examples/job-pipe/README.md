# Job: a hot pipe with an elbow

> **In the official release v0.11.0:** ✔ works as written. Same numbers. [All pages](../release.md)

*Example report, written as for a client. The pipe is ours. FieldCraft with all our open pull requests, branch [`claude/all-ready-check`](https://github.com/Wookie1974/fieldcraft/tree/claude/all-ready-check) (1 January 2027). AI-assisted.
It shows a way of working; it does not replace a check by the engineer who signs, and it is no check to a piping code.*

## Result

**The anchors get 3.1 kN and 8 kN m, a quarter less than a plain beam model says. The elbow gets 130 MPa, nearly three times as much as it says.** An elbow is no piece of bent bar: its round section goes oval, so it bends six times as easily and is stressed four times as much.

| Heated from 20 to 200 °C | Beams only | Beams, with the elbow in shells | By hand, with the piping codes' factor |
|---|---|---|---|
| Force on the far anchor, across and along | 4,017 and 2,007 N | **3,068 and 1,363 N** | 2,965 and 1,295 N |
| Moment there | 9.17 kN m | **7.99 kN m** | 7.85 kN m |
| Largest bending moment in the elbow | 6.5 kN m | **4.0 kN m** | 3.8 kN m |
| Largest stress in the elbow | 47 MPa | **126 to 131 MPa**, inside, round the pipe | 61 MPa as a range for the codes' limit ¹ |

**What can be signed:** the anchor loads, within 4 %. The stress in the elbow, within about 5 %: the same way of modelling agrees with strain gauges on a real elbow.

**What cannot:** the check to a piping code. Pressure, weight and supports are left out here, and FieldCraft has no piping rules.

¹ The codes' factor 2.27 is made for fatigue and is half of the real peak by intention. The two numbers do not contradict each other.

Pipe 168.3 × 7.11 mm (6 inch, schedule 40), elbow radius 228.6 mm, legs of 6 and 4 m, both ends clamped. Steel, 203,000 MPa, expansion 1.2 × 10⁻⁵.

## Step 1: by hand

Cut the pipe at the far anchor, let it grow, and ask which force and moment bring its end back. [`hand.py`](hand.py) does it for any softness k of the elbow. With k = 1 it is a plain frame. The codes use k = 1.65/h = 6.6, where h = wall × bend radius / pipe radius² = 0.25
(von Kármán 1911).

| Far anchor | By hand | FieldCraft, beams |
|---|---|---|
| k = 1 | 4,016 and 2,006 N, 9.169 kN m | 4,017 and 2,007 N, 9.170 kN m |
| k = 6.6, put in as an elbow section 6.6 times softer | 2,965 and 1,295 N, 7.852 kN m | 2,967 and 1,296 N, 7.855 kN m |

## Step 2: is a shell elbow right? A measured one

Oak Ridge National Laboratory put strain gauges on a machined 10 inch elbow with pipe stubs, model ME-1, and bent it. Stress round the pipe, in multiples of moment / section modulus:

| Quads round and along the elbow | Mid-elbow, inside | End of the elbow, outside |
|---|---|---|
| 32 × 24 | 4.82 | 2.23 |
| 48 × 36 | 5.12 | 2.28 |
| 72 × 54 | 5.19 | 2.32 |
| **Measured** | **5.45** | **2.18** |
| Theory of an endless bend | 5.66 | |

FieldCraft is 5 % below the gauges inside and 6 % above them at the end. The report calls its own inside value less certain, as the gauge at the peak had failed.

## Step 3: the whole pipe

Beams for the legs, shells for the elbow and 500 mm of pipe on each side, joined by a reference point at each end.

| Quads round and along the elbow | Far anchor | Largest stress in the elbow |
|---|---|---|
| 16 × 12 | 3,090 and 1,378 N | 96 MPa |
| 24 × 18 | 3,076 and 1,369 N | 110 MPa |
| 36 × 28 | 3,070 and 1,365 N | 122 MPa |
| 48 × 36 | 3,068 and 1,363 N | 126 MPa |

[Five elbows in many meshes](../elbow/README.md) say the same. They also show why the hand calculation gives 3 to 5 % less: the codes' factor is for a bend without pipes beside it, and a real elbow is about 12 % less soft.

**The anchor loads are right on any of these meshes; the stress needs the finest.** All in shells, with pieces of the legs 50 mm long, gives the same anchors within 1 % (3,050 and 1,359 N).

## Two traps

**Long shell elements make a pipe far too stiff, without a word.** A straight pipe of 3 m, clamped and pushed at its end ([`stiff.py`](stiff.py)):

| Length of the elements, 21 mm wide | It moves | |
|---|---|---|
| 750 mm | 1.01 mm | 74 % too little |
| 375 mm | 2.26 mm | 41 % too little |
| 188 mm | 3.27 mm | 14 % too little |
| 94 mm | 3.69 mm | 3 % too little |
| 47 mm | 3.81 mm | right (3.81 by hand) |

The wall at the side of the pipe bends in its own plane, and a `quad4` shell cannot do that; it shears instead. Our first model of this pipe had legs in long shells and put 10 % too much on the anchors. It is [case 68](../trust/silent.md) of the silent errors. [PR 2202](https://github.com/tangency-labs/fieldcraft/pull/2202) now warns.

**Heat does nothing to beams and shells.** They take no thermal strain yet. FieldCraft says so, and the result is 0 N. Another contributor's [PR 1674](https://github.com/tangency-labs/fieldcraft/pull/1674) brings it. Until then: a pipe that is warmed evenly keeps its shape and only grows, so
leave it cold and move the far anchor back by what the pipe would have grown (−12.96 and −8.64 mm here). The forces and stresses are the same.

## What got in the way

| | |
|---|---|
| No elbow element, and no softness factor for a bent piece of pipe. A beam model of a pipe is wrong in the elbows, both ways, and nothing says so | no issue; the `general` section with the softer bending is the way round |
| The stress factors and limits of the piping codes | by hand |
| The worst stress is on the inside face of the shell; the picture shows the outside | PR 1956 says so |
| A pure moment as the only load: "loads and reactions differ by 1e-8 (relative 1.0e0)", which is only rounding | found here, cured in [PR 2001](https://github.com/tangency-labs/fieldcraft/pull/2001) |

## Run it

`python3 hand.py`, `test.py`, `job.py`, `stiff.py`. Set `FC` to the command line tool. About three minutes.

Sources: Oak Ridge report [ORNL/TM-8845](https://www.osti.gov/biblio/5565183), *Experimental stress analysis of four machined 10-in. NPS piping elbows with specified geometric distortions*, tables 2.1, 4.3 and 4.4; Th. von Kármán, *Über die Formänderung dünnwandiger Rohre*, 1911; the factors 1.65/h
and 0.9/h^⅔ as the ASME piping codes print them.
