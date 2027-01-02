# Job: a steel arm between a hot tank and a cold wall

> **In the official release v0.11.0:** ✔ works as written. Same numbers. [All pages](../release.md)

*Example report, written as for a client. The part, the temperatures and the limits are ours. FieldCraft develop 816c2382 (December 2026), without our open pull requests. AI-assisted.
It shows a way of working; it does not replace a check by the engineer who signs.*

## Result

**Do not insulate the arm as it is.** Bare, it holds. Wrapped, the force on both walls grows from 80 to 265 kN and the steel is loaded beyond its yield stress. **Slotted holes at the cold end solve it in both cases.**

| Highest stress in the tube, away from the welds | Bare | Insulated |
|---|---|---|
| Both ends fixed | 119 MPa | 309 MPa |
| Both ends fixed, and the tank also grows 2.8 mm upwards | 247 MPa | **448 MPa** |
| Cold end can slide, tank grows upwards | **106 MPa** | **84 MPa** |
| Limit: yield stress of S355, no safety factor | 355 MPa | 355 MPa |

**What to change:** slots at the cold end, long enough for 1.1 mm of growth plus the tolerance of the holes, and bolts there that are not clamped tight.

**The client has to confirm:** 250 °C at the tank wall, 1 m from the tank's foot to the arm, still air in the room, and that both walls can take 8 tonnes in the bare version.

**Not finished:** the welds, the bolts, heating up and cooling down many times, and steel properties at temperature. At 200 to 300 °C steel is 10 to 20 % less stiff (EN 1993-1-2, from memory, **unchecked**, see the [list](../code-values.md)), which lowers the force a little.

![Temperature in the bare arm](temperature.png)

*The bare arm, 20 °C blue to 250 °C red. The heat is gone after a third of the length. The moved shape is drawn 100 times larger.*

## The part

A square tube 60 × 60 × 4 mm, 800 mm long with its end plates of 130 × 130 × 12 mm. The tank wall is at 250 °C, the other wall and the air at 20 °C. The arm was built at 20 °C.

| Value | | Source |
|---|---|---|
| Heat conduction, expansion | 50 W/(m K), 12·10⁻⁶ per K | usual values for carbon steel |
| Heat lost to still air | 8 W/(m² K) | our assumption, usual range 5 to 10 |
| Heat radiated | emissivity 0.8 | our assumption for painted or rusty steel |

## Step 1: by hand

`hand.py` cuts the arm into 1,600 slices, balances the heat in each, adds up how far the arm would grow, and turns that into the force of a bar that is not allowed to.

| | Middle of the arm, by hand | FieldCraft | Force by hand | FieldCraft |
|---|---|---|---|---|
| Bare | 28.2 °C | 28.0 °C | 82.4 kN | 79.9 kN |
| Bare, without radiation | 38.0 °C | 37.7 °C | 108.4 kN | 105.8 kN |
| Insulated | 135.1 °C | 135.0 °C | 267.3 kN | 265.3 kN |

- **FieldCraft is 1 to 3 % lower.** By hand the end plates are stiff blocks; in the model they give a little, and the tube's hot end is up to 3 °C cooler (119 against 122 °C at 100 mm).
- **Without radiation the exact fin formula** gives 38.0 °C in the middle too.
- **Ends moved 1 mm apart sideways:** 62.8 MPa and 2.5 kN by hand for a slender bar with fixed ends; 55.9 MPa and 2.3 kN in the model, read 12 mm from the plate where the bending is already less.
- **Finer mesh, two layers in the wall:** force 79.8 kN, stress 116 instead of 119 MPa. The stress at the weld was not used; it depends on the mesh.
- **Buckling:** 6,480 kN by hand, far away.

## Step 2: what changes the force?

| | Force on the walls | Stress away from the welds |
|---|---|---|
| Bare | 80 kN | 119 MPa |
| Bare, no radiation | 106 kN | 137 MPa |
| Bare, only the bolts hold the plates, which can bend | 56 kN | 111 MPa |
| Insulated | 265 kN | 309 MPa |
| Bare, the cold end slides | 0 | 37 MPa |
| Insulated, the cold end slides | 0 | 6 MPa |

- **A bare arm is cold for most of its length.** That is why it pushes so little. Insulation keeps the whole arm warm.
- **The length does not matter much for the insulated arm:** twice the length grows twice as far, but is also half as stiff.
- **The plates press against the walls** when the arm is hot, so the true force lies near 80 kN, not near 56.

## Results that look right but are not

`job.py traps` runs them. The program warns about none.

| | Shown | Right |
|---|---|---|
| The temperature at which the arm was built is left out. FieldCraft then takes 0 °C, not 20 | force **127 kN** | 80 kN |
| The hot plate's bolts are held in place, although the hot tank grows with them | stress **2,077 MPa** | 133 MPa |
| Heat to the air typed as 8, without its unit. In millimetres that is 8,000 W/(m² K) | force **7 kN** | 80 kN |
| Radiation forgotten | force 106 kN | 80 kN |

**What helps:** look at the temperature picture first, and compare one temperature and the force with a hand calculation before looking at any stress.

## What FieldCraft could and could not do

Heat, radiation and stress run in one step, and every number agreed with the hand calculation. What got in the way:

| | Covered by |
|---|---|
| The missing reference temperature, first row above | #2217, a question to the maintainers; we added this number |
| A hot wall that grows with its bolts: every line of bolt nodes needs its own prescribed movement | no issue |
| Steel properties that change with temperature | #1787, PR 1816 for the stiffness and the expansion |
| *Save Image* draws the arrows of all loads and supports over the picture, and no colour scale | the scale: PR 1675; the arrows: no issue |

## Run it

`python3 hand.py`, then `job.py check cases traps` and `picture.py`. Set `FC` to the command line tool. All of it takes about three minutes.
