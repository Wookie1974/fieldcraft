# Job: a shelf for a 6 kg device under a shock

> **In the official release v0.11.0:** ✔ works as written. Same numbers. [All pages](../release.md)

*Example report, written as for a client. The parts and the loads are ours. FieldCraft develop f849ffb0 (31 December 2026); no pull request is needed. AI-assisted. It shows a way of working; it does not replace a check by the engineer who signs.*

## Result

**A 5 mm steel shelf bends for good in the shock test. Take 8 mm.** The usual shortcut, 30 times the weight as a still load, passes the 5 mm shelf. The shock does 1.7 times as much.

| Shelf 130 × 100 mm, device 6 kg, shock 30 g for 11 ms | 5 mm | **8 mm** |
|---|---|---|
| Natural frequency | 65 Hz | 127 Hz |
| Bending stress at the clamp, 30 g as a still load | 320 MPa, passes 355 | 130 MPa |
| The shock against the still load | × 1.69 | × 1.52 |
| **Bending stress at the clamp in the shock** | **540 MPa, yields** | **198 MPa** |
| The same with 2 % damping | 525 MPa | 194 MPa |

**What can be signed:** the 8 mm shelf for one shock from below or above, with steel of 355 MPa, away from welds and bolt holes.

**What cannot be signed yet:** shocks along the shelf, the screws, the weld at the clamp, and what the device itself stands. A test asks for shocks in every direction.

The shock is a half-sine pulse, the usual shape in IEC 60068-2-27. 30 g and 11 ms are ours; take them from the client's test plan.

## Step 1: is the method right? One mass on a spring

This case has an exact answer, with and without damping. 90 Hz, 30 g, 11 ms (`sdof.py`):

| Steps in one swing | No damping | 2 % | 5 % |
|---|---|---|---|
| 10 | −0.5 % | −0.3 % | 0.0 % |
| 20 | −0.6 % | −0.6 % | −0.4 % |
| 40 | 0.0 % | 0.0 % | 0.0 % |

*Error of the largest movement.* **Damping hardly helps in one shock:** 2 % of critical takes 3 % off. It helps against vibration, not against a blow.

![Effect of the shock](factor.svg)

**The curve is worth keeping.** A mass on a spring feels at most 1.77 times the still load, when its frequency times the length of the shock is 0.8. The 5 mm shelf sits at 0.72, close to the worst. The thicker shelf is stiffer *and* moves away from it.

## Step 2: how to put a shock in today

| Way | Works on develop? |
|---|---|
| *Implicit dynamic* with a load that follows the pulse | **refused**: loads act at once and stay. PR 1634 by smathles brings it |
| *Implicit dynamic* with a sudden load, then the pulse put together from many small sudden loads outside FieldCraft (Duhamel) | yes, `shock.py`. Exact for a linear model |
| *Explicit dynamic* with the load on an amplitude | yes, directly; 1 to 2 minutes. No Rayleigh damping, and no reference points or couplings |

We look from the moving shelf: the clamp stays still and everything is pushed down by its mass times the acceleration, as a gravity load.

## Step 3: the shelf

| Force at the clamp, times the still load | 5 mm | 8 mm |
|---|---|---|
| From its two main modes, each solved exactly | 1.243 | 1.280 |
| FieldCraft, implicit | 1.245 | 1.286 |
| FieldCraft, explicit, a coarser element | 1.223 | 1.293 |
| With 2 % damping: exact, FieldCraft | 1.207, 1.208 | 1.251, 1.257 |

- **The force grows by 1.25, the stress by 1.69.** That is no mistake. The device is tall and rocks, so the shelf has two modes that each move half the mass. The force of one mode partly cancels the other; the bending of the first is hardly
  touched by the second. A factor taken from the force would give 400 MPa at the clamp instead of 540.
- **The time step** must follow the second mode, not only the first: with 0.5 ms the force was 3 % too low, from 0.2 ms on it is right within 0.5 %.

## A silent error: the stress of a dynamic step is far too low

After an implicit dynamic step the picture showed **2.3 MPa where about 20 are right**, for the shelf in one layer of good elements. Each saved moment keeps one mean stress per element, and in a bent plate the two sides cancel. With two layers it
shows 8.6, with four 13. Nothing said so. We reported it (#2349) and wrote a warning; it is [case 65](../trust/silent.md).

**What we did instead:** the bending stress at the clamp comes from the moment of the *static* step, by hand (320 and 130 MPa). It is multiplied by the ratio of shock to still load in one and the same element, 15 mm from the clamp. The ratio is
right, as both are read the same way.

## Run it

`python3 sdof.py`, `shelf.py`, `shock.py 0`, `shock.py 0.02`, `more.py`, `picture.py`. Set `FC` to the command line tool. About ten minutes.
