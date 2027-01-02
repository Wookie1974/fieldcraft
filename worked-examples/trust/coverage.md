# What is proven, and what is not

> **In the official release v0.11.0:** ◐ works with a change. As the table says, except: **no buckling of shells, no fatigue, no material data that change with temperature**. [All pages](../release.md)

Each analysis against each kind of element: is there a check against an **exact solution, a published benchmark or a measurement**, or not? Looked up in the tests of develop 816c2382 and the open pull requests on 31 December 2026. AI-assisted.

**In one sentence:** rely on quadratic bricks (hex20) for everything, and on quadratic tetrahedra (tet10) for the same; for thin parts on shells in linear static, frequency and buckling steps; for frames on beams in linear static and frequency steps. The rest has a gap, or cannot be solved yet.

| | tet4 | **tet10** | hex8 | **hex20** | wedge6 | shell (quad4, tri3) | beam2 | beam3 |
|---|---|---|---|---|---|---|---|---|
| Linear static | ● too stiff¹ | **●** | ● with IM² | **●** | ● too stiff¹ | **●** | **●** | **●** |
| Natural frequencies | empty | **●** | ◐ with IM² | **●** | empty | **●** | **●** | **●** |
| Buckling | wrong¹ | **◐ new** | **◐ new**, with IM² | **●** | wrong¹ | **●** | refused | refused |
| Heat flow, temperatures | **◐ new** | **◐ new** | **●** | **●** | **◐ new** | refused | refused | refused |
| Stress from heating | ○ | **◐ new** | **◐ new**, with IM² | **●** | ○ | not yet³ | not yet³ | not yet³ |
| Yielding | ○ | **◐ new** | **◐ new**, with IM² | **●** | ○ | refused | refused | refused |
| Contact, friction | ○ | **●** | **●** | **●** | empty | refused | refused | refused |
| Large movement | ○ explicit only | **◐ new** | ● with IM² | **●** | ○ | not yet³ | not yet³ | not yet³ |
| Forced and random vibration | empty | **◐ new** | **◐ new**, with IM² | **●** | empty | **◐ new** | **◐ new** | **●** |
| Fatigue life (from the stress of a static step) | empty | **◐ new** | **◐ new**, with IM² | **◐ new** | empty | ◐ | not possible | not possible |

- **●** checked on develop where the stress varies: a published benchmark or an exact solution with bending, a hole, a curved wall
- **○** checked only where the stress is the same everywhere. It proves the material law and the assembly, not that the element can bend
- **◐** checked, but the test is in an open pull request or on our fork branch, not on develop
- **empty** no check found. It may well be right
- **refused** FieldCraft says that it cannot do it

¹ The checks show convergence, but on ordinary meshes these elements are far too stiff: a long bar keeps 35 % of its real deflection with tet4 and 70 % with wedge6, and a column buckles at 1.6 and 1.12 times the real load. Use them only where nothing bends.
² IM: *Incompatible modes* switched on. Without it hex8 bends too little (70 % of the deflection), and **a thin plate buckles at 2.8 times its real load** with 16 × 16 × 2 elements. PR 2202 warns.
³ Other contributors' pull requests bring it, each with its own checks: heated shells and beams PR 1674 (we ran it: a tube with a warm side and a portal with a warm girder are right), shells that move far PR 1682, beams that move far PR 1683.

Shells with quadratic edges do not exist yet (PRs 1742 and 1743, with the Scordelis–Lo roof as a check). Plane and axisymmetric sections are proven widely: quad8 in Lamé's cylinder, Kirsch's plate, LE1, LE7, LE11, the rotating disc and the thick cylinder that yields.

## The checks behind the table

"Run" names a folder in `tests/oracle`, "test" a function in `crates/solver/tests`. Both run on every change unless marked *slow*.

