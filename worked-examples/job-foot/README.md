# Job: a column foot that opens on one side

> **In the official release v0.11.0:** ◐ works with a change. With the help shown in `today.py`, same numbers. The job as written needs PR 2065. [All pages](../release.md)

*Example report, written as for a client. The foot and its loads are ours. FieldCraft develop 24a0926a **with our open pull requests** (2 January 2027). AI-assisted.
It shows a way of working; it does not replace a check by the engineer who signs.*

> **Not checked against a standard:** the strength of bolts, welds and concrete below is **from memory**, after EN 1993-1-8 and EN 1992-4. Nobody has looked it up. See the [list](../code-values.md).

## Result

**The plate and the four M24 anchors carry the wind, if the plate stays 35 mm thick. Whether the concrete holds the anchors is not shown, and a rough sum says it doesn't without reinforcement.**

| What | Needed | Bridge full | Bridge empty |
|---|---|---|---|
| Pull in each of the two anchors on the windward side | below 203 kN | 124 kN | **140 kN** |
| Bending of the plate beside the post, mean over its width | below 345 MPa | 183 MPa | 206 MPa |
| the same, highest place | | 318 MPa | 311 to 358 MPa, falling with finer meshes: at the limit in a small spot |
| Post, by hand | below 355 MPa | 260 MPa | 247 MPa |
| Pressure on the concrete, highest | the code's rule, not worked out | 20 MPa, under the post's wall | 20 MPa |
| Sliding: 20 kN against friction 0.2 | | 80 kN | 66 kN |
| The plate lifts by | | 1.3 mm | 1.5 mm |

- **The empty bridge decides.** Less weight holds the foot down, so the anchors pull harder.
- **Do not make the plate thinner.** At 35 mm its free corners just begin to touch. With 25 mm the edge digs into the concrete and levers on the anchors. They then pull 39 % harder.
- **Weld the post with full penetration.** On the windward side the weld carries 2,000 N per mm. A fillet weld would need a throat of 8 mm beside a wall of 10 mm.

**The client has to confirm:** the loads, with their safety factors in them; M24 of class 8.8; **how long the anchors stretch** (here 241 mm); a foundation that does not give way; and that nobody counts on the anchors for the sideways force.

**What can be signed, and what not**

