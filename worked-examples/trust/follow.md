# A setup that follows its faces: prototype

After a changed STEP file, FieldCraft today keeps the numbers of the faces and not the faces ([why that goes wrong](changes.md)). PR 2308 says so, and you pick everything again. This prototype finds the faces by itself. It is on the fork branch [`claude/follow-faces`](https://github.com/Wookie1974/fieldcraft/tree/claude/follow-faces), on top of PR 2308, and is offered to nobody yet. AI-assisted, 31 December 2026.

**In one sentence:** a face that is still where it was keeps its loads and supports by itself, a face that moved asks for one yes, and where two faces fit equally the program lists both and never chooses.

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

In all nineteen changes, and two more on a part like a stair, no load or support landed on a wrong face by itself. In nine of them the model was solved: displacement, stress and reactions are the same as those of a model set up from scratch on the changed part.

**While something waits, a new mesh is not solved.** That holds also when only one of two bolt holes waits: a bracket held by one bolt would solve and look normal.

## How it decides

- **Same face:** it lies on the same plane, cylinder, cone, sphere or ring, at least half of it is still there, and it still borders its old neighbours. New faces between them, such as a new fillet, are fine.
- **Likely:** it is gone from its place, and exactly one new face is of the same kind, faces the same way, has the same size and the same neighbours, and suits no other missing face.
- **Everything else** waits, with up to eight candidates and where they are.

## What it cannot do yet

- It needs the old file. It has it while the model is open, and in a model saved with a copy of its geometry. A model that was closed and has no copy falls back to the warnings of PR 2308.
- There is no window for it. `geometry.follow` is a command; the app would show old and new face side by side and ask for a yes.
- It goes by place and shape, not by meaning. If a different face now stands exactly where the old one was, with the same neighbours, it takes the load.
- Free-form faces follow only where they are still in place. Partitioned bodies and merged faces are left to the warnings.

## Who else works on this

[PR 2135](https://github.com/tangency-labs/fieldcraft/pull/2135) by smathles, for #1878, moves a setup by a list the user writes: this face becomes that one. It leaves out matching by likeness on purpose. The two fit together: this prototype could write that list. SolidCraft has done the same for its linked STEP files since today.
