# FieldCraft in two days

A course outline for engineers who know what a bending moment is and have not used FieldCraft before. Eight sessions of 90 minutes. AI-assisted.

**The aim is not to know every button. It is to know when not to believe the picture.** Every session has one exercise that everybody does, one number that must come out, and one trap: a result that looks finished and is wrong,
without a warning. The numbers of the traps are those of the page [Where FieldCraft is wrong and does not say so](../trust/silent.md).

The exercises were solved on FieldCraft develop 816c2382 (30 December 2026), and every number again on f849ffb0 on 1 January 2027 with [`check.py`](check.py), there and on the merged version: both give the numbers on this page. **"Merged only"** marks what does not work there yet, and does in our test version with all our open pull requests (branch
`claude/all-ready-check`). Without that version leave those parts out; nothing else depends on them.

## The plan

| | Session | Exercise | Must come out | Trap, with its number |
|---|---|---|---|---|
| **Day 1** | **Can I trust one number?** | | | |
| 1 | First model, by hand and by machine | [Crane runway beam](../runway/README.md) | sinks 4.00 mm; by hand 3.78 | 4: a beam under 54 MPa is reported with 0 MPa |
| 2 | Elements that can bend | [The bar](#the-bar) | 0.952 mm; by hand 0.960 | 1 and 2: the default elements lose 13 %, linear tetrahedra half |
| 3 | Loads, supports, reactions | [The bar](#session-3-the-same-bar), then the [bolted bracket](../bracket/README.md) | 1,000 N; worst bolt 1.061 P | 9: 1,000 N become 21,000. 8: springs show no reaction |
| 4 | How fine is fine enough? | [The corner](#the-corner), then the [heated plate](../heated-plate/README.md) | arm moves 0.068 mm; −8,671 psi | 6: a stress that never settles. 17: the empty temperature |
| **Day 2** | **From the client's file to a report** | | | |
| 5 | From a STEP file to a mesh | [The post](#the-post) | 0.315 mm; by hand 0.313 | 6 again, in the client's own part. 16: overlapping bodies |
| 6 | Thin parts: buckling, shells | [Stiffened plate](../plate/README.md) | buckles at 173.5 MPa; theory 173.2 | 10: a linear step never mentions buckling. 5: a shell shows its top face only |
| 7 | When steel yields | [Panel pulled to full yield](../panel/README.md) | 89,420 lbf; by hand 89,200 | 28: 55,000 psi in a metal that stops at 50,000. 3: a linear step passes yield in silence |
| 8 | One whole job, and what you may sign | [The lifting bracket](#the-whole-job) | the weld root fails after about 180,000 lifts | 40: the fatigue life that halves with every mesh |

Each session: 15 minutes of talk, 50 of work, 25 to compare numbers. **Always ask for the hand calculation first**, on paper, before anybody opens the program.

## Before the course

- One computer for two people, FieldCraft installed. The numbers here are from develop; try exercise 2 on the version you will use.
- For everybody: the [checklist](../trust/README.md) on one page, the [eight rules](../trust/rules.md) and [seven meshing steps](../meshing/README.md), on paper.
- The file [post.step](../job-post/post.step) for session 5.
- The solved bracket for session 8. Make it once: `cd job-bracket; SAVE=bracket.fieldcraft FC=path/to/fieldcraft-cli python3 job.py 25`.
- For session 8, the pages of EN 1993-1-8 and 1993-1-9 on fillet welds and weld details. **Our values are not checked against the standard yet**, see the [list](../code-values.md).

---

## Day 1

### Session 1: first model, by hand and by machine

**Teaches:** the order of work, which never changes: units, mesh, sets, material, section, supports, loads, step, solve, read. Workspaces and tabs. A set is a name for a place.

**Exercise:** [Build it in the app](../runway/README.md#build-it-in-the-app), 11 steps. By hand first: F L³ / 48 E I = 3.78 mm.

**Expected:** 4.00 mm. The missing 0.2 mm is shear, which the hand formula leaves out. A good first lesson: here the program is right and the formula is short.

**Trap 4.** Ask: how large is the stress? The program answers 0 MPa. By hand F L / 4 W = 54 MPa. Beams are left out of the largest stress, without a word. *Merged version: it shows no stress instead of 0, and warns when beams and other elements are mixed.*

**If there is time:** *Orientation* (0, 0, 1) instead of (0, 1, 0). The beam lies on its side and sinks 17 times as far. The picture shows it, the number alone does not.

### Session 2: elements that can bend

**Teaches:** rules [1](../trust/rules.md#1-choose-elements-that-can-bend) and [2](../trust/rules.md#2-more-layers-do-not-repair-a-poor-element). Linear, quadratic, *Incompatible modes*.

**Exercise:** [the bar](#the-bar), once with each kind of element. Give every pair another row and collect them on the board.

**Expected:** the table under the exercise. **Trap 1 and 2:** nobody was warned, and every picture looked right. *Merged version: it warns.*

### Session 3: loads, supports, reactions

**Teaches:** rule [4](../trust/rules.md#4-compare-the-reactions-with-the-load-you-meant). Total or per node. Half models take half the load. Springs.

**Exercise:** [the same bar](#session-3-the-same-bar) with *Per node*, then the [bolted bracket](../bracket/README.md#build-it-in-the-app), 12 steps.

**Expected:** 1,000 N, then 21,000 N. In the bracket the worst bolt carries 1.061 P, as in the paper from 1982.

**Trap 9 and 8.** In the bracket *Reactions* shows 0 N, although 1,000 N pull. Let them add up the springs by hand. *Merged version: trap 9 is warned about; trap 8 is gone.*

### Session 4: how fine is fine enough?

**Teaches:** rules [3](../trust/rules.md#3-halve-the-element-size-once), [5](../trust/rules.md#5-a-sharp-inner-corner-has-no-real-peak-stress) and [6](../trust/rules.md#6-give-every-material-the-same-reference-temperature).

**Exercise:** [the corner](#the-corner) with four meshes, a pair for each. Then the [heated plate](../heated-plate/README.md#build-it-in-the-app) with two.

**Expected:** the deflection settles, the stress does not. In the plate the stress in the middle settles at once.

**Trap 6 and 17.** Ask each pair for "the largest stress". Four honest answers from 35 to 83 MPa for one part. Then clear the plate's *Reference temperature*: no stress changes, but it moves 46 % too far.

**On today's version** step 7 of the heated plate needs a workaround: the form will not create a temperature field. The example says how. *Merged version: it does.*

**End of day 1:** everybody writes the eight checks from memory.

---

## Day 2

### Session 5: from a STEP file to a mesh

**Teaches:** the [meshing guide](../meshing/README.md), steps 1 to 7. Bricks, tetrahedra or shells. How bodies are joined.

**Exercise:** [the post](#the-post).

**Expected:** 0.315 mm at the top and 33.2 MPa at a height of 100 mm, both within 1 % of the hand calculation.

**Trap 6 again, this time in a real part.** The largest stress the program reports is 105 MPa with elements of 8 mm and 117 MPa with 5 mm. The hand calculation says 49. It sits where the tube meets the plate, in a sharp corner. Nobody warns.

**Trap 16 to talk about:** client files with the same part in them twice, or two parts that overlap. The common volume counts twice in mass and stiffness. Compare the mass with the drawing. *Merged version: Check Geometry finds overlapping bodies.*

### Session 6: thin parts, buckling and shells

**Teaches:** why a stress check is not enough for thin parts. Buckling steps. A shell has two faces, rule [7](../trust/rules.md#7-read-both-faces-of-a-shell).

**Exercise:** the [stiffened plate](../plate/README.md#build-it-in-the-app), 9 steps, five blocks. It is the longest to type: let pairs share the blocks out, one reads and one types.

**Expected:** 173.5 MPa. Theory for this plate: 173.2.

**Trap 10.** Solve the same model once with a *Static, linear* step at 400 MPa: a stress of 400, the plate 3.9 mm shorter, and no word that the plate buckles at 174. The [tank](../job-tank/README.md) shows the same in a real job: 9 MPa, "26 times safe",
and it buckles at 3.1 times the wind.

**Trap 5,** by the trainer: `python3 checks.py 7` in the folder `trust`. 58 MPa reported, 162 MPa underneath. *Merged only: read both faces in the app, with Probe.*

### Session 7: when steel yields

**Teaches:** rule [8](../trust/rules.md#8-know-when-a-linear-step-is-not-enough). Increments. Why one pushes with a movement and not a force. Plastic strain instead of stress. The [six questions](../trust/rules.md#nonlinear-steps-six-more-questions) for a nonlinear step.

**Exercise:** the [panel](../panel/README.md#build-it-in-the-app), 9 steps. By hand first: net section × yield stress = 89,200 lbf.

**Expected:** four times the reaction of the set *top* = 89,420 lbf.

**Trap 28 and 3.** The colours go up to 55,000 psi in a metal that stops at 50,000. Then the same with a linear step: 429,000 psi. Here the program does say that a linear step ignores the yielding, because the material has a yield stress. Most linear jobs have none typed in, and then nothing is
said. *Merged version: trap 28 is warned about. Trap 3 stays.*

**Merged only: contact with a force.** The [lifting lug](../job-lug/README.md) with the pin pushed by its load, and [preloaded bolts with friction](../job-bolt/README.md). On today's version the first is refused unless the pin is *moved*, and the
second does not solve. A contact exercise that works today is the [pin in a hole](../lug/README.md#build-it-in-the-app); it takes a pair about an hour to type.

### Session 8: one whole job, and what you may sign

**Teaches:** a report. What was checked, what was not, what the client has to confirm. Which number comes from the program and which does not.

**Exercise:** [the whole job](#the-whole-job), in groups of four.

**Trap 40.** *Fatigue life* gives 2.8 million, 1.7 million, 0.9 million lifts with three meshes. All three pass or fail for the wrong reason: the part cracks at the root of a weld that is not in the model. *Merged version: it says that the
place is a sharp corner. It still knows nothing of the weld.*

**Last half hour:** read [the 67 silent errors](../trust/silent.md) together. Everybody marks the three most likely in their own work.

---

# The exercises that are only here

Read [How to read the steps](../README.md#how-to-read-the-steps) first.

## The bar

A steel bar, 200 × 20 × 20 mm, held at one end, 1,000 N down at the other. **By hand first:** F L³ / 3 E I plus shear = 0.960 mm, and F L / W = 150 MPa at the held end.

1. Tools tab, **More**, **Units**: Unit system **mm, t, s, N, MPa, °C**. The app starts with it
2. Mesh tab, Volume menu, **Mesh Block**: Body **Bar**; Element **hex8**; Corners (0, 0, 0), (200, 0, 0), (200, 20, 0), (0, 20, 0), (0, 0, 20), (200, 0, 20), (200, 20, 20), (0, 20, 20); Divisions (20, 2, 2); Face names: Face 6 (4-1-5-8) **root**; Face 4 (2-3-7-6) **tip**
3. Geometry tab, **Set**, 3 times:
   - Name **all**; click the body **Bar**
   - Name **root**; the end face at x = 0 is at the back: press the red ring opposite **X** on the axis cross to see it, then click it. The little house beside the cross brings the first view back
   - Name **tip**; click the end face at x = 200
4. Model workspace, Materials tab, **Material**, **Custom**: Name **Steel**; Elasticity: Type **Isotropic**; Young's modulus **210000**; Poisson's ratio **0.3**
5. Materials tab, **Section**: Name **bar**; Region **all**; Material **Steel**; Kind: Type **Solid**
6. Loads & BCs tab, **Support**: Name **fix**; Type **Fixed**; Set **root**
7. Loads & BCs tab, **Load**: Name **push**; Type **Force**; Set **tip**; Force (0, 0, -1000); Distribution **Total**
8. Steps tab, **Step**: Name **Push**; Procedure: Type **Static, linear**; Boundary conditions fix; Loads push
9. Steps tab, **Solve**. It runs at once
10. Results workspace, Evaluate tab, **Reactions**: Step **Push**; Sets root

**What to read.** The program first shows the stress on the undeformed bar. The largest value stands in the legend: 118 MPa. For the movement set *Contours* in the *Results* panel to **Displacement magnitude**: the largest is 0.836 mm. Tick
*Deformed* to see the shape. A click on any point of the bar gives its values.

**Now change the elements.** For each row start a new model, *File › New*, and take another *Element* in step 2; the other steps stay. For the second row only the section changes: open it in the *Browser*, **Edit…**, tick *Formulation* and set **Incompatible modes** on. Then solve again.

| Element | Divisions | Moves | Share of the hand value | Largest stress |
|---|---|---|---|---|
| hex8, as the form starts | (20, 2, 2) | 0.836 mm | 87 % | 118 MPa |
| hex8, incompatible modes | (20, 2, 2) | 0.950 mm | 99 % | 148 MPa |
| hex8, all elements halved | (40, 4, 4) | 0.922 mm | 96 % | 135 MPa |
| hex20 | (20, 2, 2) | 0.952 mm | 99 % | 153 MPa |
| tet4 | (20, 2, 2) | **0.494 mm** | **51 %** | **70 MPa** |
| tet10 | (20, 2, 2) | 0.952 mm | 99 % | 150 MPa |

**Talk about:** the stress is too low as well, so the poor model looks *safer*. Eight times as many poor elements are still worse than the good ones.

### Session 3: the same bar

Take the hex20 model. Open the load *push* in the *Browser*, **Edit…**, set *Distribution* to **Per node**, and solve again. The reaction is 21,000 N and the bar sinks 20 mm: each of the 21 nodes at the end got the full load. With hex8 it is 9,000 N, because there are nine nodes. The answer
depends on the mesh, and that is how one finds it.

Then put it back to **Total**, change the force to (0, 0, −500) and ask what the reaction must be, *before* anybody looks.

## The corner

An L-shaped sheet, 100 × 100 mm, legs 40 mm wide, 10 mm thick, held at the top, 1,000 N down on the end of the arm. The inner corner at (40, 40) is sharp. Three blocks that grow together.

1. Tools tab, **More**, **Units**: Unit system **mm, t, s, N, MPa, °C**. The app starts with it
2. Mesh tab, Volume menu, **Mesh Block**, 3 times:
   - Body **Bracket**; Element **quad8**; Corners (0, 0, 0), (40, 0, 0), (40, 40, 0), (0, 40, 0); Divisions (2, 2)
   - Body **Bracket**; Element **quad8**; Corners (40, 0, 0), (100, 0, 0), (100, 40, 0), (40, 40, 0); Divisions (3, 2); Curved and named edges: corners 2 to 3, named arm
   - Body **Bracket**; Element **quad8**; Corners (0, 40, 0), (40, 40, 0), (40, 100, 0), (0, 100, 0); Divisions (2, 3); Curved and named edges: corners 3 to 4, named top

   With the pointer over the view press F, or part of the sheet stays outside the picture

3. Geometry tab, **Set**, 3 times:
   - Name **all**; click the body **Bracket**
   - Name **top**; click the top edge, at y = 100
   - Name **arm**; click the right-hand edge, at x = 100
4. Model workspace, Materials tab, **Material**, **Custom**: Name **Steel**; Elasticity: Type **Isotropic**; Young's modulus **210000**; Poisson's ratio **0.3**
5. Materials tab, **Section**: Name **sheet**; Region **all**; Material **Steel**; Kind: Type **Plane stress**; Thickness **10**
6. Loads & BCs tab, **Support**: Name **fix**; Type **Fixed**; Set **top**
7. Loads & BCs tab, **Load**: Name **push**; Type **Traction**; Region **arm**; Traction (0, -2.5, 0)
8. Steps tab, **Step**: Name **Push**; Procedure: Type **Static, linear**; Boundary conditions fix; Loads push
9. Steps tab, **Solve**. It runs at once
10. Results workspace, Evaluate tab, **Reactions**: Step **Push**; Sets top
11. Evaluate tab, **Probe**: Step **Push**; Points (40, 40, 0), (30, 40, 0), (100, 0, 0)

**What to read.** The largest stress stands in the legend, and the mark *Max* sits at the inner corner (with the coarsest mesh one node beside it). Press the ball **Z** of the axis cross to look at the sheet from above. *Contours* **Displacement magnitude** gives the movement. For the stress 10 mm beside the corner click the node at (30, 40).

**Now halve the elements,** three times. Double every number in *Divisions*.

| Element size | Divisions of the three blocks | Largest stress | At (30, 40), 10 mm away | The arm moves |
|---|---|---|---|---|
| 20 mm | (2, 2), (3, 2), (2, 3) | 34.8 MPa | 12.2 MPa | 0.0664 mm |
| 10 mm | (4, 4), (6, 4), (4, 6) | 42.4 MPa | 10.7 MPa | 0.0677 mm |
| 5 mm | (8, 8), (12, 8), (8, 12) | 59.8 MPa | 11.3 MPa | 0.0683 mm |
| 2.5 mm | (16, 16), (24, 16), (16, 24) | **82.9 MPa** | 11.3 MPa | 0.0685 mm |

**Talk about:** which of these numbers may go into a report? The movement, yes. The stress 10 mm away, yes. The largest stress, never: with the next mesh it is 114.

## The post

A square tube 50 × 50 × 5 mm on a plate, with a cap, from a STEP file. 2,000 N push sideways on the cap. **By hand first:** at a height z the stress is F (304 − z) / 12,300 mm³, so 33.2 MPa at z = 100, and 49 MPa at the foot. The top moves 0.301 mm if the
foot is rigid, 0.313 with the give of the plate.

1. Tools tab, **More**, **Units**: Unit system **mm, t, s, N, MPa, °C**. The app starts with it
2. Geometry tab, **Open**: Design **post.step**. Three bodies: Plate, Post, Cap
3. Geometry tab, **Check**: Element size **8**. It marks 8 short edges and 8 sliver faces: the chamfer of the plate and the round of the cap
4. Geometry tab, **Absorb**: **From check**. The 8 slivers now belong to their neighbours, for the mesh only
5. Mesh tab, **Partitioned Mesh** (the button is cut to *Partiti…*): Element size **8**; Order **Quadratic**. The answer: 3 cells, 3 hex, 2 interfaces tied. All bricks, and the parts are joined
6. Geometry tab, **Set**, 3 times:
   - Name **all**; choose **Bodies**, click the first and hold Shift for the other two
   - Name **side**; click the side of the cap at x = 30, on the right in the first view
   - Name **floor**; press the lowest ring of the axis cross, without a letter, to look from below; then click the underside of the plate. The little house beside the cross brings the first view back
7. Model workspace, Materials tab, **Material**, **Custom**: Name **S355**; Elasticity: Type **Isotropic**; Young's modulus **210000**; Poisson's ratio **0.3**
8. Materials tab, **Section**: Name **steel**; Region **all**; Material **S355**; Kind: Type **Solid**
9. Loads & BCs tab, **Support**: Name **held**; Type **Fixed**; Set **floor**
10. Loads & BCs tab, **Load**: Name **push**; Type **Force**; Set **side**; Force (2000, 0, 0)
11. Steps tab, **Step**: Name **Push**; Procedure: Type **Static, linear**; Boundary conditions held; Loads push
12. Steps tab, **Solve**: Step **Push**. About ten seconds
13. Results workspace, Evaluate tab, **Reactions**: Step **Push**; Sets floor

**What to read.** The reaction is −2,000 N along X. Click the right-hand side of the tube just under the cap: the card says U = 0.314 mm along X. Click it again a third of the way up, near z = 100: S zz is −33 MPa, pressed, because this side is the one it bends towards.
The largest stress in the legend is 105 MPa. By hand it is 49 at the foot.

**Now the finer mesh:** step 5 again with **5**. The sets, the supports and the load stay, because they hang on the faces and not on the mesh. Solve again.

| | 8 mm | 5 mm | By hand |
|---|---|---|---|
| Unknowns | 63,699 | 141,657 | |
| Top of the tube | 0.314 mm | 0.315 mm | 0.313 mm |
| Side of the tube at z = 100 | 32.9 MPa (nearest node) | 33.2 MPa | 33.2 MPa |
| **Largest stress in the model** | **105 MPa** | **117 MPa** | 49 MPa at the foot |

**Talk about:** three of these four rows may go into the report. Which one may not, and what do you write instead?

## The whole job

The groups get [The part and its loads](../job-bracket/README.md#the-part-and-its-loads), [The rules used](../job-bracket/README.md#the-rules-used) and the solved file `bracket.fieldcraft`. **They do not get the result.**

1. **By hand,** 30 minutes: stress in the arm, force in the flange, throat stress in the weld, for LC1, LC2 and Fatigue.
2. **In the file,** 20 minutes: open it, look at the moved shape, read the reactions of each step, the deflection of *Service* and the buckling factor.
3. **Decide,** 10 minutes: is the bracket fit for 2,000,000 lifts? One page: result first, then what was not checked.

**Expected:** the [result table](../job-bracket/README.md#result) of the report. Strength 0.58, deflection 1.17 of 2.0 mm, buckling factor about 26, all fine. **Weld root 59.4 MPa against 26.7: not fit.** A group that writes "fit, the program shows 126 MPa" has
learned the most.

---

## After the course

- The pages to keep: [the checklist](../trust/README.md), [eight rules](../trust/rules.md), [meshing](../meshing/README.md), [silent errors](../trust/silent.md), [what is missing](../gaps.md).
- Three jobs for a second course: a [hub shrunk on a shaft](../job-hub/README.md) (contact, and a peak that is no result), a [shelf under a shock](../job-shock/README.md) (a still load is not enough), and a [plastic snap-fit hook](../job-clip/README.md) (large movements). The first and the last need the merged version.
- And one on paper and screen together: the [hydraulic cylinder](../job-cylinder/README.md), where a nonlinear step and a hand calculation give the life after an overload.
- For piping people: the [hot pipe with an elbow](../job-pipe/README.md), with the trap of long shell elements.
- To go on alone: the [portal frame](../portal/README.md), then the [shaft](../job-shaft/README.md), then a part of one's own with a hand calculation beside it.

## How each exercise was tried

On the version of 30 December, and ten of them again on 1 January 2027 on the merged version, on a server without a screen. **Clicks:** a script presses the buttons by the words on them, types into the fields and picks on the model, in the app's own window code, in a window of 1500 × 940 points. **Nobody has done them with a hand on the mouse yet.** The first trainee should have someone beside them.

| Exercise | Tried | Result |
|---|---|---|
| Runway beam | clicks | 4.000 mm |
| The bar | clicks | 0.8364 mm, 118.1 MPa with hex8 |
| Bolted bracket | clicks | node 6 moves (0.003667, −0.003833) mm, so 1.061 P |
| The corner | clicks | 34.79 MPa, reaction 1,000 N |
| Heated plate | clicks, one line typed | the temperature load cannot be created in the form; with the pasted line it can. 11,869 psi at the short edge |
| The post | clicks, the file opened by a typed line | 105.4 MPa, reaction −2,000 N, moment −608,048 N mm |
| Stiffened plate | clicks | 173.54 |
| Panel | clicks | 22,355 lbf; **19,081 when *Nonlinear geometry* is left on** |
| Pin in a hole | clicks, one line typed | −91.62 N |
| The whole job | clicks in the solved file (coarsest mesh) | 1.186 mm in all directions together, 60,584 N, buckling factor 26.28 |
| Portal frame, for going on alone | clicks | 113.5 kN sideways |
| The other meshes and elements in the tables | command line | as in the tables |

**On the merged version** the first nine and the portal frame gave the same numbers, the post among them. Two things differ on the screen: the heated plate needs no typed line (*Load*, *Temperature field* takes the formula, with *in* and *°F* typed into its unit fields), and *Reference temperature* is called *Stress-free temperature*.

**What the clicks found that the forms did not:** the *Units* button sits in a menu, and the systems have other names than in the text; *Material* opens the library and not an empty form; an I profile is called *I-beam*; a beam made of nodes is not in the picture until one asks for it; a click on a beam
shows no values; *Solve* asks nothing; a face can only be picked if it got a name in *Mesh Block*; a nonlinear step is called *Static, nonlinear*;
new blocks can lie outside the picture; and where two edges lie on each other, a click finds only one of them. All step lists now say so.

**A trap for the trainer to know:** *New Set* starts with what was picked last. If a click misses, the set quietly holds the thing before, for example the whole body instead of an edge. The form says what it holds: *1 edge*, *1 body*. In the pin in a hole this gives a contact between the hole
and itself, and a finished solve with every stress 0.

## What works only in the merged version

| Session | What | On today's version |
|---|---|---|
| 1 | No stress instead of 0 MPa for beams | say it yourself |
| 2 | A warning for elements that cannot bend | none |
| 3 | A warning for *Per node*; springs in the reactions | none; add them by hand |
| 4 | The form creates a temperature field | paste one line, see the example |
| 5 | Check Geometry finds overlapping bodies | compare the mass |
| 6 | Both faces of a shell in the app; a warning when the face that is not shown has more stress | command line; none |
| 7 | A pin pushed by a force; bolts with friction; a warning for stress above the curve | move the pin; leave the bolts out; read the plastic strain |
| 8 | A warning for a life in a sharp corner, or on a mesh that is too coarse at a hole | none |