| Could be signed, after a check by a second person | Not from this work |
|---|---|
| The pull in the anchors, within about 5 % for the stretch length given: three meshes agree within 2 %, and the forces balance. For anchors of another kind, see [below](#what-moves-the-answer) | **That the concrete holds the anchors.** By the usual formula two anchors 192 mm deep hold about 131 kN together, where 279 are pulling. Deeper anchors or reinforcing bars round them are needed, and a calculation of their own |
| The bending of the plate, mean over its width | The weld itself, beyond its force per mm |
| That the post stays put sideways by friction, if 0.2 is right | The anchors' washers and threads, a layer of grout, anchors tightened beforehand |
| | Wind that comes and goes: fatigue of the anchors and the weld |
| | The foundation and the ground under it |

![The foot with the empty bridge](foot.png)

*Half of the foot, cut in the middle, bridge empty. Blue 0 to purple 300 MPa and above, movement drawn 30 times too large. On the left the plate has left the concrete.*

## The foot and its loads

Post: square tube 200 × 10 mm, S355. Plate: 500 × 500 × 35 mm, S355. Four anchors M24, 60 mm from the edges, holes 26 mm. Concrete C25/30.

| | Down | Wind, 5.5 m above the foot | Moment at the foot |
|---|---|---|---|
| Bridge full | 150 kN | 20 kN | 110 kN m |
| Bridge empty | 50 kN | 20 kN | 110 kN m |

**Model.** Half of it, hex20, 5,979 nodes. The plate lies on a block of concrete, 900 × 900 × 500 mm, and may lift off or slide with friction 0.2. Each windward anchor is a spring of 308 kN per mm at its nut. The other two anchors are left out: the plate goes down there, and a nut does not push.

## Step 1: what must come out

**The balance.** Nothing else can hold the foot, so the concrete must push with the weight and the anchors together: 329.3 kN by hand, 329.3 kN under the block.

**The pull, by hand.** It hangs on where the concrete pushes, and that is the one thing a hand calculation has to guess.

| The concrete pushes | Bridge full, both anchors | Bridge empty, both anchors |
|---|---|---|
| at the very edge of the plate: the least possible | 165 kN | 222 kN |
| as a triangle under a stiff plate, the textbook way | 192 kN | 241 kN |
| **FieldCraft** | **248 kN** | **279 kN** |
| right under the post's wall, the careful way | 336 kN | 369 kN |

**The textbook's stiff plate is 14 to 23 % too low here.** The plate bends, so the concrete pushes nearer to the post, at 158 and 173 mm from the middle, and the lever gets shorter. The careful way is safe, by a third. But it stops being safe when the plate is thin, see below.

**The plate.** At 15 mm outside the post the anchors bend it with their pull times 75 mm: 205 MPa by hand, 206 in FieldCraft.

**Contact that opens, by itself.** The same plate, made a thousand times stiffer, on a thin soft layer, without anchors, pushed down 140 mm off its middle. The textbook has a triangle of pressure: 1.82 MPa at the edge, and contact over 330 of the 500 mm. FieldCraft: 1.77 to 1.79 MPa, and 340 mm with elements of 20 to 30 mm (`check.py`).

## Step 2: finer meshes

| Bridge empty | Nodes | Both anchors | Plate, mean | Plate, highest |
|---|---|---|---|---|
| hex20 | 5,979 | 279.3 kN | 206 MPa | 358 MPa |
| hex8, twice as fine | 11,539 | 278.3 kN | 206 MPa | 332 MPa |
| hex20, twice as fine, 13 minutes | 38,378 | 282.9 kN | 206 MPa | 311 MPa |

**In the finest mesh the free corners of the plate just begin to touch** and press with 22 MPa on a small spot. So 35 mm is the least thickness that keeps the lever at the edge away, with nothing to spare.

The stress at the weld line itself has no end, as at every sharp inner corner (1,246 MPa in this mesh). It is left out on purpose.

## What moves the answer

Bridge empty, both anchors:

| | Pull | |
|---|---|---|
| Plate 50 mm | 260 kN | |
| **Plate 35 mm, as drawn** | **279 kN** | |
| Plate 30 mm | 327 kN | its free edge presses on the concrete |
| Plate 25 mm | 388 kN | the same, and the plate would yield, so the number is only a direction |
| Anchors that stretch over 480 mm | 268 kN | |
| Anchors that stretch over 120 mm (short ones) | **352 kN** | the edge presses again: 176 kN in each |
| No friction | 278 kN | |
| **Plate glued to the concrete** | **6 kN** | **wrong, and nothing says so** |

- **Ask which anchors they are.** Glued-in bolts stretch over a short length, long ones with a head over all of it. Between 120 and 480 mm lie 31 %.
- **The lever at the edge** is why both hand calculations fail for thin plates: with 25 mm the anchors pull with 388 kN, more than the careful way's 369.
- **Glued is the trap.** It solves in two seconds and looks fine. The concrete then pulls the plate down, and the anchors seem to have nothing to do.

## What FieldCraft could not do

| | What we did | |
|---|---|---|
| **Start.** Plate and block only touch, and today's version says the post "can move without straining" | our pull request #2153. It needs #2065 and #2140 before it | [gap 6](../gaps.md#the-gaps-the-most-important-first) |
| **The same on today's version** | without friction it works: one place held sideways, two soft springs, `max_iterations` 100. 278 kN instead of 279 (`today.py`) | |
| An anchor that only pulls | a spring, and only on the side where it pulls. Or all four, each with [a nut that only touches the plate](../trust/which-joint.md#a-rod-that-only-pulls-today): 279.4 kN instead of 279.3, filled underneath 248.3 instead of 248.1, and 0 in the other two (`anchors='nuts'` in `job.py`) | [gap 28](../gaps.md#the-gaps-the-most-important-first) |
| Anchors tightened beforehand, in a spring | nothing | gap 28 |
| The rules for anchors in concrete, for base plates and for welds | by hand | gap 28 |

## The scripts

`hand.py` (by hand, no FieldCraft), `check.py` (the triangle of pressure), `run.py 1` (all cases, ten minutes), `run.py 2` (fine mesh, two cases, half an hour), `today.py` (today's version), `picture.py`. All but `today.py` need a tool built from [`claude/all-ready-check`](https://github.com/Wookie1974/fieldcraft/tree/claude/all-ready-check), in `FC`.
