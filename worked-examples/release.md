# What works in the official release

**The official release is [FieldCraft v0.11.0](https://github.com/tangency-labs/fieldcraft/releases/tag/v0.11.0) of 16 December 2026,** the one the download page calls *Latest*. Nearly everything here was run again with it on 2 January 2027; the lines say where not. AI-assisted.

**For daily use: [what I can sign, check twice, or should not do](today.md), one page.**

**In one sentence:** the course runs completely, and nearly every example gives the same numbers as the newest version; what is missing is buckling of shells, fatigue, and temperatures that are typed as a formula or change the material.

✔ works as written · ◐ works with a change, or only in part · ✘ needs a later version

## The course

| | Page | In v0.11.0 |
|---|---|---|
| ✔ | [FieldCraft in two days](course/README.md) | both days, every exercise clicked through in its window |
| ✔ | [A short session on joints](course/joints.md) | both models made and solved with it |
| ✔ | [What the program won't tell you](course/silent.md) | all five models made and solved with it |
| ✔ | [One page to show](course/overview.md) | nothing to run |
| ✔ | [For the trainer](course/trainer.md) | says what differs in later versions |

## Reports

| | Page | In v0.11.0 |
|---|---|---|
| ✔ | [A report for the client: how to fill it in](report/README.md) | written for it |
| ✔ | [The empty template](report/template.md) | nothing to run |
| ✔ | [Filled in: lifting bracket](report/bracket.md) | made with it |

## The trust guide

| | Page | In v0.11.0 |
|---|---|---|
| ✔ | [The checklist](trust/README.md) | the mass is read as a weight, because *Mass Properties* came later |
| ✔ | [The eight rules](trust/rules.md) | every number but the fatigue lives of rule 5, which need a later version |
| ◐ | [Which joint should I use?](trust/which-joint.md) | glued, touching and a spring that only pulls on one side work. The rod that only pulls by itself needs PR 2065 |
| ✔ | [Does a joint pass on what it should?](trust/joints.md) | the measurements of ties and couplings give the same numbers |
| ✔ | [Does the load arrive as typed?](trust/loads.md) | the same numbers. One exception: a pressure on a shell that was picked by its face is refused; pick the element faces |
| ◐ | [How fine must the mesh be?](trust/mesh/README.md) | not run again on the release, but nothing in it is newer. The warning at its end is a trial of ours |
| ✔ | [The published benchmarks](trust/benchmarks.md) | LE4 to R0031/3 and the heat tests were run on it, with the same numbers. Its own list: 630 of 640 values met |
| ◐ | [What is proven](trust/coverage.md) | as the table says, except: **no buckling of shells, no fatigue, no material data that change with temperature** |
| ◐ | [Is the number on the screen right?](trust/readouts.md) | written for develop; not read again on the release |
| ◐ | [Does the result still belong to the model?](trust/changes.md) | written for develop. **In the release a set typed as node or element numbers is not marked when the mesh is made again** |
| ◐ | [The silent errors](trust/silent.md) | the cases with a script were run again and are the same. Those about fatigue, and case 43, can't happen there. **Two more can,** both named on the page |
| ◐ | [What stands behind "ready today"](trust/ready.md) | holds, except: thin-walled parts can't be checked for buckling in shells |

## Examples

| | Page | In v0.11.0 |
|---|---|---|
| ✔ | [Crane runway beam](runway/README.md) | clicked through; the mass is read as a weight |
| ✔ | [Bolted bracket](bracket/README.md) | clicked through |
| ✔ | [Portal frame](portal/README.md) | clicked through |
| ✔ | [Heated plate](heated-plate/README.md) | clicked through, with the steps in bricks. The temperature as a formula needs a later version |
| ✔ | [Stiffened plate (buckling)](plate/README.md) | the steps in the app, in bricks, clicked through. The comparison in shells needs a later version |
| ✔ | [Panel to full yield](panel/README.md) | clicked through |
| ✔ | [Pin in a hole](lug/README.md) | clicked through; all 24 cases give the same numbers |
| ✔ | [Vessel with nozzle](vessel/README.md) | same numbers |
| ✔ | [Twenty-storey building](tower/README.md) | same numbers |
| ✔ | [Pipe elbows](elbow/README.md) | one size run again, same numbers |
| ✔ | [Eurocode sheet for beams and tubes](steel/README.md) | same numbers; it stands beside the program |
| ◐ | [From imported CAD to a good mesh](meshing/README.md) | steps and sizes as written, except *Growth rate* in a local size and quadratic shells, which came later. Its numbers are from develop |

## Whole jobs

| | Page | In v0.11.0 |
|---|---|---|
| ✔ | [Welded lifting bracket](job-bracket/README.md) | same numbers. The program's own fatigue life, which the report does not use, needs a later version |
| ✔ | [Stepped shaft with a keyway](job-shaft/README.md) | it makes a slightly different mesh: movement and frequencies the same, the shoulders within 3 % of the page, the end of the keyway up to 9 % higher. The fatigue is added up by hand there anyway |
| ✔ | [Post on a base plate](job-post/README.md) | same numbers |
| ◐ | [Steel platform](job-platform/README.md) | the quick model with beams gives the same numbers. **Buckling in shells is refused** |
| ◐ | [Sheet-metal channel](job-channel/README.md) | with triangles (`tri3`) as written. With quads at 4 mm the mesh fails at the holes, which PR 1563 cures |
| ✔ | [Frame under a motor and pump](job-frame/README.md) | same numbers |
| ✔ | [Lifting lug on a shackle pin](job-lug/README.md) | same numbers, with the tricks for the pushed pin. Friction with yielding needs PR 2140 and 2153 |
| ◐ | [Hub shrunk on a motor shaft](job-hub/README.md) | the press fit as written. The torque until it slips needs PR 2140 and 2153 |
| ✔ | [Shelf under a shock](job-shock/README.md) | same numbers |
| ✔ | [Fan on a console](job-fan/README.md) | same numbers |
| ◐ | [Plastic snap-fit hook](job-clip/README.md) | the force and the strain of the bent hook as written. The push until it snaps needs PR 2140 |
| ◐ | [Hydraulic cylinder](job-cylinder/README.md) | stress, yielding, bursting and what stays after an overload as written. **The life after an overload (step 3) needs a later version:** *Probe* gives the final state there for every increment |
| ✔ | [Hot pipe with an elbow](job-pipe/README.md) | same numbers |
| ✔ | [Pressure vessel on two saddles](job-saddle/README.md) | same numbers, but for step 2b, the loose saddle, which needs our branch |
| ✘ | [Open steel tank](job-tank/README.md) | the stress is as written, but **the buckling of its wall, which decides, is refused in shells** |
| ✔ | [Steel arm between hot tank and cold wall](job-hot-arm/README.md) | same numbers |
| ✔ | [Equipment bracket on a truck](job-truck/README.md) | same numbers |
| ◐ | [Bolted pipe flange with a gasket](job-flange/README.md) | the slice model as written. The sector needs *Growth rate* in a local size, which came later |
| ✘ | [Hanger on two preloaded bolts](job-bolt/README.md) | as on develop: without friction only. The job needs PR 2140, 2153, 2169 and 2183 |
| ◐ | [Column foot that opens on one side](job-foot/README.md) | with the help shown in `today.py`, same numbers. The job as written needs PR 2065 |
| ✔ | [Sheet-metal machine cover](job-cover/README.md) | made with it, the way through the app clicked through |
| ✔ | [Motor bracket milled from aluminium](job-motor/README.md) | made with it, by commands; not clicked through in the app |
| ✘ | [Bracket from a messy supplier file](job-cleanup/README.md) | needs our trials *Fit Bodies* and *Remove Details* |

## What is missing in v0.11.0, and what to do

| Missing | Until then |
|---|---|
| Buckling of shells (*Buckling* refuses them, and beams) | model the thin part in hex20 bricks, one layer thick, as the [stiffened plate](plate/README.md) does |
| *Fatigue* | read the stress and use the curve of your standard by hand, as in [session 8](course/README.md#session-8-one-whole-job-and-what-you-may-sign) |
| A temperature typed as a formula | let the program work the temperature out: a step *Coupled temperature–displacement* with the hot and the cold faces, as the [heated plate](heated-plate/README.md) |
| Stiffness, conduction or expansion that change with temperature | two solves, with the values for cold and for hot, to see how much it matters |
| *Mass Properties* | the weight: a step with *Gravity*, and its reactions ([how](runway/README.md#build-it-in-the-app)) |
| The warning when a new mesh has moved a set of typed numbers | make sets by clicking faces and bodies, never by typing numbers, in a part that is meshed again |
| Values at a point for an earlier increment: *Probe* gives the last one, whatever *Frame* says | move the slider *Increment* and read the picture and its legend, or *Path* |
| A material library inside the *Material* form | type the values, and the stress-free temperature with them |
| Opening files saved by a newer version | save the file with the oldest version that has to read it. Newer ones open older files |

## How it was checked

The release was downloaded from its page, its checksum compared, and run on our server. The examples and jobs: their scripts on v0.11.0 and on develop 24a0926a, output compared line by line. The clicks: by a script that presses the words on the screen, in the window built from the release's own source, 1500 × 940 points. **Nobody has done them on a Windows computer yet.** The screen there should be the same, but that is not checked.

`marks.py` writes this page and the line at the top of each page.
