# A steel beam or column against the Eurocode

> **Not ready for a client as it is.** The rules on this page come from two books of worked examples, **not from the standard**. For a real job somebody has to compare them with EN 1993-1-1 in the edition of the contract, and with its National Annex, and sign for that. Until then a result of this sheet is a first look.

FieldCraft knows no design code. It gives forces, moments and buckling loads; whether the member is allowed to carry them has to be worked out beside it. This page does that for the most common case, with a small calculation sheet that gives the numbers of two printed books. 1 January 2027, develop. AI-assisted.

**For:** rolled I and H sections (IPE, HE, UKC), class 1 and 2, straight, bent about one or both axes, with a force along them. EN 1993-1-1 (2005).

**Not for:** boxes and tubes, channels, welded girders, thin webs, twisting loads, holes, connections, fire. It stops with a message for a section of class 3 or 4.

**The two books** are free: [*Steel Buildings in Europe*, single-storey buildings, part 4](https://www.steelconstruction.info/File:SBE_SS4.pdf) and [SCI P364](https://www.steelconstruction.info/File:SCI_P364.pdf). A National Annex can change the partial factors, the curves for tipping and the factors for force with bending.

## How to do it

1. **Get the forces.** On today's version a beam's forces are not shown, but the reactions are, and statics gives the rest: the column's force is the vertical reaction, its moment at the top the horizontal reaction times the height. With our pull requests 2319 and 2326 they stand in *Beam Forces*.
2. **Loads with their factors** (1.35 and 1.5), one step for each combination.
3. **Can the frame sway?** If its critical load factor is above 10, the forces of a linear step are good enough. Below that they are too small. Beams cannot do this yet, shells can.
4. **Where is the member held sideways?** Each piece between two such points is checked on its own. This decides more than anything else.
5. **Run the sheet:**

```python
from member import *
ipe500 = I(500, 200, 10.2, 16, 21)            # height, width, web, flange, root radius
r = check(ipe500, 355., N=168e3, My=616e6, V=117e3, Ly=6000, Lz=1475, psi=444/616, Cmy=0.6)
print(r['use'])                               # 0.833: at most 1 is allowed
```

`psi` is the smaller end moment of the piece over the larger one. `r` holds every number in between, to follow it by hand.

## Is the sheet right?

[`check.py`](check.py) goes through four printed members, 50 numbers. All agree within the rounding of the books.

| | Book | Sheet |
|---|---|---|
| IPE 500 column, upper piece of 1,475 mm, all together | 0.832 | 0.833 |
| lower piece of 3,800 mm | 0.758 | 0.759 |
| the same column without a hold in between | fails, 534 of 616 kNm | fails, 533 |
| IPE 450 rafter between purlins | 0.653 | 0.653 |
| 305 × 305 × 97 column, force only | 0.97 | 0.96 |
| 203 × 203 × 46, force and bending about both axes | 0.98 | 0.97 |

The section values come from the five dimensions alone and are within 0.5 % of the tables.

## With FieldCraft's forces

The [portal frame](../portal/README.md) has its thrust from FieldCraft: 122.9 kN and 648 kNm at the haunch, where the book has 117 and 616.

| Column | With the book's forces | With FieldCraft's |
|---|---|---|
| Strength | 0.79 | 0.83 |
| Upper piece | 0.83 | 0.87 |
| Lower piece | 0.76 | 0.79 |

It still holds. The book also compares the moment at the haunch with what the *lower* piece may carry, 616 of 640 kNm. With 648 that would fail. But that moment acts in the upper piece; the lower one has 467. The sheet compares each piece with its own moment.

## When the formula does not fit: let FieldCraft find the tipping moment

The sheet needs the moment at which the beam tips over sideways. The formula in it is for a plain beam held upright at both ends. For a haunch, a cut-out or an odd support there is none. Model the beam in shells, run a *Buckling* step, and give the sheet the result: `mcr=` (and `ncry=`, `ncrz=` for a pressed member).

Where the formula is exact for a beam that keeps its shape, FieldCraft gives ([`tip.py`](tip.py), IPE 500 made of plates, without root fillets):

| Length, smaller over larger end moment | Formula | FieldCraft, elements of 50 mm | 25 mm |
|---|---|---|---|
| 3,800 mm, 0 | 1,511 kNm | 1,501 | 1,471 (−2.6 %) |
| 3,800 mm, 0.5 | 1,124 | 1,111 | 1,090 (−3.1 %) |
| 3,800 mm, 1 | 853 | 846 | 830 (−2.7 %) |
| 5,275 mm, 0 | 868 | 885 | 868 (0.0 %) |
| 8,000 mm, 1 | 261 | 258 | 254 (−2.8 %) |

- **Shells lie a little lower,** up to 3 %. We think it is because their web can bend, which the formula leaves out.
- **Keep the elements short.** With elements of 200 mm on the beam of 8 m the result is **24 % too high**, on the unsafe side, and nothing says so. 50 mm, a tenth of the height, is enough. It is a form of [case 68](../trust/silent.md). Our PR 2202 warns here: "at least 27 % higher … not on the safe side".

## Run it

`python3 check.py` needs nothing else. `tip.py` needs `FC` set to the command line tool, one minute.
