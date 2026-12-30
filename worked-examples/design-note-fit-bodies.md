# Design note (draft): Fit Bodies and Remove Body

*Draft for the maintainers, not yet posted. Fork branch `claude/prototypes`. AI-assisted.*

## What it is for

An imported assembly often has parts that overlap a little, stand a little apart where they should touch, or
appear twice, along with leftovers nobody needs. Today FieldCraft can find most of these (PR 1656, #2289), but
fixing them means going back to CAD. Two commands fix them in FieldCraft, on the B-rep, with what changed stated:

- `geometry.bodies.fit {"body", "to", "max_gap"?, "preview"?, "name"?}`: the planar faces of `body` that face
  `to` across a gap of at most `max_gap` move onto it (SolidCraft's Offset Face), and where the two overlap the
  overlap is cut out of `body` (Combine, cut, `to` kept). The reply names each face, its gap and the volume
  change, and checks that change against what was found. `preview` changes nothing.
- `geometry.body.remove {"bodies"}` / `geometry.body.restore {"bodies"}`: bodies taken out of the model, out of
  every mesh, check and picture. Their meshes and set entries go as with Leave Out (#1516), and the reply names
  the sets and definitions that used them.

Both are one undo step each, and both are kept in the model and applied again whenever the design is built.

## What it adds to the model file

Two optional entries in the model (`model.json` inside the `.fieldcraft` file). Both are written only when
non-empty, as `midsurfaces` is:

```json
"fits": [
  {"name": "Fit1", "body": "Bracket", "to": "Base", "cut": true},
  {"name": "Fit2", "body": "Rib", "to": "Bracket", "offsets": [{"face": "F1:face:5", "distance": 0.0001}]}
],
"removed_bodies": ["Bracket copy", "Bolt", "Speck"]
```

- Faces are named by their persistent names, as midsurfaces and face merges name them.
- Distances are lengths in SI, converted with the model's units like every other length (`convert.rs`).
- The fit stores what was decided: which faces move, by how much, and whether an overlap is cut. It does not
  store the detection, so a reopened file gives the same geometry even if the detection changes later.

**No new file format version.** This follows the precedent of `midsurfaces`, which was added after format 8 as an
optional entry without a version bump.

## How files open

| File | Opened by | Result |
|---|---|---|
| Without fits or removed bodies | any version | unchanged: the entries are not written |
| With them | this version | the fits and removals are applied again on opening (after defeatures, before partitions), from the design as opened |
| With them | an older version | refused: the model's entries are `deny_unknown_fields`, so an older FieldCraft says the file has an unknown part rather than opening it without the fixes and giving other results |

If the maintainers prefer an older version to open such files and ignore the fixes, a format bump with a
migration step would let the older version say clearly that the file is newer. That is the maintainers' choice.

## Where it sits in the design pipeline

`datum::partitioned` builds the design from the file in a fixed order: defeatures, then **fits and removed
bodies** (new), then partitions, midsurfaces, face merges and splits. The new stage, `Design::fitted`:

1. starts from the design before any fit;
2. adds each fit's features to one copy of the timeline, in order, so fits of one body add up;
3. rebuilds once per fit, taking only the fitted bodies' new shapes;
4. leaves the removed bodies out.

It is skipped when nothing changed. A fit that no longer applies (its face is gone after a CAD update) is listed
in the design's errors (`fit Fit1`), and the other fits still apply.

## Checks

- **Tests:** a 0.1 mm gap closes (+120 mm³), a 0.2 mm overlap is cut (−240 mm³), a copy wholly inside another
  is refused with a pointer to Remove Body, and touching parts are refused. Two fits of one body add up. Both
  commands survive save and reopen, undo, and Restore.
- **Accuracy:** a plate held at its ends with a block pushed on top, meshed in tet10 at three sizes. After
  fitting, the block's top moves within 0.2 % of the model whose parts touched from the start, and stresses away
  from the joint stay within the reference's own 2–5 % mesh scatter.
- **A messy supplier file** (overlap, gap, duplicate, loose bolt, speck, small fillets, engraving) runs from STEP
  to a result inside FieldCraft, with the upright's stress within 2 % of the hand calculation.

## Open questions for the maintainers

1. Should older versions refuse such files (as now) or open them without the fixes after a format bump?
2. Should Fit also handle curved faces (a shaft in a bore), or only planes as now, leaving curved gaps to contact?
3. Should Remove Body and Leave Out become one command with a choice (out of the analysis, or out of the model)?
