# Job: a fan on a console, from 20 to 50 turns a second

> **In the official release v0.11.0:** ✔ works as written. Same numbers. [All pages](../release.md)

*Example report, written as for a client. The parts and the loads are ours. FieldCraft develop f849ffb0 (1 January 2027); no pull request is needed. AI-assisted. It shows a way of working; it does not replace a check by the engineer who signs.*

## Result

**The 20 mm plate is not fit for the speed range. Take 35 mm.** At about 1,850 turns a minute the fan would shake more than 20 times harder than allowed. At the old fixed speed of 1,480 nobody noticed.

| | 20 mm | **35 mm** | 40 mm |
|---|---|---|---|
| First natural frequency | 30.8 Hz, in the middle of the range | **70.6 Hz** | 85.9 Hz |
| Worst shaking, 20 to 50 Hz | 104 mm/s at 30.8 Hz | **3.3 mm/s** at 50 Hz | 1.7 mm/s |
| Limit asked for by the client | 4.5 mm/s | 4.5 mm/s | 4.5 mm/s |
| Stress swing at the wall | 31 MPa | 1.2 MPa | |

A 30 mm plate is not enough: 12.5 mm/s at 50 Hz, as its 56 Hz are too close.

**The console:** a steel plate 300 mm long and 200 mm wide between the wall and the fan. The fan has 30 kg and 0.30 kg m², its centre 75 mm beyond the plate's end and 140 mm above its middle. It is out of balance by 0.6 kg mm, so it pulls with 21 N at 30 Hz and 59 N at 50 Hz, turning round.
The steel's own damping is taken as 1 % of critical (loss factor 0.02).

**What can be signed:** the frequencies, and the shaking away from 30.8 Hz.

**What cannot be signed:** the height of the peak itself. It is set by the damping alone, and 0.02 is our guess: half of it doubles the 104 mm/s. Also not checked: the wall, the weld at the wall, the bolts, and rubber mounts.

![Shaking over the speed range](curve.svg)

## Step 1: is the method right?

The console by hand is a beam that bends, shears and has its own mass, with the fan as a stiff body on its end. That has an exact answer at every frequency (`hand.py`). For a fair comparison the steel does not contract sideways here (Poisson's ratio 0), as in a beam.

| | By hand | FieldCraft |
|---|---|---|
| First frequency | 30.080 Hz | 30.082 Hz |
| Up and down at 20 Hz | 0.01202 mm | 0.01202 mm |
| at 30 Hz, beside the peak | 0.7278 mm | 0.7270 mm |
| at 40 Hz | 0.03479 mm | 0.03479 mm |
| at 50 Hz | 0.02363 mm | 0.02363 mm |

Largest difference 0.1 %. With the real steel the plate is 2.5 % stiffer, since a wide plate cannot bend sideways at the wall: 30.84 Hz, and 30.79 with half the element size.

## Step 2: what helps

**A thicker plate** moves the resonance out of the range. From 25 to 40 mm the frequency grows from 43 to 86 Hz.

**A weight on a spring** is the usual cure for a machine that is already there. Den Hartog's rule (*Mechanical Vibrations*) gives the best spring and damper for a block of a tenth of the moving mass: 4.55 kg at 28.0 Hz. The peaks should then be 4.58 times the still movement. FieldCraft has 4.61 and 4.67. But:

| With the block | |
|---|---|
| Worst shaking near 31 Hz | 11 mm/s instead of 104 |
| At 50 Hz | 5.7 mm/s |

**It does not meet 4.5 mm/s, and no better block would.** Above its resonance a soft machine shakes by its imbalance over its mass, whatever it stands on: 4.4 mm/s at 50 Hz for 30 kg, even if it floated. Only a stiffer plate, more mass or better balancing helps there.

## What the program does not do

- **No stress after a harmonic step.** It gives movements only. We took the fan's force of inertia from them (mass × movement × (2π f)²) and put it on a *static* step, once in step with the load and once a quarter turn later. At 60 mm from the wall that is 27.7 MPa, by hand 27.2.
- **The load is the same at every frequency.** An imbalance grows with the square of the speed. We solved for 1 N and multiplied each point by hand.

**Both are written, on our own branch `claude/harmonic-stress`** (not handed in yet). The new button *Harmonic Stress* gives the largest stress over the whole cycle at every speed, and a load of the step can grow with the speed squared. So one sweep answers the client's question:

| | FieldCraft, new branch | By hand |
|---|---|---|
| Bending stress per newton at the resonance, 30.08 Hz, 25 / 100 / 200 mm from the wall, without sideways contraction | 1.3799 / 1.1532 / 0.8539 | 1.3799 / 1.1532 / 0.8539 |
| The same at 10 to 50 Hz | within 0.02 % | |
| 20 mm plate, real steel, 60 mm from the wall: the worst | 27.8 MPa at 30.75 Hz | 27.3 |
| 35 mm plate, same place: the worst | 1.00 MPa at 50 Hz | 1.05 |

![Stress over the speed](stress-curve.svg)

*60 mm from the wall, without sideways contraction in both, so that the dots are the exact answer. The 20 mm plate peaks at its resonance, the 35 mm plate hardly notices. `curve.py` draws it.*

![Stress at the resonance](stress-peak.png)

*The 20 mm plate at 30.75 turns a second, real steel: the largest stress over the whole cycle, not at one moment.*

The last two hand values leave out that a wide plate is stiffer at the wall. A stress from a dead weight comes on top.

## Two ways to a wrong answer without a word

| What we did | What came out | |
|---|---|---|
| The elements the program starts with (hex8) | 39.5 Hz instead of 30.8, 28 % too high. A fan at 1,850 would be called safe | [case 1](../trust/silent.md) |
| 7 speeds between 20 and 50 Hz | worst shaking 33 mm/s instead of 104 | [case 20](../trust/silent.md) |

Our pull requests 2202 and 2212 warn of both, with the right numbers: "at least 28 % higher" and "steps over a resonance near 30.83 Hz".

## Run it

`python3 hand.py`, `job.py`, `more.py`, `picture.py`. Set `FC` to the command line tool. About three minutes. `stress.py` needs a tool built from `claude/harmonic-stress`, and takes two.