| Analysis | Element | Check | Where |
|---|---|---|---|
| **Linear static** | tet10 | Timoshenko's cantilever; Lamé's thick cylinder; two tied blocks in pure bending; fillet of a bracket on two meshes | runs `cantilever-tet10`, `tie-cantilever-tet10`, `filleted-bracket-fillet-stress`; test `lame_thick_cylinder` |
| | hex20 | **NAFEMS LE1, LE5, LE10**; Kirsch's hole; Lamé; Scordelis–Lo roof as a solid | runs `nafems-le1`, `-le5`, `-le10`, `kirsch-plate`, `lame-cylinder`, `scordelis-lo-roof-solid` |
| | hex8 with IM | **MacNeal–Harder**: straight, curved and patch, thick cylinder | runs `mh-straight-cantilever`, `mh-curved-cantilever`, `mh-solid-patch`, `mh-thick-cylinder` |
| | tet4, wedge6 | constant stress; the cantilever on finer and finer meshes (*slow*) | runs `patch-tet4`, `patch-wedge6`; test `cantilever_tip_deflection_and_convergence` |
| | pyramids | constant stress between bricks and tetrahedra; pyramid13 against a cubic solution | tests `hex_pyramid_tet_transition_passes_the_patch_test`, `quadratic_pyramids_converge_…` |
| | shells | **NAFEMS LE2, LE3, LE6**; **MacNeal–Harder** twisted beam; Scordelis–Lo roof; pinched cylinder and hemisphere | runs `nafems-le2`, `-le3`, `-le6`, `mh-twisted-beam`, `scordelis-lo-roof-shell`, `pinched-cylinder`, `pinched-hemisphere` |
| | beams | exact cantilever and portal frame; pipe loop; **MacNeal–Harder** curved beam; pinched ring | runs `pipe-pressure-loop`, `mh-curved-beam3`, `beam3-pinched-ring`; tests in `structural.rs` |
| **Frequencies** | tet10 | cantilever | test `cantilever_natural_frequencies` |
| | hex20 | **NAFEMS FV32**; cantilever, its moving mass; free beam. **Test 51** in PR 1951 | runs `nafems-fv32`, `cantilever-frequencies`, `cantilever-modal-participation`, `free-beam-frequencies` |
| | hex8 with IM | first bending of a clamped and a free beam | test in PR 2202 |
| | shells | simply supported plate | test `simply_supported_plate_deflection_and_frequency` |
| | beams | **NAFEMS FV2**; Timoshenko's stocky beam; cantilever. **FV4, FV5** in PR 1951 | runs `nafems-fv2`, `beam3-timoshenko-frequencies` |
| **Buckling** | hex20 | Euler's column, pinned and clamped; Bryan's plate. Also a stiffened plate that was tested, within 0.2 % ([example](../plate/README.md)) | runs `buckle-euler-pinned`, `buckle-euler-cantilever`, `buckle-plate-square` |
| | tet10, hex8 with IM | Euler's column, Bryan's plate | **new**, see below |
| | shells | Bryan's plate; a tested stiffened plate, as above | run `buckle-plate-square-shell` |
| **Heating** | hex20 | Timoshenko's bimetal strip; bar in a linear temperature field; beam cooled from uneven heat | test `bimetal_strip_bends_as_timoshenko_says`; runs `temperature-field-free-bar`, `initial-temperature-beam` |
| | tet10, hex8 with IM, hex20 | **NAFEMS LE11** as a solid | **new**, see below |
| | all solids | free and held bars at one temperature | tests `free_thermal_expansion_is_stress_free`, `constrained_bar_carries_minus_e_alpha_dt` |
| **Heat flow** | hex20, hex8 | heat through a flat wall and through a thick cylinder; hex8 also a long bar heated suddenly at one end | tests `slab_steady_conduction_…`, `thick_cylinder_radial_conduction`, `transient_conduction_into_a_semi_infinite_solid` |
| | all solids | **NAFEMS T2, T3, T4**: radiation, heating over time, cooling by a fluid | **new**, see below |
| **Yielding** | hex20 | plastic hinge of a cantilever. Also a panel pulled to full yield in a test, collapse load within 0.2 % ([example](../panel/README.md)) | run `plastic-hinge-cantilever` |
| | tet10, hex8 with IM | plastic hinge of a cantilever | **new**, see below |
| | all solids | bar pulled to 20 % strain | test `finite_strain_uniaxial_tension_follows_the_logarithmic_closed_form` |
| | hex8 | pull and push, simple shear | runs `nl-j2-bauschinger`, `nl-j2-simple-shear` |
| **Contact** | hex8, hex20, tet10 | Hertz: cylinder on a flat; sphere with hex8 (*slow*) | runs `nl-hertz-cylinder`, `-hex20`, `-tet10`; test `hertz_sphere_on_a_flat` |
| | hex8, hex20 | friction: a block that slides | run `nl-friction-sliding-blocks`; test `quadratic_faces_slip_carrying_mu_n` |
| **Large movement** | hex20, hex8 with IM | elastica; shallow arch that snaps through; thick rubber tube | runs `nl-elastica-cantilever`, `-hex8-incompatible`, `arc-shallow-arch`, `nl-cylinder-inflation` |
| | tet10 | elastica | **new**, see below |
| **Vibration** | hex20 | cantilever that swings after a sudden load (*slow*) | test `a_cantilever_swings_about_its_static_deflection_at_its_first_frequency` |
| | hex8 | mass on a bar in random vibration, against Miles | test `solid_bar_tip_mass_psd_stress_matches_miles` |
| | beam3 | **NAFEMS Test 5T**, sudden load. **Test 5H**, steady vibration, in PR 1951 | run `nafems-test-5t` |
| | shells | **NAFEMS Test 13H**, steady vibration, and a plate under sudden pressure | PR 1951 |
| | all but tet4 and wedge6 | cantilever that is shaken, struck and shaken at random | **new**, see below |
| **Fatigue** | hex8 | bar with one stress, five kinds of loading | run `fatigue-sn-uniaxial` |
| | tet10, hex20, hex8 with IM | bar in pure bending | **new**, see below |
| | tet10, hex20, hex8 with IM | plate with a hole, life at its edge | **new**, see below |
| | shells | bent strip, both faces | PR 2105 |

