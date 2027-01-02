"""Everyday steps in random order, on our own STEP parts (round 72, AI-assisted).

A sequence mixes: open a part, check it, mesh it (tet, linear or quadratic, at several sizes), make
face sets, a material and a section, supports, loads, load edits and steps, solve, undo, redo, and
save and reopen. After it, the model must be the one the commands still in force build when run
straight through, with nothing lost or changed:

- every undo takes back the command the sequence expects (the reply names it);
- a model saved, opened and saved again is the same (model.json, mesh.bin);
- at the end, the model, its mesh and its journal equal those of the straight-through run.

    FC=path/to/fieldcraft-cli PARTS=folder/with/steps python3 steps.py 0 100

PARTS holds STEP files of our own (made with SolidCraft recipes). Prints one line per sequence that
does not hold, and a count.
"""
import json, os, random, subprocess, sys, tempfile, zipfile

CLI = os.environ.get('FC', 'fieldcraft-cli')
PARTS = os.environ.get('PARTS', os.path.dirname(os.path.abspath(__file__)))
WORK = tempfile.mkdtemp(prefix='steps-')
# Commands that change the model and are taken back by undo. Queries, solves and files are not.
JOURNAL = ('model.units', 'geometry.open', 'geometry.faces.merge', 'mesh.', 'model.set.', 'model.material.', 'model.section.', 'model.boundary_condition.', 'model.load.', 'model.step.')
QUERY = ('geometry.check', 'geometry.bodies', 'model.info', 'model.check', 'model.mass', 'solve.', 'results.', 'file.', 'edit.')


def journalled(cmd):
    return cmd.startswith(JOURNAL) and not cmd.startswith(QUERY)


def run(cmds, tag):
    f = os.path.join(WORK, tag + '.json')
    json.dump([{"command": c, "params": p} for c, p in cmds], open(f, 'w'))
    x = subprocess.run([CLI, 'run', f, '--results'], capture_output=True, text=True, timeout=1800)
    try:
        out = json.loads(x.stdout)
    except ValueError:
        return None, (x.stderr or x.stdout)[-600:]
    if isinstance(out, dict):
        return out.get('results', []), out.get('error') or x.stderr[-600:]
    return out, None


FACES = {}


def faces(part):
    """The part's body and its faces with their normals and centres, from geometry.bodies."""
    if part not in FACES:
        r, err = run([("model.units", {"system": "mm-t-s-N-MPa"}), ("geometry.open", {"path": part}), ("geometry.bodies", {})], 'faces-' + os.path.basename(part))
        if err or not r:
            raise SystemExit(f'cannot read {part}: {err}')
        b = r[2][0]
        pairs = [e['name'].split('|') for e in b.get('edges', []) if e.get('name', '').count('|') == 1]
        FACES[part] = (b['name'], [f['name'] for f in b.get('faces', [])], max(hi - lo for lo, hi in zip(*b['bbox'])), pairs)
    return FACES[part]


