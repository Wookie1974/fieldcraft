# Job: a lifting lug on a shackle pin

*Example report, written as for a client. The lug and the loads are ours, the rules are those of the Eurocodes. FieldCraft develop 816c2382 (December 2026), and where it says so our branch
[`claude/all-ready-check`](https://github.com/Wookie1974/fieldcraft/tree/claude/all-ready-check) with all our open pull requests. AI-assisted. It shows a way of working; it does not replace a check by the engineer who signs.*

## Result

**The lug is strong enough for 10 tonnes, but drill the hole 36.5 mm, not 40.** In a loose hole the pin touches along a narrow line and presses the steel flat, a little more with every lift.

| Check for one lug, straight pull | Limit | Hole 40 mm | Hole 36.5 mm |
|---|---|---|---|
| Strength: pin against plate, 191 kN | 362 kN | 0.53 | 0.53 |
| Strength: plate beside the hole, 191 kN | 580 and 604 kN | 0.33 | 0.32 |
| Steel left behind the pin | 40.5 and 38 mm | 42 mm | 44 mm |
| In service: pin against plate, for a pin that is taken out, 128 kN | 145 kN | 0.88 | 0.88 |
| In service: contact pressure, 128 kN | 862 MPa | **1,382 MPa, 1.6 times too much** | 757 MPa |
| In service: yielding at the hole's edge | small | 2.9 % strain | 0.9 % strain |

**What can be signed:** the strength of the plate for a straight pull of 191 kN. Two ways agree: the design code, and a model that still holds 400 kN after yielding, with the pin moved by 3 mm.

**What cannot be signed yet:** a pull at an angle, the weld to the beam, and how many lifts the lug survives. The edge of the hole sees up to 347 MPa at every lift, so a lug that is used daily needs a fatigue check. The shackle has its own certificate.

![Stress round the hole](lug.png)

*Half the lug, seen from the side, pulled down with 191 kN. Von Mises stress, blue 0 to red 400 MPa. The highest stress is behind the pin, not beside it.*

## The part and its loads

A plate of S355, 20 mm thick and 124 mm wide, with a round end about the hole. The pin of the shackle is 35 mm. Ten tonnes hang on it: 98 kN at rest, 128 kN in service with 1.3 for the crane's jerk, and 191 kN with a further 1.5 for the strength checks. Both
factors are ours; the client's rules may ask for more.

| Value | Source |
|---|---|
| Yield stress 345, strength 470 MPa for this thickness | EN 10025-2, from memory, **unchecked** |
| Bearing, 1.5 t d f_y, and 0.6 t d f_y in service for a pin that is taken out | EN 1993-1-8, as printed in the open paper below, **unchecked** |
| Contact pressure, limit 2.5 f_y, and the steel needed round the hole | EN 1993-1-8, 3.13, from memory, **unchecked**. The pressure formula is the exact one of Hertz, which we worked out again; look up the limit ([list](../code-values.md)) |
| A measured pin joint | Conde, Simões da Silva, Tankova, Simões and Abecasis, [*Design of pin connections between steel members*](https://oa.upm.es/85661/), J. Constr. Steel Res. 201 (2023) 107752 |

## Step 1: is the model right? A measured joint

The paper pulled two pairs of plates on a 36 mm pin until they failed at 628 kN, with strain gauges round the hole. `test2.py` models one of its 10 mm plates.

| Gauge, total load | Measured, millionths | FieldCraft |
|---|---|---|
| 6.5 mm beside the hole, 303 kN | 1,360 | 1,320 |
| 6.5 mm beside the hole, 373 kN | 1,575 | 1,780 |
| 20 mm beside the hole, 303 kN | 710 | 700 |
| 20 mm beside the hole, 440 kN | 1,140 | 1,240 |
| 15 mm behind the pin: begins to yield | about 250 kN | 230 kN |
| 6.5 mm beside the hole, 476 kN | 9,800 | **4,150** |

- **Up to the first yielding the model is right.** The printed curves can be read to about ± 200.
- **After that the test is softer than the model,** so the model is no proof for the load at failure. We do not use it for that.
- **The paper contradicts itself on the yield stress.** Its table says 395 MPa. But when the whole cross-section yields, load divided by area must be the yield stress, and that is 510 kN / 1,691 mm² = 302 MPa. The steel is named S275. The table above uses 302; with
  395 the strains before yielding are nearly the same.

## Step 2: by hand, linear, and with contact

In service, 128 kN, hole 40 mm:

| | Beside the hole | Highest in the plate's edge | Contact pressure |
|---|---|---|---|
| By hand: mean stress | 76 MPa | | 1,293 MPa (Hertz) |
| Linear step, load spread over half the hole | 295 MPa, 3.9 times the mean | the same place | not known |
| With the pin, elastic | 310 MPa, 4.1 times | 347 MPa, 20° nearer to the pin | 1,385 MPa |
| With the pin, yielding | 301 MPa | 328 MPa | 760 MPa, spread wider |

- **The linear step is good enough beside the hole**, within 5 %. It says nothing about the pin's pressure, which decides here, and it puts the highest stress in the wrong place.
- **The contact pressure is 5 % above exact theory** when the plate is held flat as the theory assumes (1,341 to 1,366 MPa, three meshes), and up to 7 % with free faces.
- **Mesh:** 60 and 120 elements round half the hole give the same stresses within 1 %.

## Step 3: more load

| Load | Hole 40: pin moves | plastic strain | Hole 36.5: pin moves | plastic strain |
|---|---|---|---|---|
| 128 kN, service | 0.24 mm | 0.029 | 0.15 mm | 0.009 |
| 191 kN, strength | 0.45 mm | 0.054 | 0.27 mm | 0.027 |
| 300 kN | 1.1 mm | 0.13 | 0.65 mm | 0.070 |
| 400 kN | 3.3 mm | 0.34 | 2.1 mm | 0.21 |

At 400 kN the strain is past the end of our steel curve, so nothing beyond is a result. Small displacements throughout.

## Today's version and ours

| | develop | with our open pull requests |
|---|---|---|
| Linear step | yes | the same numbers |
| Pin pushed by a force, elastic or yielding | **refused**: "the stiffness is singular", in every variant we tried | solves in 2 to 90 seconds |
| Pin moved by a given distance instead | yes | the same numbers |
| The tested joint with both pairs of plates and a free pin | **refused** | starts and follows to 415 kN with a coarse mesh; with a finer one it was too slow to finish |

**On develop the job can be done only by moving the pin** and reading the force. The reason: a round pin in a larger hole touches along one line, and develop does not count that as contact. PR 2153 cures it.

## What got in the way

| | |
|---|---|
| *Bearing load* refuses half a hole, so a model cut along its middle line cannot use it. The message is clear. We typed 20 pressures instead | no issue |
| The contact's `normal_force` is larger than the load: 199 kN for 191. It adds up the pressure without its direction. Use `force` | as documented |
| Large displacements stop early with thin, tall elements at the contact ("lost its stiffness against hourglassing"). The message says what to do; more layers through the plate got to 300 kN | known limit of these elements |

No new silent error turned up.

## Run it

`python3 hand.py`, then `job.py linear contact yield_`, `test2.py 24 302` and `picture.py`; `test1.py 16` for the whole tested joint. Set `FC` to the command line tool, built from the branch above. About ten minutes.
