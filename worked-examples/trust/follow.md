# A setup that follows its faces: prototype

After a changed STEP file, FieldCraft today keeps the numbers of the faces and not the faces ([why that goes wrong](changes.md)). PR 2308 says so, and you pick everything again. This prototype finds the faces by itself. It is on the fork branch [`claude/follow-faces`](https://github.com/Wookie1974/fieldcraft/tree/claude/follow-faces), on top of PR 2308, and is offered to nobody yet. AI-assisted, 31 December 2026.

**In one sentence:** a face that is still where it was keeps its loads and supports by itself, a face that moved asks for one yes, and where two faces fit equally the program lists both and never chooses.

![The list after a changed file: three faces wait, drawn in red where they were](follow/waiting.png)

The list opens by itself. Red lines show where each face was. *Yes to the likely* moves those with one candidate. The hole below has two, so it stays until you say which:

![One hole left, with two candidates](follow/choose.png)

## Tried on a bracket

A base of 100 × 60 × 10 mm with two bolt holes, a wall with a pin hole, a fillet between them. Supports, loads and sets on nine places. The file was changed, written again as STEP and opened.

| Change | Follows by itself | Asks | Says it is gone |
|---|---|---|---|
| **Notch in the loaded end** | everything; the end is two pieces now, both keep the load | | |
| **Pin hole 5 mm higher** | the rest | pin hole: one candidate, one yes | |
| **Rib between base and wall** | everything; the fillet is in two pieces | | |
| **Base 20 mm longer** | the rest; top, bottom and sides say how much they grew | the end: one candidate, one yes | |
| **Fillet removed** | the rest | | the fillet |
| Same part, holes drawn in another order | everything | | |
| One bolt hole moved | the rest | that hole: one yes | |
| Both bolt holes moved | the rest | **both holes, with two candidates each.** Nothing tells them apart | |
| Pin hole larger | the rest | pin hole: the candidate has another size | |
| Longer, and a step cut where the end was | the rest | end and bottom. A wall stands where the end was, and is another face | |
| Longer, with rib and notch together | the rest | the end, three candidates | |
| Third bolt hole; a slot through the wall; a round dimple | everything | | |
| Chamfer along the end | the rest | end and bottom | |
| Whole part moved by 7 mm | top, bottom, sides | the rest | |

## Then we tried to fool it

Eight more kinds of part, 40 changes, every single face named.

| Part | Changes | Result |
|---|---|---|
| Symmetric plate, four equal holes | longer, one hole moved, all moved, a fifth hole | moved ones ask; with all four moved, each hole lists all four |
| Turned shaft with a keyway | longer seat, thicker middle, first two steps swapped, a step added at the front or the end, no keyway | seats that shifted ask |
| Bent sheet, 2 mm | 3 mm thick, higher, longer, a slot | the inside of each bend asks when the sheet gets thicker |
| **Row of three equal ribs** | **moved on by exactly one pitch,** a fourth rib, one removed, closer together, moved back | **fooled the first version:** two ribs stand where their neighbours stood, so it kept them and sent the first rib to the far end. Now all of them ask, each with both places |
| Housing with four bosses | one boss moved, one removed, taller | one yes for all bosses |
| Assembly of four bodies | one added, one removed, another order, one renamed, two names swapped, one moved | added and reordered: nothing to ask. Renamed: recognised by its shape and place. Swapped: asks, and says that the other body stands there now |
| **Plain plate** | **made longer by a narrower piece,** a pocket, a boss, a step | **fooled the first version:** the load stayed on the shoulder with a quarter of its area. Now it asks: shoulder or new end |
| Flange with a bolt circle | the gap in the circle moved, full circle, eight holes instead of six | asks for all holes when one moved |

**In all 61 changes, two of them on a part like a stair, no load or support lands on a wrong face without a question.** In nine changes of the bracket the model was solved: displacement, stress and reactions are the same as those of a model set up from scratch on the changed part.

**While something waits, a new mesh is not solved.** That holds also when only one of two bolt holes waits: a bracket held by one bolt would solve and look normal.

## How it decides

- **Same face:** at least half of it still lies on the same plane, cylinder, cone, sphere or ring, and it still borders its old neighbours. New faces between them, such as a new fillet, are fine.
- **It asks all the same** when an equal face moved, because that one could be this one, or when a tenth or more of a flat face was built upon and what was built ends in a face like it.
- **Likely:** it is gone from its place, and exactly one new face is of the same kind, faces the same way, has the same size and the same neighbours, and suits no other missing face.
- **Everything else** waits, with up to eight candidates and where they are.

## The old file is not needed

A model on a STEP or IGES file is saved with a copy of that file inside. FieldCraft could do that before, on request; in the prototype it is the default for these files. The file format stays as it is. A STEP file packs to about a quarter of its size: 15 to 20 kB for the parts of our example jobs. One thing to know: whoever gets the model gets the geometry too. Saving with *references only* is still possible, and then a file changed while the model was closed gives only the warnings of PR 2308.

## What still fails, or asks too much

- **It goes by place and shape, not by meaning.** One of several equal faces is removed and the rest close up, such as three ribs becoming two at the first two places: nothing in the file tells that they moved, and they are taken for the same ribs. The same holds for a symmetric part that was turned round.
- One boss moved asks about all equal bosses. One yes settles them, but it is a long list.
- A part that was moved and changed at the same time asks about nearly everything.
- A body that was renamed and changed at the same time is not recognised.
- A body that is gone: its loads and its old mesh stay, and the check says so (PR 2308).
- Edges follow only where they are clear; corners only where they are.
- Free-form faces follow only where they are still in place. Partitioned bodies and merged faces are left to the warnings.
- Tried on parts of up to 27 faces, all made for this test. Not yet on a large assembly or on a file from another CAD program.

## Who else works on this

[PR 2135](https://github.com/tangency-labs/fieldcraft/pull/2135) by smathles, for #1878, moves a setup by a list the user writes: this face becomes that one. It leaves out matching by likeness on purpose. The two fit together: this prototype could write that list. SolidCraft has done the same for its linked STEP files since today.
