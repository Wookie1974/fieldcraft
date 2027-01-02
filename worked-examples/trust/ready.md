# What stands behind "ready today"

> **In the official release v0.11.0:** ◐ works with a change. Holds, except: thin-walled parts can't be checked for buckling in shells. [All pages](../release.md)

[The list of what FieldCraft can be used for today](../gaps.md#which-kind-of-job) makes five promises. For each one: the cases that back it, how far they reach, and where they end. At least two different cases each, and only exact solutions, published benchmarks or measurements count as proof. Checked on 1 January 2027, develop 24a0926a. The maintainers took in 40 changes on 31 December; the jobs, the course and the checks gave the same numbers before and after them. AI-assisted.

**One condition holds for all five: quadratic elements** (hex20, tet10), or quad4 for shells. The elements the program starts with are too stiff when something bends, and it does not say so.

**What is official and what is only ours.** Every case without a mark comes out of today's official program (*develop*) as it is; the command files are in these pages, so anybody can repeat it. Two marks are exceptions:

- **◐** The official program gives the number, but the check is a test on our own branch [`claude/solid-coverage`](https://github.com/Wookie1974/fieldcraft/tree/claude/solid-coverage). Nobody runs it when the official program changes.
- **◇** Made with our changes, which the official program does not have yet. **It says nothing about today's version.**

Without the marked cases every promise still has two proofs or more, with one exception: the swing over a range of speeds then rests on the fan alone. *Develop* is newer than the official release. For the release there is [a page of its own](../today.md).

## 1. Solid parts under steady load

| Promise | Case | By hand, exact or measured | FieldCraft |
|---|---|---|---|
| Deflection | [shaft](../job-shaft/README.md) on two bearings | 0.1426 mm | 0.1442 (+1.1 %) |
| | [post](../course/README.md#the-post) pushed sideways | 0.313 mm | 0.315 (+0.6 %) |
| | [crane beam](../runway/README.md) in beams, shells and solids | | the three agree within 2 % |
| Stress away from corners | post, 100 mm above the foot | 33.2 MPa | 33.2 |
| | upright of a [bracket](../job-cleanup/README.md), 10 and 15 mm under its top ◇ | 13.28 and 17.95 MPa | −0.2 and −2.0 % |
| Stress at a rounded place | shaft shoulders, bending and torque | 96.8 / 121.0 / 110.2 MPa (Noda) | 98.6 / **121 to 127** / 111 |
| | **new:** a round cavity in a pulled block, tet10 | 204.5 MPa (exact) | −0.2 to ± 0.8 % with 4 to 32 elements along a quarter circle |
| | edge of a [hole](coverage.md#fatigue-life-at-a-hole-31-december) in a pulled plate, 4 or more elements along a quarter of it | 188.9 MPa (Heywood) | tet10 up to +1.4 %, hex20 within 0.4 % |
| Lug on a pin: pressure | **new:** a [pin in a wide plate](../job-lug/README.md#step-1b-a-pin-in-a-wide-plate-exact), no play to 5 mm of play (Persson) | 219 to 1,338 MPa | −0.2 to +3.0 % with 96 elements round half the hole |
| Lug on a pin: stress beside it | the same | 152.1 / 118.7 / 113.0 / 102.2 MPa | 152.4 / 118.2 / 112.5 / 101.7 |
| | [plates of four widths](../lug/README.md), a pin without play (NASA) | steel: benchmark | +0.3 to +3.1 % |
| Forces on supports that depend on the stiffness | [hot arm](../job-hot-arm/README.md) between two walls | 82.4 kN | 79.9 (−3 %) |
| | [pipe](../job-pipe/README.md) between two anchors, in beams | 4,016 N | 4,017 |

**Where it ends**
- **A lug is ready with three conditions.** The pin needs a [small trick](joints.md#a-pin-in-a-hole-pushed-by-a-force), or today's version refuses it. The real play has to be in the model: half a millimetre doubles the pressure. And the numbers hold for an elastic lug, or one that yields without friction. Friction and yielding together stop before the full load.
- **In a real lug expect 15 to 40 % between model and strain gauge beside the pin,** once the steel begins to yield there. The play and the friction, which nobody knows exactly, move it that much ([lug](../job-lug/README.md#step-1-is-the-model-right-a-measured-joint)). The load at which a lug breaks is not proven.
- One shoulder moved from 121 to 127 MPa with the finest mesh. So for rounded places, say 5 %, not 3.
- Support forces that follow from the balance alone are always right. They prove nothing.
- **Parts that move far, in bricks: new proof, no new promise.** Five published tests with exact solutions (frame that snaps through, curved bar, Z-shaped strip, two bars on springs) come out within 0.1 %, and a roller on a block within 0.3 % of Hertz ([table](benchmarks.md)). Very thin bars, 2,000 times as long as thick, are refused.

## 2. Parts that vibrate

| Promise | Case | By hand, exact or published | FieldCraft |
|---|---|---|---|
| Natural frequencies | [fan](../job-fan/README.md) on a plate | 30.080 Hz | 30.082 |
| | shaft | 275.6 Hz | 273.1 (−0.9 %) |
| | NAFEMS FV32, a tapered plate | benchmark | met, runs on every change |
| How far it swings over a range of speeds | fan, 20 to 50 Hz, through the resonance | 0.02363 to 0.7278 mm | within 0.1 % |
| | slender bar, [below and between](coverage.md) its first three frequencies ◐ | exact beam | within 0.3 % in solids, 0.2 % in shells |
| Random vibration | [truck bracket](../job-truck/README.md) | 0.1038 mm, another way of calculating | 0.1037 |
| | slender bar shaken at random ◐ | exact beam | within 0.1 % |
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
| | the same elbow bent out of its plane, [five values](../elbow/README.md) | 1.4 to 3.15 × M/W | −3 to +6 % |
| Stress and deflection | [channel](../job-channel/README.md) | beam formula; solid mesh of 1.1 million unknowns | within 2 %; within 1 % |
| First buckling load | tank under even outside pressure, with and without ring | 3.61 and 7.53 kN/m² | +1 and +2 % |
| | [stiffened plate](../plate/README.md), tested by NACA | | within 0.2 % |
| | **new:** square plate in shear, held and clamped ([table](benchmarks.md)) | k = 9.325 and 14.642 | −0.4 and 0.0 % |
| | **new:** narrow beam that gives way sideways | 0.01907 N | +0.2 %, and +0.9 % with a coarse mesh |

**Where it ends**
- **The first buckling load is the one of a perfect part.** A real tank wall may give way at half of it. The standard's reduction has to be put in by hand.
- A coarse mesh gives too high a buckling load: the tank 7 % with 90 elements round it, and 16 % with its ring.
- Where a wall bends near an edge, the elements must be far smaller than elsewhere. With 200 mm the tank's foot showed 47 MPa instead of 104.
- **New: a wide, thick strip that is bent and twisted together comes out too soft,** +3 % in a published test with a width of ten times the thickness. The program says nothing. Half as thick, it is 1 %. Use bricks for such a part ([#1077](https://github.com/tangency-labs/fieldcraft/issues/1077)).
- **Shells that yield, move far or touch** are refused.

## 4. Heat, and the stress it makes, in solids

| Promise | Case | By hand, published or measured | FieldCraft |
|---|---|---|---|
| Temperature | hot arm, middle: bare, without radiation, insulated | 28.2 / 38.0 / 135.1 °C | 28.0 / 37.7 / 135.0 |
| | flat wall, thick cylinder, and a long bar heated suddenly at one end | exact | met, runs on every change |
| | NAFEMS T2, T3, T4: radiation, heating over time, cooling by a fluid ◐ | benchmarks | met ([table](coverage.md)) |
| Stress and force | hot arm, three cases | 82.4 / 108.4 / 267.3 kN | −3 / −2 / −1 % |
| | [heated plate](../heated-plate/README.md), strain gauges of NACA | | as close to the gauges as the report's own theory |
| | NAFEMS LE11 ◐ | −105 MPa | −101.5 to −102.9 with 4 elements through the wall (−2 to −3 %), −105.7 in the limit |

**Where it ends**
- **Type in the temperature at which the part was built.** Left out, it is 0 °C and not 20, and the force was 59 % too high without a word. The same for the start of a heat step over time.
- **A temperature that follows a curve: work in K.** In °C the curve counts from −273 °C ([case 75](silent.md)).
- Checked with 510 random cases in five unit systems and °C, K and °F: curves, tables, air, radiation, stress-free temperature, formulas ([script](random/zeros.py)). All but the two lines above came out right.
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

## Beyond the cases picked by hand: models put together at random

A case picked by hand proves that case. So on 1 January programs put together **2,760 models at random**, and 200 lines through them, and held each against an exact answer, against itself turned or told in other units, or against our own sum over its nodes ([what was asked and found](coverage.md#every-element-other-materials-bolts-numbers-read-out-files)). That was after a first round of about 2,300 jobs with glued parts, contact, steps, vibration and heat.

**No new wrong number without a word.** One that was known came back on develop: the moment of the reactions where shells or a coupled point meet the support ([case 7](silent.md)). The first round had found one new one, [case 72](silent.md), which is cured in PR 2386.

The same 2,690 models on the evening of 1 January, on today's FieldCraft and with our 78 ready changes: **2,105 and 2,366** right, **181 and 6** refused or stopped although the model is right, 49 and 9 that differ when turned or meshed finer. Of those nine, four are [a known question](https://github.com/tangency-labs/fieldcraft/issues/2390) with a warning, four are coarse meshes, one is round-off. The rest is refused with a reason, or told.

| Covered | Not covered |
|---|---|
| all 13 kinds of solid element, also mixed in one mesh | shells of wood or fibres; fibres at an angle to the axes |
| flat and axisymmetric models | the same with yielding, contact or vibration |
| pressure, weight, spin, water, warming, forces, springs, masses | loads that change in time, other than one shock |
| bolts tightened by cooling, small movements | a real tightening, which does not exist yet; bolts with large movements |
| numbers read out of linear steps | the same for nonlinear steps, and along shells and beams |
| our own file, Abaqus decks, results as VTU | Nastran and LS-DYNA decks: written, but we cannot read them back |
| is the answer the same, and does the program say what it cannot do | **is the mesh fine enough, is the model right.** No random test answers that |

Not touched at all: explicit dynamics, flow, electromagnetics.

## Run the new ones

`python3 proof/proof.py cavity sphere plate`, half a minute. Set `FC` to the command line tool. `proof/cavity.step` is an eighth of a block of 120 mm with a round cavity of 6 mm radius, made in SolidCraft.
