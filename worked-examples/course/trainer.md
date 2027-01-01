# The course: for the trainer

Belongs to [FieldCraft in two days](README.md). AI-assisted.

**Start with [one page to show](overview.md):** what FieldCraft can be trusted with today, what not, and how we know. Five minutes, in plain words.

## Before the course

- One computer for two people, FieldCraft installed. Try exercise 2 on the version you will use: [which version do you have?](../README.md#which-version-do-you-have)
- For everybody: the [checklist](../trust/README.md) on one page, the [eight rules](../trust/rules.md) and [seven meshing steps](../meshing/README.md), on paper.
- The file [post.step](../job-post/post.step) for session 5.
- The six files of [What the program won't tell you](silent.md), for five short breaks between the sessions.
- The solved bracket for session 8. Make it once: `cd job-bracket; SAVE=bracket.fieldcraft FC=path/to/fieldcraft-cli python3 job.py 25`.
- For session 8, the pages of EN 1993-1-8 and 1993-1-9 on fillet welds and weld details. **Our values are not checked against the standard yet**, see the [list](../code-values.md).

## Which version

| | |
|---|---|
| The download of 23 December | all numbers of the course come out, except the heated plate: it cannot take a temperature field from a formula yet. *Fatigue* (session 8, in the program itself) and *Mass Properties* (session 1) are missing |
| Develop | all numbers come out |
| Our test version | all numbers come out, and these things differ: |

| Session | With our pull requests | Today |
|---|---|---|
| 1 | No stress picture instead of 0 MPa for beams, and *Beam Stress* gives 53.7 MPa, from bending alone; say that shear and torsion are not in it | say it yourself |
| 2 | A warning for elements that cannot bend | none |
| 3 | A warning for *Per node*; springs in the reactions | none; add them by hand |
| 4 | The form creates a temperature field | paste one line, see the example |
| 5 | Check Geometry finds overlapping bodies | compare the mass |
| 6 | Both faces of a shell in the app; a warning when the face that is not shown has more stress | command line; none |
| 7 | A pin pushed by a force ([lifting lug](../job-lug/README.md)); [bolts with friction](../job-bolt/README.md); a warning for stress above the curve | move the pin; leave the bolts out; read the plastic strain |
| 8 | A warning for a life in a sharp corner, or on a mesh that is too coarse at a hole | none |

[`check.py`](check.py) solves the exercises again, except the post and the whole job, and compares them with the page: `FC=path/to/fieldcraft-cli python3 check.py`, five minutes. Last run on 1 January 2027 on all three.

## How each exercise was tried

On the version of 30 December, and ten of them again on 1 January 2027 on our test version, on a server without a screen. **Clicks:** a script presses the buttons by the words on them, types into the fields and picks on the model, in the app's own window code, in a window of 1500 × 940 points. **Nobody has done them with a hand on the mouse yet.** The first trainee should have someone beside them.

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

**On our test version** the first nine and the portal frame gave the same numbers, the post among them. Two things differ on the screen: the heated plate needs no typed line (*Load*, *Temperature field* takes the formula, with *in* and *°F* typed into its unit fields), and *Reference temperature* is called *Stress-free temperature* (on develop too).

**What the clicks found that the forms did not:** the *Units* button sits in a menu, and the systems have other names than in the text; *Material* opens the library and not an empty form; an I profile is called *I-beam*; a beam made of nodes is not in the picture until one asks for it; a click on a beam
shows no values; *Solve* asks nothing; a face can only be picked if it got a name in *Mesh Block*; a nonlinear step is called *Static, nonlinear*;
new blocks can lie outside the picture; and where two edges lie on each other, a click finds only one of them. All step lists now say so.

**What a reader who did not know the program found** (1 January 2027, sessions 1 and 2, every number as on the page): forms that open with the last set, an *Ids* box that keeps its numbers, and a page that did not say how a form is finished. [How to read the steps](../README.md#how-to-read-the-steps) now begins with these.

**What a second reader found** (the same day, on develop: the bracket, the post, the panel and the whole job, alone): every number as on the page, and the same verdict on the lifting bracket as in our report, 180,000 lifts. The steps were easy, reading the results was not: the probe table hides behind the *Results* panel, the grey box means something only in *New Set*, and the task of session 8 did not say how the welds share the moment. In LC2 two usual ways give 0.97 and about 1.1 for the flange welds, so let both groups be right and talk about it.

**A trap for the trainer to know:** *New Set* starts with what was picked last. If a click misses, the set quietly holds the thing before, for example the whole body instead of an edge. The form says what it holds: *1 edge*, *1 body*. In the pin in a hole this gives a contact between the hole
and itself, and a finished solve with every stress 0.
