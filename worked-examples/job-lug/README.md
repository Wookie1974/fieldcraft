# Job: a lifting lug on a shackle pin

> **In the official release v0.11.0:** ✔ works as written. Same numbers, with the tricks for the pushed pin. Friction with yielding needs PR 2140 and 2153. [All pages](../release.md)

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

- **The test cannot say how good the model is beside the pin.** The printed curves can be read to about ± 200, which is 13 % of 1,575. At 203 kN it has 1,140 and the model 857, and the next gauge shows the same 710 at 203 and at 303 kN. What moves the model's value at 373 kN: a mesh with two layers −1 %, a pin half a millimetre thinner +16 %, a friction of 0.3 +38 %, since the steel then yields earlier. The paper gives no friction.
- **So the proof is an exact solution,** in the next step. The test shows only that nothing large is wrong up to the first yielding.
- **After that the test is softer than the model,** so the model is no proof for the load at failure. We do not use it for that.
- **The paper contradicts itself on the yield stress.** Its table says 395 MPa. But when the whole cross-section yields, load divided by area must be the yield stress, and that is 510 kN / 1,691 mm² = 302 MPa. The steel is named S275. The table above uses 302; with
  395 the strains before yielding are nearly the same.

## Step 1b: a pin in a wide plate, exact

For a round pin in a hole of a very wide plate, same steel, no friction, the whole answer is known (Persson, 1964), also for a loose pin. We checked the formula with a series of our own before using it. [`exact.py`](exact.py), pin 35 mm, 6.4 kN per mm of thickness, elastic, develop:

| Hole | Contact pressure: exact | FieldCraft, 48 and 96 elements round half the hole | Stress beside the pin (90°): exact | FieldCraft |
|---|---|---|---|---|
| 35 mm, no play | 219.3 MPa | −0.2 and −0.2 % | 152.1 MPa | 152.4 |
| 35.5 | 467 | +4.3 and +2.3 % | 118.7 | 118.2 |
| 36.5 | 753 | +5.9 and +3.0 % | 113.0 | 112.5 |
| 40 | 1,338 | +2.2 and +0.3 % | 102.2 | 101.7 |

- **The highest stress on the edge** sits where the contact ends, at 85, 30, 18 and 10 degrees from the pull. There FieldCraft has 162 (exact 166), 258 (253 to 257), 268 (256 to 267) and 256 (238 to 272). The exact theory takes pin and hole as equally large, so for a loose pin it gives a range.
- **A little play changes more than anything else:** half a millimetre doubles the pressure.
- **In a lug of ordinary width** the [NASA example](../lug/README.md) is the check: 0 to 3 % for steel, a pin without play.

**A second measured lug,** Tolbert and Hackett, [*AISC Engineering Journal* 1974](https://ej.aisc.org/index.php/engj/article/download/1289/1288): a square end, a hole of 1 inch, five pins. Largest shear stress a quarter of an inch under the edge of the hole, from a coating that shows the strain ([`tolbert.py`](tolbert.py)):

| Pin, inches | 1 (no play) | 7/8 | 3/4 | 5/8 | 1/2 |
|---|---|---|---|---|---|
| Measured, ksi | 6.5 | 13.5 | 15.0 | 16.6 | **23.2** |
| FieldCraft | 7.3 | 14.5 | 14.7 | 14.8 | **14.9** |

**Four of five within 12 %, the fifth 36 % too low, and we cannot explain it.** What we looked at:

- **The pin's size should hardly matter a quarter of an inch under the edge.** Even a pin as thin as a line gives only 12.7 ksi there in a large plate (exact: force / (π × thickness × depth)). So no elastic lug reaches 23.2 at that place. FieldCraft's 14.7 to 14.9 for the three thinnest pins follow that.
- **It is the only pin loaded past its own yield load** in the paper's Figure 1, 1,000 lb where 950 are given. That may be part of it, but 5 % more load does not explain 56 % more stress.
- A gauge point read a tenth of an inch too near to the pin would do it. We have no way to know.

Both agree that play doubles the stress. To the sides the measured values of neighbouring pins differ by a factor of two, so this test is a rough one too.

## Step 2: by hand, linear, and with contact

In service, 128 kN, hole 40 mm:

| | Beside the hole | Highest in the plate's edge | Contact pressure |
|---|---|---|---|
| By hand: mean stress | 76 MPa | | 1,293 MPa (Hertz) |
| Linear step, load spread over half the hole | 295 MPa, 3.9 times the mean | the same place | not known |
| With the pin, elastic | 310 MPa, 4.1 times | 347 MPa, 20° nearer to the pin | 1,385 MPa |
| With the pin, yielding | 301 MPa | 328 MPa | 760 MPa, spread wider |

- **The linear step is good enough beside the hole**, within 5 %. It says nothing about the pin's pressure, which decides here, and it puts the highest stress in the wrong place.
- **The contact pressure is 5 % above Hertz's theory** when the plate is held flat as the theory assumes (1,341 to 1,366 MPa, three meshes), and up to 7 % with free faces.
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
| Pin pushed by a force, elastic or yielding | **refused** as it is: "the stiffness is singular". **With one of the two tricks below it solves** | solves in 2 to 90 seconds |
| Pin moved by a given distance instead | yes | the same numbers |
| The tested joint with both pairs of plates and a free pin | **refused** | starts and follows to 415 kN with a coarse mesh; with a finer one it was too slow to finish |

**Why it is refused:** a round pin in a larger hole touches along one line, and develop does not count that as contact. So nothing holds the pin when the force starts. PR 2153 cures it.

**Two tricks for develop** ([`push.py`](push.py)), same numbers as with our pull requests:

1. **Move first, then let go.** Step A: a *Displacement* support moves the middle of the pin by 0.01 mm into the hole. Step B *continues from* A, without that support and with the force. 0.001 to 0.05 mm give the same result to all digits.
2. **A soft spring** that holds the middle of the pin. It keeps a little of the force: with 100 N/mm in all nothing one can see, with 1,000 half a per cent, with 10,000 five per cent. Mind that a spring on a set counts at every node.

With 191 kN and yielding steel trick 1 solves in 5 to 18 seconds, large displacements too. **Friction and yielding together still stop** at 88 % of the load; that needs PR 2140.

*Corrected on 1 January 2027: this page used to say that develop could only do it by moving the pin all the way.*

## What got in the way

| | |
|---|---|
| *Bearing load* refuses half a hole, so a model cut along its middle line cannot use it. The message is clear. We typed 20 pressures instead | no issue |
| The contact's `normal_force` is larger than the load: 199 kN for 191. It adds up the pressure without its direction. Use `force` | as documented |
| Large displacements stop early with thin, tall elements at the contact ("lost its stiffness against hourglassing"). The message says what to do; more layers through the plate got to 300 kN | known limit of these elements |

No new silent error turned up.

## Run it

`python3 hand.py`, then `job.py linear contact yield_`, `exact.py`, `tolbert.py`, `push.py`, `test2.py 24 302` and `picture.py`; `test1.py 16` for the whole tested joint. Set `FC` to the command line tool, built from the branch above. About ten minutes.
