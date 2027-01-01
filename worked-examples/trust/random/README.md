# Random jobs: run them after each round of merges

Programs that put models together at random and ask for an answer that must hold, whatever the model. They found what no hand-picked case had: [what they found](../coverage.md#two-and-three-steps-put-together-at-random-1-january-2027). AI-assisted.

## Run them

```
FC=path/to/fieldcraft-cli python3 all.py          # about half an hour
FC=path/to/fieldcraft-cli python3 all.py quick    # about 4 minutes
FC=... python3 all.py save "develop abc123"       # and keep the counts under that name
```

`all.py` prints one line for each kind of job, below it what earlier versions had where that differs, and the first models that are wrong. **A count that differs is a question, not yet a fault:** look at the model's number. The same number always gives the same model.

| Word in the counts | Meaning |
|---|---|
| ok | the answer holds |
| refused | the program says that it cannot, in every telling. Look now and then whether the reasons are still good ones |
| CHAIN REFUSED, REFUSED ONCE, refused without reason | the same model solves when it is told another way. A fault, or a model that really stands on the edge |
| DIFFERENT, LOOK | the answers do not agree. Look first |
| friction | jobs with friction, whose end depends on the way. Not judged |

## One kind alone

| Script | What it asks |
|---|---|
| `vib.py 0 200` | frequencies, a sweep, a shock in time: the same when turned, in other units, finer |
| `heat.py 0 100` | temperatures, steady and over time, and their stress: the same; heat in is heat out; a long time is the steady state |
| `mixed.py 0 200` | solids, shells and beams under still loads, and buckling: the same; loads and reactions balance |
| `fuzz.py 0 100`, with `more` also stiff points | two and three steps against one step with the same loads |
| `path.py 0 100` | yielding, friction, large movements: the same way in steps and in one |
| `thin.py 0 100` | shells and beams: each step against the sum of its loads |
| `plane.py`, `turn.py`, `sweep.py 150` | glued parts between inclined symmetry planes, against the exact movement |
| `fric2.py 2000 2200 out.json`, `fric3.py 3000 3100 out.json`, `press.py contact` | contact: which jobs a version solves |
| `react.py` | reactions at an inclined frictionless support ([#2390](https://github.com/tangency-labs/fieldcraft/issues/2390)) |

`world.py` makes the models for the first three. To look at one model: `python3 -c "import mixed; print(mixed.judge(21))"`.

**Not in them:** explicit dynamics, flow, electromagnetics, large movements of shells and beams (refused today), contact in the mixed models.

**In FieldCraft's own tests:** a small version in Rust, 280 models in half a second, is ready on our branch [`claude/random-tests`](https://github.com/Wookie1974/fieldcraft/blob/claude/random-tests/crates/solver/tests/random.rs). It is not handed in.