def sequence(seed):
    """The random sequence (commands, with undo/redo/save/open among them) and what each undo should take back."""
    r = random.Random(seed)
    parts = sorted(os.path.join(PARTS, p) for p in os.listdir(PARTS) if p.endswith('.step'))
    part = r.choice(parts)
    body, names, size, adjacent = faces(part)
    cmds = [("model.units", {"system": "mm-t-s-N-MPa"}), ("geometry.open", {"path": part})]
    done = [c for c in cmds]  # in force
    undone = []
    floor = 2  # the part stays open (undoing the open is allowed, but not this test's question)
    expect = []  # (index in cmds, command an undo should take back)
    state = lambda: {c for c, p in done}
    def sets():
        live = []
        for c, p in done:
            if c == 'model.set.create':
                live.append(p['name'])
            elif c == 'model.set.delete' and p['name'] in live:
                live.remove(p['name'])
        return live
    names_of = lambda cmd: [p['name'] for c, p in done if c == cmd]
    k = 0
    for _ in range(r.randint(14, 36)):
        k += 1
        st = state()
        ready = {'model.step.create', 'model.section.create', 'mesh.tet.generate'} <= st
        # What can be done now, with how often it is chosen.
        can = [('mesh', 3), ('size', 1), ('check', 1)]
        if names:
            can += [('set', 4), ('local', 1)]
        if 'model.material.create' not in st:
            can.append(('material', 2))
        elif 'model.section.create' not in st:
            can.append(('section', 3))
        if sets():
            can += [("support", 3), ("load", 3), ("delete set", 1)]
        if names_of('model.load.create'):
            can.append(('edit load', 2))
        if names_of('model.boundary_condition.create') and names_of('model.load.create') and 'model.step.create' not in st:
            can.append(("step", 8))
        if adjacent and 'geometry.faces.merge' not in st and not sets():
            can.append(('merge', 1))
        if 'mesh.tet.generate' in st:
            can.append(('node set', 1))
        if len(done) > floor:
            can.append(('undo', 3))
        if undone:
            can.append(('redo', 3))
        can.append(('save', 2))
        if ready:
            can.append(('solve', 4))
        if ready and cmds and cmds[-1][0] == 'solve.static':
            can.append(('results file', 4))
        what = r.choices([w for w, _ in can], weights=[x for _, x in can])[0]
        c = None
        if what == 'mesh':
            c = ("mesh.tet.generate", {"size": round(size / r.choice([6, 8, 10, 14]), 3), "order": r.choice(["linear", "quadratic"])})
            # A command that changes nothing is not journalled, as the documentation says; nor is
            # one whose mesh comes out as the one before (a size the part's thickness overrides):
            # each mesh takes the other order than the mesh in force, so it differs.
            last = [x for x in done if x[0] == 'mesh.tet.generate']
            if last:
                c = ("mesh.tet.generate", {**c[1], "order": "linear" if last[-1][1]["order"] == "quadratic" else "quadratic"})
        elif what == 'size':
            c = ("mesh.size.global", {"size": round(size / r.choice([6, 9, 12]), 3)})
            if c in done[-1:]:
                continue
        elif what == 'set':
            c = ("model.set.create", {"name": f"S{k}", "geometry": [{"body": body, "face": f} for f in r.sample(names, r.randint(1, min(3, len(names))))]})
        elif what == 'material':
            c = ("model.material.create", {"name": "Steel", "elastic": {"type": "isotropic", "young": 210000, "poisson": 0.3}, "density": 7.85e-9})
        elif what == 'section':
            c = ("model.set.create", {"name": f"All{k}", "geometry": [{"body": body}]})
            cmds.append(c); done.append(c); undone.clear()
            c = ("model.section.create", {"name": "Solid", "set": f"All{k}", "material": "Steel", "kind": {"type": "solid"}})
        elif what == 'support':
            c = ("model.boundary_condition.create", {"name": f"B{k}", "type": "fixed", "target": {"set": r.choice(sets())}})
        elif what == 'load':
            c = ("model.load.create", {"name": f"L{k}", "type": "force", "distribution": "total", "target": {"set": r.choice(sets())}, "vector": [round(r.uniform(-1000, 1000), 1) for _ in range(3)]})
        elif what == 'edit load':
            name = r.choice(names_of('model.load.create'))
            old = [p for c2, p in done if c2 in ('model.load.create', 'model.load.edit') and p['name'] == name][-1]
            c = ("model.load.edit", {**old, "vector": [round(r.uniform(-1000, 1000), 1) for _ in range(3)]})
        elif what == 'step':
            c = ("model.step.create", {"name": "Load", "procedure": {"type": "static"}, "boundary_conditions": names_of('model.boundary_condition.create')[:1], "loads": names_of('model.load.create')[:2]})
        elif what == 'merge':
            a, b = r.choice(adjacent)
            if a == b:
                continue
            c = ("geometry.faces.merge", {"name": f"M{k}", "faces": [{"body": body, "face": a}, {"body": body, "face": b}]})
            names = [n for n in names if n not in (a, b)] + [f"merge:M{k}"]
        elif what == 'local':
            c = ("mesh.size.set", {"name": f"Z{k}", "size": round(size / r.choice([15, 25]), 3), "faces": [{"body": body, "face": r.choice(names)}]})
        elif what == 'node set':
            c = ("model.set.create", {"name": f"N{k}", "nodes": sorted(r.sample(range(1, 40), 3))})
        elif what == 'delete set':
            used = {json.dumps(p) for c2, p in done if not c2.startswith('model.set.')}
            free = [n for n in sets() if not any(json.dumps(n) in u for u in used)]
            if not free:
                continue
            c = ("model.set.delete", {"name": r.choice(free)})
        elif what == 'undo':
            cmds.append(("edit.undo", {}))
            last = done.pop()
            undone.append(last)
            expect.append((len(cmds) - 1, last[0]))
            continue
        elif what == 'redo':
            cmds.append(("edit.redo", {}))
            done.append(undone.pop())
            continue
        elif what == 'save':
            f = os.path.join(WORK, f"s{seed}-{k}.fieldcraft")
            cmds += [("file.save", {"path": f, "results": False}), ("file.open", {"path": f}), ("file.save", {"path": f + '2', "results": False})]
            undone.clear()
            floor = len(done)
            expect.append((len(cmds) - 1, ('same', f, f + '2')))
            continue
        elif what == 'check':
            cmds.append(("geometry.check", {}))
            continue
        elif what == 'solve':
            cmds.append(("solve.static", {"step": "Load"}))
            continue
        elif what == 'results file':
            f = os.path.join(WORK, f"r{seed}-{k}.fieldcraft")
            probe = ("solve.probe", {"step": "Load", "nodes": [1, 2, 3]})
            cmds += [probe, ("file.save", {"path": f, "results": True}), ("file.open", {"path": f}), probe]
            undone.clear()
            floor = len(done)
            expect.append((len(cmds) - 1, ('probe', len(cmds) - 4)))
            continue
        if c is None:
            continue
        cmds.append(c)
        if journalled(c[0]):
            done.append(c)
            undone.clear()
    return part, cmds, done, expect


