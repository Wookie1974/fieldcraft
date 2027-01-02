# Job: an open steel tank, full of water and empty in the wind

> **In the official release v0.11.0:** ✘ needs a later version. The stress is as written, but **the buckling of its wall, which decides, is refused in shells**. [All pages](../release.md)

*Example report, written as for a client. The tank and the wind pressure are ours, the rules are those of the Eurocodes. FieldCraft develop 816c2382 (December 2026), without our open pull requests. AI-assisted.
It shows a way of working; it does not replace a check by the engineer who signs.*

> **Not checked against the standard:** the wind round the tank follows EN 1993-4-1, Annex C, **written down from memory**. We found no open source that prints these factors. An
> [open paper](https://eprints.whiterose.ac.uk/id/eprint/88202/) (Tsavdaridis and others, equation 3) prints another distribution for tanks, by Greiner. With it every conclusion stays the same, but the pull at the foot is a fifth higher, and this report now uses
> that higher value. Look the factors up before anybody signs: [list](../code-values.md).

## Result

**Water is no problem for the 6 mm wall. Wind is, when the tank is empty. Weld a stiffening ring to the top edge and anchor the foot.**

| Check | Needed | Without ring | With ring |
|---|---|---|---|
| Full of water: highest stress | below 235 MPa | 104 MPa | the same |
| Empty in the wind: buckling, load factor | 3.3 | **3.1** | 5.9 |
| Empty in the wind: pull at the foot | anchors for 53 kN per metre | to be added | to be added |

- **The ring:** flat steel 150 × 8 mm, about 300 kg. A wall of 8 mm would do too (6.6), with 4 tonnes more steel.
- **The stress says nothing about the danger.** In the wind it is 9 MPa, a twenty-sixth of the yield stress. The wall buckles long before that matters.
- **The anchors:** a simple calculation of the tank as one stiff tube gives a pull smaller than its own weight, so no anchors. That is wrong by a factor of 15. See step 3.

**The client has to confirm:** a wind pressure of 1.0 kN/m² at the top, no other buildings near, workmanship of normal quality, and what the foundation can hold.

**Not finished:** welds, the bottom plate, earthquake, a partly filled tank, and a nonlinear buckling run with dents, which FieldCraft cannot do for shells yet.

![The tank buckles in the wind](buckled.png)

*The first buckling shape without the ring, drawn far too large. Only the side that faces the wind gives way, at the free top edge. The red arrows are the wind pressure.*

## The tank

A cylinder of S235, 10 m wide, 8 m high, 6 mm thick, open at the top, held at the foot. Flat shell elements (quad4), 180 round the tank and about 30 up, smaller near the foot; 5,760 nodes. Each run takes a few seconds.

| Value | Source |
|---|---|
| Wall full of water, with the bending at the foot | exact: Timoshenko and Woinowsky-Krieger, *Theory of Plates and Shells*, long cylinder with a clamped foot |
| Buckling under even outside pressure, and the reduction to one half for normal workmanship | EN 1993-1-6 (2007), Annex D, as quoted in the open [thesis of Jääskeläinen, LUT University](https://lutpub.lut.fi/handle/10024/168660). **Unchecked** |
| Wind round a single tank | EN 1993-4-1, Annex C, from memory, **unchecked**, see the note at the top. The factors give exactly 1.0 in front, as they should |
| Extra suction inside an open tank, 0.6 | the same annex; this value we found confirmed in a search result |
| Pull at the foot in the wind | exact for a thin shell: membrane theory |

The needed load factor is 1.5 for the wind × 1.1 for the steel ÷ 0.5 for dents and tolerances = 3.3. The standard gives the 0.5 for even pressure; using it for wind is our choice. All three are **unchecked**. If the wind or the dents were 6 % kinder, the tank would pass without the ring; with the ring it passes even if they are 20 % worse.

## Step 1: full of water

| | By hand | FieldCraft |
|---|---|---|
| Hoop stress, largest | 64.9 MPa | 64.4 to 65.0 MPa |
| Highest stress at the foot, where the wall bends | 104 MPa | 98 MPa with elements of 8 mm |

**The foot needs very small elements.** The bending dies out within 135 mm. With the wall's normal elements it is missed, and nothing says so:

| Lowest element | 200 mm | 60 mm | 30 mm | 15 mm | 8 mm |
|---|---|---|---|---|---|
| Stress at the foot, MPa (104 by hand) | 47 | 68 | 83 | 93 | 98 |

## Step 2: even outside pressure, to test the buckling

| | Formula | 90 round | 180 round | 360 round |
|---|---|---|---|---|
| Free top edge, kN/m² | 3.61 | 3.87 | 3.69 | 3.64 |
| With the ring | 7.53 | 8.73 | 7.86 | 7.66 |

**Within 1 and 2 % with the fine mesh.** A coarse mesh is too stiff and gives too much, on the unsafe side.

## Step 3: wind

The wind presses only on a strip of about 80° in front and sucks everywhere else. An open tank also has suction inside, which pulls the wall inwards all round.

| | Load factor |
|---|---|
| 6 mm, no ring | 3.16, fine mesh **3.11** |
| 6 mm, ring | 6.12, fine mesh **5.93** |
| 5 mm, ring | 3.87 |
| 8 mm, no ring | 6.61 |
| Greiner's distribution, 6 mm, fine mesh | 3.21 without the ring, 6.06 with it |

**The pull at the foot:**

| | N per mm |
|---|---|
| By hand, the tank as one stiff tube | 2.1 |
| By hand, as a thin shell | **31.5** |
| FieldCraft | **31.5** (32.8 with the ring) |
| FieldCraft, with Greiner's distribution | 37.8 |
| Weight of the wall, holding it down | 3.7 |

A thin tank does not tip over as one piece. Its round wall changes shape, and the front lifts. The whole push of the wind is 41.5 kN, by hand and in FieldCraft.
For the anchors, with the higher of the two: 1.5 × 37.8 − 0.9 × 3.7 = 53 N/mm, at the front. The design has to hold it all round, because the wind can come from anywhere.

## Results that look right but are not

`job.py traps` and `job.py foot` run them. The program warns about none.

| | Shown | Right |
|---|---|---|
| Elements of 0.9 m, about two in each half wave (our open pull request warns, #2278) | load factor **5.4** | 3.1 |
| The suction inside the open tank forgotten | **5.5** | 3.1 |
| Only the stress checked | 9 MPa, "26 times safe" | buckles at 3.1 times |
| 60 mm elements at the foot | **68 MPa** | 104 |
| Pressure on the wrong side of the shell | the same largest stress, 34.5 MPa | the sign of the hoop stress is wrong, and an empty tank would buckle |

**What helps:** for a thin shell always run the buckling step, at least four elements in each half wave you see in its picture, and compare one simple case with a formula.

## What FieldCraft could and could not do

| | Covered by |
|---|---|
| Buckling with dents, large movements (what the standard calls GMNIA) | #1307, PR 1682, from another contributor |
| Pressure that follows a formula round the tank: it took 90 separate loads | no issue |
| A largest stress for both faces of a shell | PR 1956 warns; #1937, draft PR 1940 |
| Pictures without the load arrows | no issue |

## Run it

`python3 job.py check foot blow wind other traps`, then `picture.py`. Set `FC` to the command line tool. All of it takes about four minutes.
