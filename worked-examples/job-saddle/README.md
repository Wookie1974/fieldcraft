# Job: a pressure vessel on two saddles

> **In the official release v0.11.0:** ✔ works as written. Same numbers, but for step 2b, the loose saddle, which needs our branch. [All pages](../release.md)

*Example report, written as for a client. The vessel is ours. FieldCraft develop 24a0926a (1 January 2027), without our open pull requests. AI-assisted.
**Corrected on 2 January:** the plate between saddle and vessel had been put on the inside of the wall, by a wrong sign. Its numbers below are new; the conclusions stay. How it came out: [step 2b](#step-2b-the-vessel-only-lies-on-its-saddle).
It shows a way of working; it does not replace a check by the engineer who signs, nor the calculation that a pressure vessel code asks for.*

> **Not checked against a standard:** the limits below (212 MPa for the steel, 1.5 times that beside an opening, 3 times for the total) are **from memory**, after EN 13445. Nobody has looked them up. See the [list](../code-values.md).

## Result

**The vessel carries 16 bar, its weight and a full filling everywhere but at the nozzle. Make the nozzle 20 mm thick instead of 12.5, or the plate round it 20 mm.**

| Place | Needed | As drawn | With the 20 mm nozzle |
|---|---|---|---|
| Wall, away from everything | below 212 MPa | 134 MPa | the same |
| Heads, highest | below 637 MPa in all | 201 MPa | the same |
| Beside the saddle, full, no pressure | below 637 MPa in all | 69 MPa | the same |
| **Beside the nozzle, middle of the wall** | below 318 MPa | **380 MPa** | 301 MPa |
| Nozzle, highest in solids | below 637 MPa in all | 410 MPa | lower |

- **The saddle is no problem,** because of the plate welded between it and the vessel. Without that plate the wall at the saddle's upper end, its *horn*, has twice the stress: 144 MPa.
- **Round off the corners of that plate.** At a sharp corner the pressure makes a stress that rises with every finer mesh (187, 197, 230 MPa). It is no number for a report, but a crack would start there.

**The client has to confirm:** 16 bar, 20 °C, water, steel P355GH, no forces from the pipe on the nozzle, and that one saddle can slide.

**What can be signed, and what not**

| Could be signed, after a check by a second person | Not from this work |
|---|---|
| Stress in the wall and the heads, and the force on each saddle: within 2 % of the hand calculation | The calculation to the code: wall, heads, opening and saddle each have their own rules |
| That the saddle does not decide: 69 of 637 MPa leaves room for the factor of two by which formulas and measurements differ there | The exact stress at the saddle; welds, and how often the vessel may be filled and emptied |
| Stress at the nozzle under pressure, about 10 % | Forces from the pipe on the nozzle, a partly filled vessel, wind, earthquake |
| | Buckling of the wall at the saddle and of the heads' rim, the saddle itself, its bolts |

![Stress under pressure, weight and water](stress.png)

*A quarter of the vessel, seen from inside. Red: pressure and weight. Blue: the planes of symmetry and the foot of the saddle.*

## The vessel

2,000 mm inside, 12 mm wall, cylinder 8,000 mm long, elliptical heads half as deep as their radius. Saddles 1,200 mm from the ends of the cylinder, 250 mm wide, reaching round 120 degrees: a plate across, three pairs of ribs, all 12 mm. Between saddle and vessel a plate of 350 mm, 132 degrees, 12 mm. One nozzle 323.9 × 12.5 mm on top in the middle.

**Models.** A quarter in flat shells (quad4), 5,160 nodes, a few seconds. The nozzle again in solids (hex20), because shells have no inner corner: 36,228 nodes.

| Formula or measurement | Source, all open |
|---|---|
| Zick's formula for the horn | as printed by [Parmar and others, IRJET 2021](https://www.irjet.net/archives/V8/i2/IRJET-V8I2295.pdf); the print leaves out a Q and a root, so we derived the factor K6 again: 0.0529 for 120 degrees, and for 165 degrees 0.0238, the figure in the paper |
| Stresses measured on three saddle vessels | [D. H. Nash, thesis, Strathclyde](https://stax.strath.ac.uk/downloads/vd66w045z?locale=en), section 6.5 and table 6.8, tests by Tooth |
| Nozzle under pressure: Money, and Decock | as printed in a [thesis of KFUPM, 2015](https://eprints.kfupm.edu.sa/id/eprint/139571/1/PhD_Dissertation_Final_26_May_2015.pdf), equations 2.5 and 2.6 |
| Heads, wall | membrane theory, Timoshenko and Woinowsky-Krieger |

## Step 1: what must come out

| | By hand | FieldCraft |
|---|---|---|
| Force on one saddle, full | 161.0 kN, without saddle, plate and nozzle | 163.4 kN with them |
| Round the wall, 16 bar | 133.3 MPa | 132 outside, 135 inside |
| Along the wall, 16 bar | 66.3 MPa | 66 and 67 |
| Head, 330 mm from its middle | 117 MPa | 116 MPa |
| Bending moment of the whole vessel, 713 mm from the middle | 101.2 kN m | 100.7 kN m |
| the same, over the saddle's inner side (3,313 mm) | −12.3 kN m | −13.4 kN m |

**The vessel is no beam.** The moment is right, but the stress along the wall is not spread as in a beam: 8 to 11 MPa where beam theory says 2.5. The water makes the round wall slightly oval, and that reaches far along it. Here both are small beside 66 MPa. In a long, thin, unpressurised tank it would matter.

**At the rim of the heads** theory says −134 MPa round and the cylinder says +133. They meet near zero. So the formula for the head holds only from about 100 mm inwards, and there it is within 5 MPa.

## Step 2: the saddle

Round the wall, outside, at the horn; full, no pressure.

| | Zick | FieldCraft |
|---|---|---|
| No plate between | −99 MPa | −144 over the saddle's web; mean over its width −128 |
| With the plate, at the plate's end | −82 MPa | −69 over the web; mean −67 |
| The same, elements half as large | | changes by 2 MPa |

**Zick's formula is a quarter to a third too low for the saddle without a plate, and a fifth on the safe side with it.** That is the known picture: Nash writes that it can be half too low.

### Against measured vessels

Three steel vessels full of water, 0.9 and 3.7 m wide. The thesis does not say where on the horn the gauge sat or how the saddles were built, so we print the mean over the saddle's width and the value at its edge, for a saddle that cannot give way.

| | Measured, stiff saddle | FieldCraft: mean to edge | Measured, soft saddle | Zick |
|---|---|---|---|---|
| 916 mm, wall 3.33 mm | −291 | −159 to −246 | −120 | −125 |
| 916 mm, wall 4.67 mm | −175 | −108 to −162 | −70 | −68 |
| 3,658 mm, wall 26.6 mm | −310 (saddle half stiff) | −352 to −559 | −186 | −215 |

- **This does not prove our number at the horn.** With a stiff saddle the value at the edge has no end: it grows with every finer mesh. Two measured values lie a little above our edge value, the third below our mean.
- What it does show: **the saddle's stiffness decides, by a factor of two or more.** A stiff saddle presses on its horn. So the real saddle belongs in the model, as here, and a formula without the saddle's stiffness can only fit one kind.

## Step 2b: the vessel only lies on its saddle

Nobody welds every vessel down. Here it lies in a stiff cradle, touches where it wants to, and may lift. This needs a tool built from our branch `claude/shell-contact` ([what that is](../questions/shell-contact/README.md)); FieldCraft itself still refuses it.

Round the wall at the horn, outside, over the middle of the saddle and at its edge; full, no pressure. Elements of 12 mm at the horn.

| A stiff saddle | Without the plate | With the plate |
|---|---|---|
| Welded to it | −43, edge −104 | −20, edge −57 |
| Held across, may slide | −89, edge −134 | −45, edge −60 |
| **Only lies on it** | **−87, edge −123** | **−46, edge −59** |
| Only lies on it, saddle 1 mm larger in radius | | −29, edge −32 |
| Only lies on it, saddle 3 mm larger in radius | −15, edge −2 | −3, edge 3 |

- **Loose gives twice the stress of welded** at the middle of the horn. Who models a loose saddle as glued is on the unsafe side.
- **"Held across, may slide" comes within 10 %** of the loose one when the saddle fits exactly. FieldCraft can do that today: a *frictionless* support.
- **The fit decides more than all the rest.** A saddle 3 mm wider than the vessel takes nearly all the stress off its horn. Measured vessels scatter for this reason too. The rows with a gap are from 24 mm elements.
- The saddle carries 160.8 and 161.5 kN, the same as welded. Which side is called *main*, and a hundred times stiffer helping spring, change nothing.

**What this test found in our own work:** with the plate, the loose vessel touched only at the bottom, 12 mm too low. The plate's `offset` had the wrong sign, so it lay inside the vessel. Nothing in FieldCraft shows that, and glued to its saddle the vessel looked fine. `offset` counts against the element's normal: a plate added on the side the normal points to needs a **negative** offset.

## Step 3: the nozzle

Highest stress round the vessel under pressure, as a multiple of 134 MPa.

| | |
|---|---|
| Money | 2.83 |
| Decock | 3.26 |
| **Solids, inner corner** | **3.02** (3.00 and 3.03 with coarser meshes) |
| Flat shells, highest | 3.31, 3.49, 3.58 with ever finer meshes |

- **The solids lie between the two formulas.** Shells show up to a fifth too much: in them both walls meet in a line, and the real corner is not there.
- In solids the outside, where nozzle and vessel meet in a sharp angle, rises with every mesh (3.25, then 3.58). There is a weld. It needs a weld check, not this number.
- The middle of the wall falls from 380 MPa at the nozzle to 234 at 41 mm and 140 at 111 mm.

| Nozzle, and plate round it | Middle of the wall at the nozzle |
|---|---|
| 12.5 and 12 mm, as drawn | 379 MPa |
| 20 and 12 mm | 301 MPa |
| 12.5 and 20 mm | 250 MPa |
| 20 and 20 mm | 206 MPa |

These are from shells, so rather too high. The code has its own simpler rule, which compares areas. It may pass the vessel as drawn. **Ask for it before ordering a thicker nozzle.**

## What FieldCraft could not do

| | What we did instead | |
|---|---|---|
| A saddle the vessel only lies on: it lifts off at some places | held radially; [step 2b](#step-2b-the-vessel-only-lies-on-its-saddle) with a tool of our own | contact in shells is refused, [gap 17](../gaps.md#the-gaps-the-most-important-first) |
| A solid nozzle in a shell vessel, in one model | two models | [gap 27](../gaps.md#the-gaps-the-most-important-first) |
| The mean and the bending part of the stress through the wall, sorted into the code's groups | read both faces, mean by script | gap 27 |
| The rules of a vessel code | nothing | gap 27 |

**Silent on today's version:** the highest stress sits on the inner face, and the picture shows the outer one: 1.3 times less. Our pull requests say so.

**Small:** pressure and water act on the middle of the wall, not on its inner face. Here that is 1.2 % too much water, and we made the water lighter by as much.

## The scripts

`zick.py` (formulas), `job.py 10` (steps 1 to 3 in shells), `var.py` (other saddles), `measured.py` (Nash's vessels), `noz.py 18 6 3` (nozzle in solids), `thicker.py`, `corner.py`, `head.py`, `picture.py`. Set `FC` to the command line tool. Together about ten minutes.