def parts_of(f):
    z = zipfile.ZipFile(f)
    model = json.loads(z.read('model.json'))
    mesh = z.read('mesh.bin') if 'mesh.bin' in z.namelist() else b''
    journal = json.loads(z.read('journal.json')).get('commands', []) if 'journal.json' in z.namelist() else []
    return model, mesh, journal


def judge(seed):
    part, cmds, done, expect = sequence(seed)
    a_file, b_file = os.path.join(WORK, f"a{seed}.fieldcraft"), os.path.join(WORK, f"b{seed}.fieldcraft")
    ra, ea = run(cmds + [("file.save", {"path": a_file, "results": False})], f"a{seed}")
    rb, eb = run(done + [("file.save", {"path": b_file, "results": False})], f"b{seed}")
    name = f"seed {seed} ({os.path.basename(part)}, {len(cmds)} steps)"
    # A solve the mixed telling asks for and refuses (node sets a remesh left empty, everything
    # held) is not compared: the straight telling does not solve.
    if ea and not eb and isinstance(ea, dict) and ea.get('command') == 'solve.static':
        return None
    if ea or eb:
        same = lambda e: (e.get('command'), e.get('error')) if isinstance(e, dict) else str(e)
        if (ea is None) != (eb is None) or (ea and eb and same(ea) != same(eb)):
            return f"{name}: one telling fails, the other not: mixed: {ea} | straight: {eb}"
        return None  # both refuse the same: a model the program cannot take, not our question
    bad = []
    for i, what in expect:
        if isinstance(what, tuple) and what[0] == 'probe':
            before, after = ra[what[1]], ra[i]
            pick = lambda x: [(n['node'], n.get('displacement'), n.get('von_mises')) for n in x.get('nodes', [])] if isinstance(x, dict) else x
            if pick(before) != pick(after):
                bad.append(f"results after save and reopen differ at step {i}")
        elif isinstance(what, tuple):
            _, f1, f2 = what
            m1, x1, _ = parts_of(f1)
            m2, x2, _ = parts_of(f2)
            if m1 != m2 or x1 != x2:
                bad.append(f"saved, opened and saved again differs (step {i})")
        else:
            got = ra[i].get('undone') if i < len(ra) and isinstance(ra[i], dict) else None
            if got != what:
                bad.append(f"undo at step {i} took back {got}, expected {what}")
    ma, xa, ja = parts_of(a_file)
    mb, xb, jb = parts_of(b_file)
    if ma != mb:
        keys = sorted(k for k in set(ma) | set(mb) if ma.get(k) != mb.get(k))
        bad.append(f"model differs in {keys}")
    if xa != xb:
        bad.append(f"mesh differs ({len(xa)} against {len(xb)} bytes)")
    strip = lambda j: [(c['command'], c.get('params')) for c in j]
    if strip(ja) != strip(jb):
        bad.append(f"journal differs ({len(ja)} against {len(jb)} commands)")
    return f"{name}: " + '; '.join(bad) if bad else None


if __name__ == '__main__':
    lo, hi = (int(a) for a in sys.argv[1:3]) if len(sys.argv) > 2 else (0, 20)
    found = 0
    for s in range(lo, hi):
        try:
            msg = judge(s)
        except Exception as e:  # a crash of this script is a finding too
            msg = f"seed {s}: the check itself failed: {e!r}"
        if msg:
            found += 1
            print(msg, flush=True)
    print(f"{hi - lo} sequences, {found} that do not hold")
