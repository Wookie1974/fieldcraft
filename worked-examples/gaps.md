# How close is FieldCraft to professional use?

Measured on twenty-three whole jobs, done as for a client and checked by hand, against published tests or exact solutions. [The jobs are listed here](README.md#twenty-three-whole-jobs). FieldCraft develop 24a0926a, evening of 1 January 2027; every pull request and issue below was looked up again then, and all are still open. AI-assisted.

## Which kind of job?

**"Our open pull requests"** are changes we have handed in and the maintainers have not taken in yet. A test version with all of them is the branch [`claude/all-ready-check`](https://github.com/Wookie1974/fieldcraft/tree/claude/all-ready-check).

**Ready today,** with the [checklist](trust/README.md) in hand, and with quadratic elements (hex20, tet10), not those the program starts with. In most cases the numbers agree within 1 to 3 % with the exact or hand calculation; 5 to 6 % in tight roundings and where a thin wall bends. [What stands behind each line, and where it ends](trust/ready.md):

- Solid parts under steady load: brackets, posts, shafts, machined parts, and lugs on a pin with [one small trick](trust/joints.md#a-pin-in-a-hole-pushed-by-a-force). Deflection, support forces, stress away from corners and in real fillets.
- Parts that vibrate: natural frequencies, random vibration, and how far a part swings over a range of speeds (its stress then takes an extra static step).
- Thin-walled parts and tanks in shells: stress, deflection, and the first buckling load of the perfect part. A real one may hold half of it.
- Heat and the stress it makes, in solid parts.
- Round parts under pressure, also until they yield and give way.

**Ready with our open pull requests,** because today's version refuses the model or is wrong without a word:

- Joints that hold by friction: tightened bolts (of 60 random ones today's version solves 32, with our pull requests all 60), press fits, snap-fits, a lug with friction that also yields.
- Frames and platforms with beams: today the stress in the beams is not shown at all.
- Sheet metal with holes or ribs, meshed in quads from a STEP file.
- Any bent part with the elements the program starts with. Today you have to know which to take.

**Not ready. The deciding number is worked out beside the program:**

- Welds, and the fatigue life of nearly everything. Other contributors have pull requests open for parts of it.
- Frames that could buckle or sway, drawn with beams. Draw them in shells, or check them by hand.
- Shells that yield, move far or touch each other.
- Any check against a design code. For steel beams and columns of rolled I section, and square, rectangular and round tubes, there is [a sheet that does it beside the program](steel/README.md). Nothing for connections, welded boxes, piping, pressure vessels, cranes.
- Many load cases with their factors, and the report at the end: possible, but by hand.

## The gaps, the most important first

Ranked again on 1 January over the first nineteen jobs, with four later ones added where they fit, by three questions: how many jobs met it, whether it gives a **wrong** number without a word, and whether there is a way round. "Wrong" comes before "missing".

| | Gap | Jobs | What it does today | Who has it |
|---|---|---|---|---|
| 1 | The elements the program starts with (hex8, tet4; long quad4 shells) are far too stiff in bending | all in solids, pipe | **wrong** | our PRs 2202 and 2214 warn. Safer defaults: a question, #2210 |
| 2 | A step that goes past yield, past buckling or bends far says nothing | most; clip, cylinder | **wrong** | a question to the maintainers, #2203 |
| 3 | The largest stress leaves out the beams and the underside of shells | platform, channel, tank, frame, pipe | **wrong** | our PR 1956 warns; 2319, 2326 and 2327 show the stress in beams from force and bending. Shear, torsion and a safety factor: PR 2377 of another contributor |
| 4 | Welds: strength in the throat, fatigue at the toe and from the root | bracket, post, lug, platform | by hand. Nothing hints that a weld decides | others' PRs 2146 and 1817; from the root: our branch `claude/weld-root` |
| 5 | A fatigue life read in a sharp corner or on a coarse mesh: up to 14 times too long, or "endless" | bracket, truck, cylinder | **wrong** | our PR 2234 warns |
| 6 | Joints with friction and a press fit with torque do not solve; a pin pushed in a larger hole only with a trick | bolt, lug, hub, clip | no result: 32 of 60 random bolts solve, with the first three of these all 60. The same for [a column foot](job-foot/README.md) that lifts off | our PRs 2140, 2153, 2169, 2183 |
| 7 | Load cases with their factors, limits and the worst case in one table | bracket, platform, frame | by hand: 28 loads typed for 12 cases in the frame | others' PRs 1793 and 1670; our draft 1807 |
| 8 | Fatigue data as standards give them: a range, a safety factor, surface and size | bracket, shaft, truck, lug | by hand | PR 2096 of another contributor, then our branch `claude/fatigue-data` |
| 9 | Fatigue of a part that already has stress in it, or whose loads do not go up and down together: a tightened bolt, a press fit, after an overload, a turning shaft | shaft, bolt, hub, cylinder | by hand, and **wrong** for loads out of step | PR 1893 for loads out of step; stress already there: our branch [`claude/fatigue-between`](https://github.com/Wookie1974/fieldcraft/tree/claude/fatigue-between), built on 1 January |
| 10 | Frames with beams: buckling, sway, second-order forces | platform, frame | refused. In shells it works: the [platform](job-platform/README.md) gives 4.43 and 4.28, by hand 4.63 and 4.70 | #694, taken by another contributor, who expects a pull request after mid-January; we gave them [exact test cases](questions/694/frames.py). #1308; PRs 1677 and 1683 of others |
| 11 | A joint that slipped, a tightening left out, parts that pass through each other: the step ends as if all were well | bolt | **wrong** | a question to the maintainers, #2274 |
| 12 | Bolts: tighten to a force, hold the length, then load, and check | bracket, post, bolt, flange | the shank is cooled until the force is right, which takes a few runs; the check by hand | tightening in linear steps: [#882](https://github.com/tangency-labs/fieldcraft/issues/882), built by one contributor on their own branch in November, not handed in; a second has offered to take over. We gave them [exact cases](questions/README.md#exact-cases-for-a-tightened-bolt). **Tightening with contact, which every real joint needs: nobody.** A bolt drawn as a beam: PR 1736 of another contributor. The check: our draft 1864 |
| 13 | A report made from the model | all | by hand, [nine steps](job-frame/README.md#what-had-to-be-done-outside-fieldcraft) | PR 1898 of another contributor |
| 14 | A temperature left empty is 0 °C: a force 59 % too high. A temperature that follows a curve in °C counts from −273 | hot arm | **wrong** | questions, #2217 and #2424; our PR 2218 warns of both |
| 15 | Quads cover bolt holes and join ribs at a few nodes only | channel | **wrong** | our PRs 1563 and 2200 |
| 16 | The stress after an implicit step in time: eight times too low in the shelf | shelf | **wrong** | our PR 2350 warns; the cure is a question, #2349 |
| 17 | Shells that move far, yield, have dents or touch something | tank, vessel on saddles | refused | Moving far and yielding: #1307, PR 1682 of another contributor. Touching a solid or another shell, small movements, no friction: [works on our fork](questions/shell-contact/README.md), not handed in |
| 18 | A stiffener under a plate, drawn as a beam, loses three quarters of its stiffness | platform: its stiffeners look overloaded (0.98) and are not (2.0 with the deck) | **wrong**, on the safe side | a question, #2259; our branch `claude/beam-offset` |
| 19 | A random vibration table without its unit, or one that starts too high | truck | **wrong** | our PR 2100 warns |
| 20 | Life under random vibration, the g a point feels, shocks; the stress of a sweep, and a load that grows with the speed | truck, shelf, fan | by hand | others' PRs 2036, 1748, 1744, 1634; the sweep and the growing load: our branch `claude/harmonic-stress`, not handed in |
| 21 | Heat in beams and shells | pipe | refused, and said | PR 1674 of another contributor |
| 22 | Press fits typed in as a number; critical speed of a shaft; the force on a cut | shaft, hub | by hand | others' PRs 1799 and 1805; the force on a cut: others' PRs 1699 and 2215 |
| 23 | Buckling and section rules of the steel code | bracket, platform | by hand; I sections and tubes with [our sheet](steel/README.md) | **nobody** |
| 24 | Pipe elbows, and the piping codes | pipe | by hand, or the elbow in shells: softness and stress [are right](elbow/README.md), with 48 elements round the pipe. A beam model has no soft piece for it | **nobody** |
| 25 | Friction with large movements in a tightened joint | bolt | no result | a question, #2168 |
| 26 | A gasket: soft when it is pressed, stiff when it is let go | flange | by hand, in [two steps that are added](job-flange/README.md#step-2-pressure-and-why-one-stiffness-is-not-enough). With one stiffness the pressure left at the inner edge came out about four times too high | our trial branch `claude/gasket`, [tried on the flange](job-flange/README.md#the-same-in-one-run-with-a-real-gasket-material); not handed in |
| 27 | Pressure vessels: the rules of a vessel code, the stress through the wall split into its mean and its bending, and a solid nozzle joined into a shell vessel | [vessel on saddles](job-saddle/README.md), vessel with nozzle | by hand, and in two models. Stresses come out within 2 % in wall and heads, the right order at a saddle, where the formulas differ by a factor of two themselves, and between two printed formulas at a nozzle | the splitting in solids works today; joining shells to solids is asked for in #1722; the code: **nobody** |
| 28 | Base plates and anchors in concrete: an anchor that only pulls and can be tightened, and the rules for base plate, anchor and concrete | [column foot](job-foot/README.md) | the plate that lifts off comes out right with our PRs, without friction even today. An anchor that only pulls works today as [a nut on a spring](trust/which-joint.md#a-rod-that-only-pulls-today), which takes ten commands; the rules by hand | the one-sided spring: PR 1796 of another contributor. Tightening: after #882. The rules: **nobody** |

**In short:** ten of the twenty-eight are wrong numbers without a word. For seven of them our open pull requests bring a fix or a warning, three wait for an answer. Most of the distance is reading and merging, not new work.

**Nobody is on these:**

| | Gap | |
|---|---|---|
| 12 | Tightening a bolt in a step with contact | four of the nineteen jobs have bolts. It comes after #882, which has to land first |
| 23 | The steel code: connections, welded boxes, channels, thin walls | our sheet does I sections and tubes, beside the program |
| 24 | A soft elbow in a beam model, and the piping codes | the numbers for it can be taken from shells |

**Only on our own branches,** not handed in, so nobody else knows of them: fatigue from the weld root (4), fatigue data as standards give them (8, waits for PR 2096), stress that is already there (9), a shell that lies on a solid (17), a stiffener with an offset (18), the stress of a sweep (20), a gasket (26).

**Small ones found on 1 January,** none gives a wrong number: the stress along a line is refused next to a face of a bent brick, wedge or pyramid (#2391, our PR 2392); a written deck leaves out how a material grows, its strength and its fatigue data, and does not say so (#2395).

**Small ones from the [motor bracket](job-motor/README.md),** 2 January, both said in plain words: a flange that gives way (*Distributing* coupling) is refused on a fine mesh, so a motor can only be joined on as stiff; and steps of 1 mm in a STEP file make a tet mesh two to four times larger than the part needs.

Behind this page: [what each job ran into](gaps-by-job.md), [the gaps on the way from CAD to mesh](gaps-meshing.md), and [every silent error we know](trust/silent.md).
