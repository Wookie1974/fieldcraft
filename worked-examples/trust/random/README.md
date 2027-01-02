# Random jobs: run them after each round of merges

Programs that put models together at random and ask for an answer that must hold, whatever the model. They found what no hand-picked case had: [what they found](../coverage.md#two-and-three-steps-put-together-at-random-1-january-2027). AI-assisted.

## Run them

```
FC=path/to/fieldcraft-cli python3 all.py          # about 45 minutes
FC=path/to/fieldcraft-cli python3 all.py quick    # about 6 minutes
FC=... ONLY="heat,written" python3 all.py           # only the kinds with these words in their name
FC=... python3 all.py save "develop abc123"       # and keep the counts under that name
```

`all.py` prints one line for each kind of job, below it what earlier versions had where that differs, and the first models that are wrong. **A count that differs is a question, not yet a fault:** look at the model's number. The same number always gives the same model.

| Word in the counts | Meaning |
|---|---|
| ok | the answer holds |
| refused | the program says that it cannot, in every telling. Look now and then whether the reasons are still good ones |
| CHAIN REFUSED, REFUSED ONCE, refused without reason | the same model solves when it is told another way. A fault, or a model that really stands on the edge |
| DIFFERENT, LOOK | the answers do not agree. Look first |
| told | the file could not carry something, and the program said what |
| friction | jobs with friction, whose end depends on the way. Not judged |

## One kind alone

| Script | What it asks |
|---|---|
| `steps.py 0 100` | everyday steps in random order on our own STEP parts (open, check, mesh, face sets, merges, sizes, supports, loads, edits, steps, solve, undo, redo, save and reopen): every undo takes back what it should, a model saved and reopened is the same, results read the same after a reopen, and at the end model, mesh and journal equal the straight-through run. `PARTS=` a folder of STEP files (the round-69 walkthrough parts: bracket, plate, tube, stepped plate). 130 sequences held on develop 24a0926a (2 Jan 2027) |
| `vib.py 0 200` | frequencies, a sweep, a shock in time: the same when turned, in other units, finer |
| `heat.py 0 100` | temperatures, steady and over time, and their stress: the same; heat in is heat out; a long time is the steady state |
| `mixed.py 0 200` | solids, shells and beams under still loads, and buckling: the same; loads and reactions balance |
| `fuzz.py 0 100`, with `more` also stiff points | two and three steps against one step with the same loads |
| `path.py 0 100` | yielding, friction, large movements: the same way in steps and in one |
| `thin.py 0 100` | shells and beams: each step against the sum of its loads |
| `kinds.py 0 200` | every kind of solid element, against exact answers |
| `flat.py 0 200` | flat and round models, also against solids |
| `ortho.py 0 200` | materials with another stiffness along each axis |
| `bolt.py 0 60` | a bolt tightened by cooling, in contact with two plates |
| `read.py 0 200` | what is read out afterwards, each number worked out anew |
| `line.py 0 200` | the stress along a line that starts on a face |
| `files.py 0 300` | written out, read back and solved again |
| `plane.py`, `turn.py`, `sweep.py 150` | glued parts between inclined symmetry planes, against the exact movement |
| `fric2.py 2000 2200 out.json`, `fric3.py 3000 3100 out.json`, `press.py contact` | contact: which jobs a version solves |
| [meshing](meshing.md) (Rust, on branch `claude/mesh-fuzz`) | parts and pairs of blocks meshed by every route at two sizes: volume, area, bodies, cracks, and what is said; a pull on each |
| `react.py` | reactions at an inclined frictionless support ([#2390](https://github.com/tangency-labs/fieldcraft/issues/2390)) |

`world.py` makes the models for the first three. To look at one model: `python3 -c "import mixed; print(mixed.judge(21))"`.

**Not in them:** explicit dynamics, flow, electromagnetics, large movements of shells and beams (refused today), contact in the mixed models, fibres at an angle to the axes, Nastran and LS-DYNA files.

**In FieldCraft's own tests:** a small version in Rust, 280 models in half a second, is ready on our branch [`claude/random-tests`](https://github.com/Wookie1974/fieldcraft/blob/claude/random-tests/crates/solver/tests/random.rs). It is not handed in.
