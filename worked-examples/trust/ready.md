# What stands behind "ready today"

[The list of what FieldCraft can be used for today](../gaps.md#which-kind-of-job) makes five promises. For each one: the cases that back it, how far they reach, and where they end. At least two different cases each, and only exact solutions, published benchmarks or measurements count as proof. Checked on 1 January 2027, develop. AI-assisted.

**One condition holds for all five: quadratic elements** (hex20, tet10), or quad4 for shells. The elements the program starts with are too stiff when something bends, and it does not say so.

## 1. Solid parts under steady load

| Promise | Case | By hand, exact or measured | FieldCraft |
|---|---|---|---|
| Deflection | [shaft](../job-shaft/README.md) on two bearings | 0.1426 mm | 0.1442 (+1.1 %) |
| | [post](../course/README.md#the-post) pushed sideways | 0.313 mm | 0.315 (+0.6 %) |
| | [crane beam](../runway/README.md) in beams, shells and solids | | the three agree within 2 % |
| Stress away from corners | post, 100 mm above the foot | 33.2 MPa | 33.2 |
| | upright of a [bracket](../job-cleanup/README.md), 10 and 15 mm under its top | 13.28 and 17.95 MPa | −0.2 and −2.0 % |
| Stress at a rounded place | shaft shoulders, bending and torque | 96.8 / 121.0 / 110.2 MPa (Noda) | 98.6 / **121 to 127** / 111 |
| | **new:** a round cavity in a pulled block, tet10 | 204.5 MPa (exact) | −0.2 to ± 0.8 % with 4 to 32 elements along a quarter circle |
| | edge of a [hole](coverage.md#fatigue-life-at-a-hole-31-december) in a pulled plate, 4 or more elements along a quarter of it | 188.9 MPa (Heywood) | tet10 up to +1.4 %, hex20 within 0.4 % |
| Forces on supports that depend on the stiffness | [hot arm](../job-hot-arm/README.md) between two walls | 82.4 kN | 79.9 (−3 %) |
| | [pipe](../job-pipe/README.md) between two anchors, in beams | 4,016 N | 4,017 |

**Where it ends**
- **A lug with its pin does not belong here,** and the list had it until today. Measured strains beside the hole were met within 3 % at 303 kN, but 13 % off at 373 kN ([lug](../job-lug/README.md)). And a pin pushed by a force does not solve on today's version.
- One shoulder moved from 121 to 127 MPa with the finest mesh. So for rounded places, say 5 %, not 3.
- Support forces that follow from the balance alone are always right. They prove nothing.

## 2. Parts that vibrate

| Promise | Case | By hand, exact or published | FieldCraft |
|---|---|---|---|
| Natural frequencies | [fan](../job-fan/README.md) on a plate | 30.080 Hz | 30.082 |
| | shaft | 275.6 Hz | 273.1 (−0.9 %) |
| | NAFEMS FV32, a tapered plate | benchmark | met, runs on every change |
| How far it swings over a range of speeds | fan, 20 to 50 Hz, through the resonance | 0.02363 to 0.7278 mm | within 0.1 % |
| | slender bar, [below and between](coverage.md) its first three frequencies | exact beam | within 0.3 % in solids, 0.2 % in shells |
| Random vibration | [truck bracket](../job-truck/README.md) | 0.1038 mm, another way of calculating | 0.1037 |
| | slender bar shaken at random | exact beam | within 0.1 % |
| | weight on a bar | Miles's formula | met, runs on every change |

**Where it ends**
- **Only as good as the damping typed in.** In the truck job, 1 or 5 % damping changes the stress by a factor of 2.2.
- **Stress after a sweep over speeds is missing.** Our branch `claude/harmonic-stress` has it, except for beams.
- **No fatigue life** under random vibration.
- The truck bracket's first frequency is 27.1 Hz against 24.2 to 25.6 by hand. That hand calculation is a rough one and no proof in either direction.

## 3. Thin parts in shells

| Promise | Case | Exact, by hand or measured | FieldCraft |
|---|---|---|---|
| Stress | [tank](../job-tank/README.md) full of water, round the wall | 64.9 MPa | 64.4 to 65.0 |
| | the same at its foot, where the wall bends | 104 MPa | **98 (−6 %)** with 8 mm elements |
| | pipe elbow, strain gauges of Oak Ridge | 5.45 × M/W | 5.19 (−5 %) |
| Stress and deflection | [channel](../job-channel/README.md) | beam formula; solid mesh of 1.1 million unknowns | within 2 %; within 1 % |
| First buckling load | tank under even outside pressure, with and without ring | 3.61 and 7.53 kN/m² | +1 and +2 % |
| | [stiffened plate](../plate/README.md), tested by NACA | | within 0.2 % |

**Where it ends**
- **The first buckling load is the one of a perfect part.** A real tank wall may give way at half of it. The standard's reduction has to be put in by hand.
- A coarse mesh gives too high a buckling load: the tank 7 % with 90 elements round it, and 16 % with its ring.
- Where a wall bends near an edge, the elements must be far smaller than elsewhere. With 200 mm the tank's foot showed 47 MPa instead of 104.
- **Shells that yield, move far or touch** are refused.

## 4. Heat, and the stress it makes, in solids

| Promise | Case | By hand, published or measured | FieldCraft |
|---|---|---|---|
| Temperature | hot arm, middle: bare, without radiation, insulated | 28.2 / 38.0 / 135.1 °C | 28.0 / 37.7 / 135.0 |
| | NAFEMS T2, T3, T4: radiation, heating over time, cooling by a fluid | benchmarks | met ([table](coverage.md)), the tests are on our fork |
| Stress and force | hot arm, three cases | 82.4 / 108.4 / 267.3 kN | −3 / −2 / −1 % |
| | [heated plate](../heated-plate/README.md), strain gauges of NACA | | as close to the gauges as the report's own theory |
| | NAFEMS LE11 | −105 MPa | −101.5 to −102.9 with 4 elements through the wall (−2 to −3 %), −105.7 in the limit |

**Where it ends**
- **Type in the temperature at which the part was built.** Left out, it is 0 °C and not 20, and the force was 59 % too high without a word.
- Steel gets softer when it is hot. That has to be given as a table.

## 5. Round parts under pressure, until they yield and give way

| Promise | Case | Exact | FieldCraft |
|---|---|---|---|
| Stress | [cylinder](../job-cylinder/README.md), 350 bar (Lamé) | 123.8 MPa | 123.9 |
| | [hub](../job-hub/README.md) shrunk on a shaft | 153.8 MPa | 153.5 with the finest mesh, 150.4 with 2 mm elements |
| Pressure it cannot hold | cylinder (Hill) | 1,340 bar | 1,333 (−0.5 %) |
| | **new:** a thick ball (Hill) | 232.2 MPa | 231.0 (−0.5 %), three meshes |
| | **new:** a round plate on a simple support, which bends instead of stretching (Hopkins and Wang) | 1.405 MPa | 1.406 (+0.1 %), three meshes |
| What stays after an overload | cylinder | exact curve | within 2.5 MPa everywhere |

**Where it ends**
- The steel was taken as not getting harder. That is on the safe side for the strength.
- **Parts with a bend or a thin wall pressed from outside can buckle first.** That is another step, see 3.
- No cracks, no welds, no pressure vessel code.

## Run the new ones

`python3 proof/proof.py cavity sphere plate`, half a minute. Set `FC` to the command line tool. `proof/cavity.step` is an eighth of a block of 120 mm with a round cavity of 6 mm radius, made in SolidCraft.
