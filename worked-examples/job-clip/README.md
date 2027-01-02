# Job: a plastic snap-fit hook

> **In the official release v0.11.0:** ◐ works with a change. The force and the strain of the bent hook as written. The push until it snaps needs PR 2140. [All pages](../release.md)

*Example report, written as for a client. The hook is calculation example I of a plastics maker's design guide; the edge it meets is ours. FieldCraft with all our open pull requests, branch
[`claude/all-ready-check`](https://github.com/Wookie1974/fieldcraft/tree/claude/all-ready-check) (31 December 2026). AI-assisted. It shows a way of working; it does not replace a check by the engineer who signs.*

## Result

**The hook survives, but it takes about 90 N to push it in, not 59 as the design guide says.** The guide leaves out that the hook turns as it bends, and that friction pushes back along it.

| Polycarbonate hook, undercut 2.4 mm, friction 0.6 | Design guide | By hand, with the turning | FieldCraft |
|---|---|---|---|
| Bending it back by 2.4 mm | 32.5 N | 32.5 N | 33.2 N |
| Strain at the root | 2.0 % (4 % allowed once) | 2.0 % | 2.1 to 2.2 % beside the root |
| **Largest push** | **59 N** | **101 N** | **88 to 92 N**, five meshes |
| The same with friction 0.3 | 35 N | 58 N | 42 N |
| The same without friction | 19 N | 25 N | 20 N |

**What can be signed:** the force and the strain of the bending. Three ways agree.

**What cannot be signed yet:** the push, closer than "90 to 100 N". It depends most on friction, and the guide's 0.6 for polycarbonate on itself is a rough value. Creep, age and heat are not looked at either.

Source: *Snap-Fit Joints for Plastics, a Design Guide* (Bayer MaterialScience, [copy at MIT](https://fab.cba.mit.edu/classes/S62.12/people/vernelle.noel/Plastic_Snap_fit_design.pdf)), pages 15 to 17: hook 19 mm long, 9.5 wide, 3.28 thick at the root and half of
that at the end, lead-in 30°, stiffness 1,815 MPa at 2 % strain, friction 0.5 × 1.2. Poisson's ratio 0.38 and the round edge of 3 mm radius are ours.

## Step 1: bend it back

| | Force | Strain, 2 to 4 mm from the root |
|---|---|---|
| By hand: a beam that gets thinner | 32.5 N | 2.0 % |
| FieldCraft, linear step, two meshes | 33.3 and 33.2 N | 2.1 % |
| FieldCraft, large movements | 32.7 and 32.6 N | 2.1 to 2.2 % |

- **Right in the corner of the root the strain grows with every finer mesh** (2.55 %, then 2.88 %). It has no fillet there, so that number is no result ([rule 5](../trust/rules.md)). The guide asks for a fillet, for good reason.
- **The end of the hook turns by 13 degrees.** The lead-in was 30° and becomes steeper. That is what the guide leaves out.

## Step 2: push it in

![Push against travel](push.svg)

- **The push grows to about 90 N just before the crest, then falls** as the hook snaps over. The hand calculation with a stiff hook follows the same line and ends 10 % higher.
- **With friction the push also bends the hook the other way,** as it acts above the hook's middle. So the edge needs up to 44 N to hold it down, not 32.5.
- **Five meshes give 88.2 to 92.1 N.** The edge is moved, not pushed, so the step can follow the fall after the peak.

## A trap: *small movements*

The same step without *Nonlinear geometry* gives **61 N and never lets go**: after the crest it still shows 61 N, where the hook has long snapped over. Nothing is said. It looks right, because it nearly matches the guide's 59, which makes the
same mistake. It belongs to [case 12](../trust/silent.md), a step whose part moves too far for it.

## What got in the way

| | |
|---|---|
| With the contact as it starts, a round edge on a thin plastic hook does not solve: "the contact status alternates between two states". *Penalty scale* 0.05 instead of 1 cures it, and the message does not say so | no issue yet |
| *Incompatible modes* fail in the hook's squeezed end and once in the root of the finest mesh. The message says why. Plain elements in the hook, where nothing bends, help | known limit |
| On develop, friction 0.6 does not solve ("alternates between two states"); without friction it does, 20.7 N | PRs 2140, 2153, 2169 |
| An *explicit* step is no way out here: one-point elements bend badly, and two thirds of the energy went into holding their shape. The program says so | known limit, with a warning |

## Run it

`python3 clip.py`, `hand.py`, `snap.py`, `picture.py`. Set `FC` to the command line tool, built from the branch above. About three minutes.
