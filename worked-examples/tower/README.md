# Twenty-storey steel building in an earthquake

> **In the official release v0.11.0:** ✔ works as written. Same numbers. [All pages](../release.md)

**Source:** B. F. Spencer, R. E. Christenson, S. J. Dyke, *Next Generation Benchmark Control Problem
for Seismically Excited Buildings*, 1999. The record is El Centro 1940, north-south (peak
3.42 m/s²); `quake.py` takes the file as its argument (two columns: time in s, acceleration in g).

**Task.** The building's perimeter frame, 80.8 m high with two basements: every column and beam is
modelled, each floor moves as one, and the floor masses are the paper's. First the natural
frequencies, then the response to the earthquake.

**Frequencies, Hz.** `check.py` is our own frame program of a few lines.

| Mode of the paper | Paper | FieldCraft | Own program | Own program, reduced like the paper's |
|---|---|---|---|---|
| 1 | 0.26 | 0.263 | 0.263 | 0.263 |
| 2 | 0.75 | 0.756 | 0.756 | 0.756 |
| 3 | 1.30 | 1.306 | 1.306 | 1.306 |
| 4 | 1.83 | 1.837 | 1.837 | 1.837 |
| 5 | 2.40 | 2.412 | 2.412 | 2.412 |
| 6 | 2.80 | 2.451 | 2.451 | 2.798 |
| 7 | 3.00 | 3.013 | 3.013 | 3.009 |
| 8 | 3.21 | 2.975 | 2.975 | 3.209 |
| 9 | 3.63 | 3.641 | 3.641 | 3.641 |
| 10 | 4.31 | 3.985 | 3.985 | 4.327 |

**Earthquake.** FieldCraft develop has no command for an earthquake record yet (pull
requests #1767 and #1773 add one, #1744 a response spectrum), so `quake.py` adds up the
modes it finds, with the paper's damping (2 % in the first mode, at most 10 %) and the stiffness
before the earthquake.

| Largest | Paper | From FieldCraft's modes |
|---|---|---|
| Floor displacement, m | 0.380 | 0.384 |
| Storey drift over height | 0.00623 | 0.00631 |
| Floor acceleration, m/s² | 3.14 | 3.15 |
| Base shear, kN | 4353 | 4378 |

**Differences.** The seven sideways modes agree within about 1 %. The other three are floors moving
up and down. The paper leaves most vertical motions out of its model (a Guyan reduction), which
raises exactly those three; the last column does the same and lands on the paper's values. Beams
with shear flexibility (`timoshenko`) give frequencies 7 to 8 % lower: the paper leaves shear out,
a real frame does not.

## Open it in the app

The frame has 180 joints and 279 members, too many to type. Inside this folder:

```
SAVE=tower.fieldcraft FC=... python3 -c "from tower import *; run(model()[0])"
```

1. *File, Open*, choose `tower.fieldcraft`.
2. In the browser, open *Results* and click **F**. The results panel lists twelve modes.
3. Click mode 1: 0.263 Hz, the whole building leaning over. Tick *Animate*.
4. Click mode 2, 0.756 Hz: one floor in the upper half stands still. Mode 3, 1.306 Hz, has two such floors.
5. Click mode 6, 2.451 Hz: the floors move up and down instead of sideways. This is one of the three modes that
   the paper's model raises by leaving vertical motion out.

**What to take from it.** Before comparing a frequency with a source, compare the shape. Number 6 here and
number 6 in the paper are the same motion at different frequencies, and numbers 7 and 8 have swapped places.
