# Random jobs of two and three steps

What they found is in [What is proven](../../trust/coverage.md#two-and-three-steps-put-together-at-random-1-january-2027). Set `FC` to the command line tool. AI-assisted.

| Script | What it does |
|---|---|
| `fuzz.py 0 100` | glued parts and contact: the last step against one step with the same loads; with `more` at the end also stiff points, connectors and temperature fields |
| `path.py 0 100` | yielding, friction, large movements: the same way in steps and in one step |
| `thin.py 0 100` | shells and beams: each step against the sum of its loads |
| `fric2.py 2000 2200 out.json`, `fric3.py 3000 3100 out.json` | jobs with friction, small and large movements: which ones a version solves |
| `press.py contact` | a small block pressed on a larger one, large movements |
| `plane.py`, `turn.py` | glued parts between inclined symmetry planes, against the exact movement and against the same part along the axes |