## Four empty cells filled on 31 December

Buckling, uneven heating, large bending and yielding in bending had no check with tet10, the element most real parts get. The tests are on the fork branch [`claude/solid-coverage`](https://github.com/Wookie1974/fieldcraft/tree/claude/solid-coverage) (`crates/solver/tests/solid_coverage.rs`) and take 4 seconds.

| Check | Exact or published | tet10 | hex20 | hex8 with IM |
|---|---|---|---|---|
| Euler's column 1 × 1 × 20, with shear | 1 | 0.998 | 0.998 | 1.000 |
| Bryan's plate, thickness 1/100 of the side | 1 | 1.004 | 1.000 | 1.004 |
| NAFEMS LE11, 4 elements through the wall | −105 MPa | −101.5 | −102.9 | −102.1 |
| Elastica, end moved by 81 % of the length | 0.8106 | 0.8138 | 0.8138 | run on develop |
| Plastic hinge of a cantilever: force over M_p / L. A solid settles at 1.031 | 1.031 | 1.040 | run on develop | 1.039 |

- **LE11** sits at a corner where the stress settles slowly. With the same elements through the wall the plane model on develop gives −102.9 too, and −105.7 in the limit. So all three elements are on their way to the right value.
- **The elastica** ignores that the beam also stretches and shears; that explains the 0.4 %.
- **They found an error on the way:** the same plate with hex8 as it starts buckles at 2.8 times the real load, and nothing said so. It is case 58 of the [silent errors](silent.md), and PR 2202 now warns.

## Vibration, friction and fatigue, filled later the same day

A slender cantilever, 50 × 1 × 1, against the exact beam (`vibration_coverage.rs` on the same branch):

| Check | tet10 | hex20 | hex8 with IM | shell | beam2 | beam3 |
|---|---|---|---|---|---|---|
| Shaken steadily, below and between its first three frequencies, largest error | 0.2 % | 0.3 % | 0.1 % | 0.2 % | 0.7 % | 0.6 % |
| Struck: largest error at any moment | 0.5 % | 0.6 % | 0.5 % | 0.6 % | 0.6 % | 0.6 % |
| Shaken at random, spread of the end's movement | −0.1 % | −0.1 % | 0.0 % | 0.0 % | 0.0 % | 0.0 % |

- **Friction:** a block of tet10 or hex20 that slips carries exactly the friction coefficient times the pressing force.
- **Fatigue:** a bar in pure bending at 100 MPa lives 5.00 billion cycles with tet10, hex20 and hex8 with IM; the formula gives 5.00.

## Heat flow, spinning, shrink fits and wood, also on 31 December

`more_coverage.rs` on the same branch, 7 checks. Nothing was wrong.

| Check | Published or exact | tet10 | hex20 | hex8 | tet4 | wedge6 |
|---|---|---|---|---|---|---|
| NAFEMS T2, a bar that radiates: temperature of its end | 927.0 K | 927.0 | 927.0 | 927.0 | 927.0 | 927.0 |
| NAFEMS T3, one end that warms and cools: temperature inside after 32 s | 36.60 °C | 36.60 | 36.60 | 36.65 | 36.65 | 36.65 |
| NAFEMS T4, a plate cooled by a fluid: temperature at a point of its edge | 18.3 °C | 18.27 | 18.27 | 18.21 | 18.20 | 18.19 |

| Check | Exact | tet10 | hex20 | hex8 with IM |
|---|---|---|---|---|
| Thick cylinder, 100 degrees warmer inside: hoop stress inside | −209.8 | −208.0 | −208.7 | −209.9 |
| the same, outside | 133.0 | 134.1 | 134.1 | 131.0 |
| Ring that spins: hoop stress at the bore | 592.8 | 587.4 | 588.1 | 591.3 |
| Ring shrunk on another, meshes that do not match: hoop stress at the inner bore | −214.3 | −213.2 | −213.6 | −214.3 |
| Bar of wood (three stiffnesses): how far it bends, over the exact value | 1 | 1.000 | 1.000 | 1.000 |
| the same bar, how far it twists | 1 | 0.994 | 0.995 | 0.992 |

- **Heat flow is the one place where the simple elements are good.** Temperature does not bend, so tet4 and wedge6 are fine for it. Use tet10 if stress follows.
- **Not possible yet:** the natural frequencies of a part under load, such as a spinning blade or a tight string. The frequency step takes the part without its stress, and the manual says so.

## Fatigue life at a hole, 31 December

A plate 100 mm wide with a hole of 20 mm, pulled to and fro with 60 MPa. The stress at the hole is 188.9 MPa (3.149 times the plate's; Heywood's formula, as in Peterson's *Stress Concentration Factors*), and with
the stress-life curve used it lives 17.0 million cycles. [`notch.py`](notch/notch.py) meshes and solves it. hex8 with incompatible modes needs PR 2221 here, as the mesh has a few wedges in it.

| Elements along a quarter of the hole | tet10: stress | life, over the right one | hex20: stress | life | hex8 with IM: stress | life |
|---|---|---|---|---|---|---|
| 2 | +2.1 % | 0.79 | −1.7 % | 1.22 | −4.8 % | 1.73 |
| 4 | +1.4 % | 0.86 | +0.1 % | 0.98 | **−11 %** | **3.7** |
| 8 | +0.6 % | 0.94 | −0.4 % | 1.04 | −1.4 % | 1.17 |
| 16 | +0.4 % | 0.95 | +0.1 % | 0.99 | +1.0 % | 0.90 |

- **A life is about 11 times as sensitive as the stress**, with this curve (exponent −0.09). One per cent of stress is eleven per cent of life. So a life is never more exact than "within a factor".
- **Take tet10 or hex20 with eight elements along a quarter of the hole.** Then the life is within 6 %.
- **Linear elements, which FieldCraft starts with, hit or miss by luck.** hex8 as it starts reads −2, **−21**, +2 and +3 % on these four meshes, tet4 0, −3, −4 and +2 %. The life is then **up to 14 times too long**
  (244 million cycles for 17), and nothing says so. PR 2234 warns since 1 January: on this plate for every mesh whose life is more than 1.4 times off, and for none of tet10 or hex20. It is case 64 of the [silent errors](silent.md). The mesh made with no settings at all happens to be right on develop, within 1 %; in the version with our open pull
  requests, which places its bricks a little differently, the same command reads 16 % too low and a life seven times too long.


**Left out on purpose:** tet4 and wedge6 in vibration, buckling and fatigue. They are too stiff for anything that bends, so a check would only show that again. Pyramids: meshers put them between bricks and tetrahedra, a few at a time. Friction and contact with wedge6, for the same reason.

## Thick tube past yielding, 1 January 2027

From the [hydraulic cylinder](../job-cylinder/README.md): axisymmetric quad8 and quad4, closed ends, steel that yields at 345 MPa and does not get harder. Exact: Hill, for a wall that does not change its volume.

| Check | Exact | FieldCraft |
|---|---|---|
| Pressure at which the tube gives way, large displacements off, quad8 | 134.0 MPa | 133.1 to 134.0 |
| The same, large displacements on | 134.0, without the growing bore | 132.5 to 133.5 |
| Hoop stress left at the bore after 120 MPa | −91.6 | −92.7 (off), −94.0 (on) |
| The same, outside | 16.9 | 17.6 and 18.4 |

- **Poisson's ratio 0.4999 is far off in quad8 with few elements** (hoop stress at the bore 363 MPa for 278, with eight across the wall). It is the known locking; use *Hybrid* there.

## Pipe and elbow, 1 January 2027

From the [hot pipe](../job-pipe/README.md).

| Check | Exact or measured | FieldCraft |
|---|---|---|
| Frame of two legs and a bend, beams, moved at one end: force and moment at the anchor | 4,016 N, 9.169 kN m | 4,017 N, 9.170 kN m |
| Elbow bent, stress round the pipe inside (ORNL/TM-8845, strain gauges) | 5.45 times M/Z | 5.19 with 72 × 54 quads |
| The same at its end, outside | 2.18 | 2.32 |
| Straight pipe, clamped and pushed, quad4 shells half as long as its diameter or shorter | 3.81 mm | 3.69 to 3.81 mm |

## The gaps that matter most now

1. **Nothing says that a mesh is too coarse for a peak stress.** The elements are proven, the mesh is the user's. A life suffers most, and there PR 2234 now warns (1 January). PR 1698 by another contributor brings a study of finer and finer meshes on request.
2. **Shells that yield, move far or touch** cannot be solved in a static step at all.
3. **Beams in buckling** are refused. Draw the frame in shells.
4. **Frequencies under load** cannot be solved yet. PR 1801 brings them. We ran it: a plate that is pulled or pressed is right within 0.6 %. A part that spins is not: in the plane of rotation the frequency comes out too high, 7.4 instead of 4.3 for a fast blade. Its author knows. For a part that spins fast or is pulled hard, the real frequency is higher than the one shown; for one that is pressed, it is lower.

## A shrink fit and a shock, late on 31 December

From the two newest jobs. Both compare with exact solutions, the first also with a measurement.

| Check | Element | Exact or measured | FieldCraft |
|---|---|---|---|
| Hub shrunk on a solid shaft of the same length: pressure ([job](../job-hub/README.md)) | quad4, axisymmetric | 61.47 MPa (Lamé) | 61.45 |
| Pressure near the square end of a hub on a longer shaft: factor for each halving of the elements | the same | 1.170 (Williams' functions, worked out in `hand.py`) | 1.151 to 1.167 |
| Slip in a shrink fit pulled apart, 40 mm shaft, up to 100 kN | the same, with friction | 3.4 to 20.2 thousandths, measured | in the scatter of the tests, for the friction they measured |
| Torque at which the hub turns on the shaft | hex8 with IM | 1.863 kN m | 1.867 |
| One mass on a spring, half-sine shock, damping 0, 2 and 5 % ([job](../job-shock/README.md)) | point mass, spring | exact | within 0.6 % |
| Shelf with a heavy device, the same shock: force at the clamp | hex20 | 1.243 and 1.280 times the still load, from its two modes | 1.245 and 1.286 |

- **A tapered plastic hook bent back by 2.4 mm** ([job](../job-clip/README.md)) needs 33.2 N in hex8 with IM; a published worked example says 32.5.
- **The friction checks need our open pull requests** (2140, 2153). Develop refuses those models.
- **Still silent for steps in time:** the stress shown. It is [case 65](silent.md).

## Two and three steps put together at random, 1 January 2027

Two or three blocks with meshes that do not match, glued or in contact. From step to step the loads, supports and temperatures change, supports move, go and come back. Where the end does not depend on the way, the last step must end where one single step ends ([scripts](random/README.md)).

| | develop 24a0926a | with our pull requests |
|---|---|---|
| Glued, and contact without friction, 550 jobs | no wrong number | no wrong number |
| Glued, with a symmetry plane through the joint | right models refused | solved (PR 2386) |
| Glued 20-node bricks beside an inclined symmetry plane, 160 models, one step | 39 refused | all solved and exact (PR 2386) |
| Contact with friction 0.3, 200 jobs | **141 solved** | **all 200 solved** (2140, 2153, 2169, 2183) |

- **What was refused said so.** We found no job that ended with a wrong number and no word.
- **With friction only the forces were checked:** they balance, and no contact carries more than friction allows. The movements depend on the way, so one step is no measure for them. Where both versions solve, they agree within 0.1 %.
- **Another user's model** of a tightened bolt ([PR 2169](https://github.com/tangency-labs/fieldcraft/pull/2169)): develop stops in four of six cases, with our pull requests all six solve.

### Vibration, heat and mixed models: turned, in other units, finer

Solids of all kinds, with or without a plate of shells, a beam, a stiff point with a mass, springs ([scripts](random/README.md)). Each model was told again: turned against the axes, in another system of units with K, °C or °F, and with a finer mesh. The answer must turn, convert and settle.

| | develop f849ffb0 | with PR 2386 |
|---|---|---|
| Vibration, 200 models: frequencies, a sweep with damping, a shock in time; held, free or on springs | 197 right, **3 wrong without a word** ([case 72](silent.md)) | all right |
| Heat, 100 models: steady, over time, and the stress it makes; films, flux, sources, radiation | all right | all right |
| Solids, shells and beams under still load, and buckling, 200 models on develop, 400 with the pull request | right or refused for a good reason, except the three kinds below | the first kind is cured |

- **A stiff point whose face meets a held edge or an inclined support:** locked, or nonsense with a warning. PR 2386.
- **The sum of the reactions** misses what a reference point holds (our PR 1956 adds it), and is wrong where a coupled face meets an inclined frictionless support (#2390, the solve warns).
- **Also right in every model:** a slow sweep is the still answer, a long time of heating is the steady state, heat in is heat out, a free part has six still modes.
- **Refused, and rightly:** a beam that stands on one node of a solid can spin there; centrifugal load on shells, beams and point masses; heat in shells and beams.
- **With a finer mesh** the lowest frequencies and the largest movement move by less than a quarter, apart from the elements we already warn of. Where a warm solid carries a cold plate the movement settles slowly.

### Yielding, large movements, shells and beams

**Where the end depends on the way** (yielding, friction), the same way was walked twice: in two or three steps, and in one step in which each load has its own path. One or two blocks, free, glued or in contact ([script](random/path.py)).

- **200 jobs: no wrong number.** With the same increments both ways end alike to the 12th digit. Where the program had to cut increments differently, they agree within 1.5 % (12 jobs); yielding then goes another way in detail.
- **49 of the 200 were refused.** In 38 of them the upper block slides away under its loads, or is on the point of it: there is no end to find. But the message does not say so, it says *did not converge* (part of the question in [#2274](https://github.com/tangency-labs/fieldcraft/issues/2274)). Every job with small movements in which nothing slides away was solved.
- **The other 11 have large movements.** Ten are 20-node bricks in contact, with and without friction: the second cause in [#2168](https://github.com/tangency-labs/fieldcraft/issues/2168), which waits for the maintainers. Our two study versions solve such cases. Until then use `tet10` or small movements. One is rightly refused: it cannot carry its load. It gives way between 70 and 80 % of it, and with steel that hardens on past 5 % it solves, at 40 % plastic strain.
- **Again on 2 January, with the limits the program starts with:** 200 random joints of two blocks with large movements; 61 use a coupling that the program refuses in such a step, 139 could run. 127 went through, 5 after smaller steps, 3 took longer than two minutes, and **4 stop before the full load. All four are without friction**, in `hex8`, `tet10` and `hex20`. Three stop on today's develop too. The iterations go round in a circle: 60 instead of 16 change nothing. A largest step of 0.1 gets two of them through. It always stops with a message and gives no wrong number ([`stick.py`](random/stick.py), [`vary.py`](random/vary.py)).
- All this is with our open pull requests.

**Shells and beams** ([script](random/thin.py)): plates of 3- or 4-node shells with ribs and a post of beams, a stiff point, moving supports. Linear steps do not know each other, so each must be the sum of its loads taken one at a time.

- **500 jobs: 267 right, to the 13th digit.** The other 233 are refused for a good reason that the message names: the part can turn about its hinges, or a moment acts on a direction that nothing holds.
- **Nonlinear steps refuse shells and beams** in every case, and say so.
- **Heat does not strain them yet.** A warm shell stays still; the solve says so in a warning.

### Every element, other materials, bolts, numbers read out, files

The same method on what it had not touched ([scripts](random/README.md)). On develop f849ffb0 and on our merged version.

| | Models | Held against | Found |
|---|---|---|---|
| Every kind of solid element (13, also pyramids, hybrid and reduced ones, mixed meshes): even pressure, even warming, weight, body force, spin, water | 500 | exact answers | right |
| Plane stress, plane strain, round (axisymmetric) models in tri3 to quad8 | 400 | turned or moved, other units, finer, and a slice of solids | right |
| Two layers of materials with their own stiffness along X, Y and Z | 400 | axes renamed, other units; exact when squeezed or warmed evenly | right |
| A bolt through two plates, tightened by cooling its shank, with and without friction | 60 | turned, other units; the same force in head, plates and nut | right where it solves: develop stops in 28 of the 60, our merged version in none (PRs 2140, 2153, 2169, 2183) |
| Numbers read out: principal and von Mises stress, stress along a line, linearized stress, safety factor, fatigue life, reactions, the CSV table | 600 | worked out anew from the stresses at the nodes; turned, other units, saved and opened again | right, but for two things below |
| Written and read back: our own file, an Abaqus deck in its five unit systems, results as VTU. Solved again | 800 | the model before | right, or the program says what is missing |

- **The moment of the reactions** is wrong on develop where shells or a coupled point meet the support. Known: [case 7](silent.md), gone with PR 1956.
- **A line was refused** when its first point, rounded to a few digits, lay a hair beside a face of a bent 8-node brick, wedge or pyramid, and nearly always in meshes with 13-node pyramids. About one line in three of this kind. No wrong number, but none at all, and the message blames the mesh. New: [#2391](https://github.com/tangency-labs/fieldcraft/issues/2391), cured in [PR 2392](https://github.com/tangency-labs/fieldcraft/pull/2392).
- **Where parts meet,** our merged version gives the life of the worse side, develop that of the average. Ours is the shorter one.

**What an Abaqus deck of ours cannot carry,** each said by name when you write or read it:

| | |
|---|---|
| Not written | temperatures; springs along a slanted direction; a slanted symmetry plane that holds in some steps only; buckling after another step; 13-node pyramids |
| Written, but we cannot read it back: the whole file is refused | springs, point masses |
| Read without it, with its name in the list | couplings |
| Left out without a word | how much a material grows when it is warmed, its yield and ultimate strength, its fatigue data. No answer comes out wrong: warm such a part after reading and the solve warns that it does not grow |

So for your own work save our own file. It keeps everything, to the last digit. A deck is for handing a model on.

**Not checked:** whether our Nastran and LS-DYNA files say the same. We write them but cannot read them.

### A small effect: glued 20-node bricks beside an inclined symmetry plane

The same glued part, once along the axes and once turned by 20 or 45 degrees, should move alike. With 8-node bricks and tetrahedra it does, to the last digit. With 20-node bricks it moves a little differently, when the **finer** of the two meshes is the one that follows (*secondary*):

| Elements along a side of the joint | develop 24a0926a | with PR 2386 |
|---|---|---|
| 1 and 2 | 0.63 % | 0.20 % |
| 2 and 3 | refused | 0.11 % |
| 4 and 3 | refused | 0.05 % |
| 4 and 6 | refused | 0.04 % |
| 8 and 6 | refused | 0.02 % |

Largest difference of any node, in percent of the largest movement; two blocks of 10 × 10 × 8 mm pressed and pulled sideways. It halves when the elements halve. **From four elements along the joint on you need not think of it.** With the coarser mesh as the one that follows, it is gone. ([script](random/turn.py))

## Steps in sequence, axisymmetric parts, wood and fibres, 1 January 2027

Looked for errors where no table had a check yet. The scripts are small and not kept as tests. All on our merged version.

| Check | Exact | FieldCraft |
|---|---|---|
| Thick tube pressed until it yields to half its wall: hoop stress at the edge of the yielded part | 258.1 MPa | 255.7 |
| the same after the pressure is taken off: 2 mm from the bore, and outside | −53.3, 33.1 MPa | −53.3, 33.2 |
| the same as one step that goes up and down | the two steps | the same numbers |
| A second step after the first one's material or load was changed, or after the file was saved and opened | starts from a first step solved anew | yes, each time |
| Plate quenched from both sides: temperature in the middle after a while | 129.2 °C | 129.4 |
| Strip with a stress of ±100 MPa over its thickness, let go: how far it bends, copied to another mesh | 0.9524 mm | 0.9524 |
| Column between two walls that gets warmer: how much more heat until it buckles | 17.03 times | 16.96 |
| Tube wound with fibres, under pressure: hoop stress inside, outside | 618.9, 428.3 MPa | 618.8, 428.3 |
| Sheet with fibres at 0, 30, 45 and 90 degrees: stiffness along the pull | 130,000; 21,181; 13,198; 10,000 MPa | the same |
| A block with fibres, turned by 90 degrees and then stretched | the fibres turn with it: 133.1 MPa | 133.2 |
| Two stiff skins on a soft core, bent | 0.974 mm (sandwich theory) | 0.970 |
| Shaft as a slice, twisted: turn and shear stress | 0.09852 mm, 79.58 MPa | the same |
| Pipe as a slice: own weight, spin; sphere as a shell slice | by hand | within 0.5 % |

- **Found on the way:** cases 66 and 67 of the [silent errors](silent.md), and case 59 in flat models, where PR 2279 now warns too.
- **Not possible yet:** heat flow in an axisymmetric slice, water pressure in a flat model, a spin load in a step with large movements, and a temperature that changes with time as the load of a stress step. The program says so each time.
