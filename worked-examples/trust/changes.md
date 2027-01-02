# Does the result still belong to the model?

> **In the official release v0.11.0:** ◐ works with a change. Written for develop. **In the release a set typed as node or element numbers is not marked when the mesh is made again**. [All pages](../release.md)

Real work is changing a model over and over. Here everything one usually changes was changed after a solve, one thing at a time, and looked at in the window, the pictures, the tables, the exports and through scripts. 31 December 2026, develop 816c2382 with our open pull requests. AI-assisted.

**In one sentence:** change anything in FieldCraft itself and the old result says that it is old, and a lost support or load is named. **The exception is a changed CAD file:** after opening it again, mesh again and look at every support and load yourself.

## Old results

A plate with a block tied to it, solved, then changed. *Marked* means: the window says that the model changed since the solve.

| What was changed | Contour, moved shape, animation, reactions | *Probe*, paths, linearized stress, differences, XY plots, CSV, VTU | Saved picture |
|---|---|---|---|
| Material of a part, or a number in the material | marked | refused, with the reason | warns with PR 1956; silent on develop |
| Shell thickness, shell offset | marked | refused | the same |
| Size of a load; load taken out of the step; the face of a load | marked | refused | the same |
| A support | marked | refused | the same |
| A tie, changed or deleted; a point mass added | marked | refused | the same |
| Element size; one node moved | marked | refused | the same |
| CAD file longer; part cut into cells | marked | refused | the same |
| Name of a load | marked, to be safe | refused | the same |
| **Rightly still current:** nothing changed; changed and changed back; other units; a new load that no step uses; a new reference plane | | | |

**Two load cases on one model:** a change to one load makes only the cases that use it old. A step cannot be duplicated yet; make a new one with *Create Step*, which picks from the same loads.

**What it cannot know:** a picture or table that is already in your report. Make them all after the last solve.

## What stays open on the screen after a change

Everything the window keeps open beside a result was checked on 1 January 2027 (develop 24a0926a with our PR 2361), on the cantilever: solved, a node clicked, *Reactions* open, a path sampled, a linearized stress open. Then one change each. *Follows* means it shows the new numbers once solved again; *stale* means it says so; *closes* means it goes away and can be asked again.

| Change | Legend | Clicked node | *Reactions* | Path plot | A result's card (linearized stress, fatigue, mass) |
|---|---|---|---|---|---|
| Load changed, not solved | stale | closes | stale | stale: "sample again" | closes |
| Load changed, solved again | follows | closes; click again | follows | stale: "sample again" | closes |
| Undo after solving | stale | closed | stale | stale | closed |
| New mesh, not solved | stale | closes | **closes** (before: stale, with sums of the old result over the new nodes, numbers of nothing) | stale | closes |
| New mesh, solved again | follows | closes | follows | stale | closes |
| Material changed, not solved / solved again | stale / follows | closes | stale / follows | stale | closes |
| Saved | unchanged | unchanged | unchanged | unchanged | unchanged |
| Opened again, or another model opened | from the file | closed | closed | closed | closed |

On develop without PR 2361 the clicked node and *Reactions* keep the first solve's numbers in every row, unmarked. Nothing else shown stays silently old. The reply cards of checks (*Check Model* and the like) are read again after every change, as they describe the model, not a result.

## Do supports, loads, sections and ties stay where they were?

| What happens | Result |
|---|---|
| New mesh, other size or order | everything follows its face, and the total force stays the same. Sets of picked node numbers are marked, and the solve is refused until they are picked again |
| Set, load, support or material renamed | everything that uses it follows; same reactions |
| Something deleted that is in use | refused, and the users are named |
| **Changed and solved again, with the table of *Reactions* or a clicked node's values still open** | **on develop they keep the old numbers, without a mark** ([case 70](silent.md)). Press *Reactions* again, click the node again. Our PR 2361 cures it: see the next section |
| A section deleted | accepted; the check names the elements without one, and the solve is refused |
| A load, support, set, material or section duplicated | an equal copy, in any unit. A copied load acts only once a step lists it, and the check and the solve say when none does. Two sections on the same elements are refused |
| A body hidden in the view | **it is still solved.** Hiding is for looking only. To leave a body out, remove its mesh and take it out of the sets |
| The mesh of one body removed | the check names every set, tie and load that lost its place; the solve is refused |
| **Temperatures or stresses copied in with *Map Initial Field*, then a new mesh** | **they stay on the old node numbers.** With a finer mesh that is a wrong place each, and nothing is said: 0.0075 mm instead of 0.0600 ([case 66](silent.md)). Copy them again after every new mesh, and after the step they came from was changed |
| A part cut into cells, or the cut suppressed or deleted | what was on the old bodies is named, one by one; the solve is refused until it is picked again |
| **CAD file: part longer, or with a new hole** | right after a new mesh |
| **CAD file: bodies in another order** | right, they are found by name |
| **CAD file: any change, solved without a new mesh** | **the old shape is solved.** A plate that grew from 100 to 120 mm still sinks 0.093 mm; right is 0.162. The check and the solve say nothing on develop ([case 62](silent.md)) |
| **CAD file: a body removed** | **its mesh stays and is solved with the rest,** also after the other parts were meshed again. Nothing is said on develop (also case 62) |
| **STEP file: a notch cut into it** | **support and load can change places.** STEP has no names for faces, so they are numbered, and the notch numbered them anew. The largest stress reads 30 MPa; right is 51. Opening the file warns once; the check and the solve say nothing on develop ([case 63](silent.md)) |

[PR 2308](https://github.com/tangency-labs/fieldcraft/pull/2308) makes the check and every solve say so in the last three cases, until the mesh is made again and the faces are looked at. A SolidCraft file keeps real names for its faces and has less of the problem.

A [prototype](follow.md) goes further: loads and supports follow their faces by themselves, and what is not certain is asked.

**After every changed CAD file, four steps:** open it, read what the opening says, mesh **all** bodies again, and click through every support, load and tie with the picture in view. Then compare the reactions, forces **and moments**: in the last case the moment at the support was 0 instead of 20,000 N mm.

## Save, reopen, undo

| | Result |
|---|---|
| Save, close, open | inputs and results identical to the last digit; an old result comes back marked as old |
| Solve again after opening | the same numbers |
| Undo and redo, also across a solve | the same inputs, and the result is current again when the model is the one that was solved |
| Units switched and saved | the same model: the file for Abaqus comes out identical |
| CAD file changed while the model was closed | opening the model says so once. With [PR 2308](https://github.com/tangency-labs/fieldcraft/pull/2308) it stays said |

## Run it again

`silent8.py` has the longer plate and the notch, with the parts in `changed/`. The other rows were run through the same commands the app uses.
