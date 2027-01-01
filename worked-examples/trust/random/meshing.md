# Random meshing jobs

Parts and small assemblies made at random and meshed by every route develop offers, at two sizes. Every mesh must be right, or be refused with a reason. AI-assisted.

## What it makes

Ten kinds, in turn, with random sizes:
- a plate with round through-holes;
- a block with a pocket;
- a stepped shaft;
- a plate with ribs;
- a box with rounded upright edges;
- an open thin-walled box;
- a plain block;
- two blocks, one standing on the other: touching, pressed 0.05 mm into it, or 0.02 mm apart.

The volume and surface area of each part are worked out by hand.

## What it checks

Each mesh is checked on six points:
- **Bodies:** every body has elements; none is lost.
- **Validity:** every element is valid (`mesh.verify`).
- **Volume:** against the part's. Within 0.5 % for flat parts, 3 % for curved ones, where a coarse mesh cuts the chords.
- **Surface area:** of the mesh's skin, quadratic faces over their facets, within the same limits. A join of two bodies takes the touching faces off the skin, and counts as right.
- **Touching bodies:** joined (no cracks in `mesh.check.duplicates`), or named as loose or cracked in the reply.
- **Overlapping bodies:** said.

A refusal is fine when it gives a reason.

Routes: `mesh.tet.generate` (tet4 and tet10), `mesh.hex.generate`, `mesh.cells` (auto), and `mesh.hex.octree`. Sizes: a coarse one (a quarter of the part's size, not under its smallest wall) and a fine one (half the smallest wall). Some routes are slow, so to keep a run near an hour:
- the octree runs at the coarse size on every second part;
- tetrahedra run at the fine size on every fifth part.

`mesh_fuzz_solve` also pulls a block, a shaft and a holed plate with 1,000 N on each route. It compares the mean end movement with P L / (E A) for the block, and with tet10 at the fine size for the others.

## Run it

The program is Rust, in the engine's tests: [`crates/engine/src/cmd/mesh_fuzz.rs`](https://github.com/Wookie1974/fieldcraft/blob/claude/mesh-fuzz/crates/engine/src/cmd/mesh_fuzz.rs) on the fork branch `claude/mesh-fuzz`, on develop. It is not handed in. It needs SolidCraft's script kernel to make the parts, which the command line cannot reach, so it is not a Python script like the others here.

```
FC_FUZZ_N=200 FC_FUZZ_SEED=1 FC_FUZZ_OUT=out.jsonl \
  cargo test -p fieldcraft-engine --lib mesh_fuzz -- --ignored --nocapture
```

| Variable | Meaning |
|---|---|
| `FC_FUZZ_N` | parts (200 is about an hour on 12 cores in three shards) |
| `FC_FUZZ_SEED` | the same seed always makes the same parts |
| `FC_FUZZ_SHARD=k/m` | the parts `i` with `i % m == k`: run several side by side |
| `FC_FUZZ_ONLY` | only the parts whose name holds this, such as `touch` or `rounded-154` |
| `FC_FUZZ_SIZES=a,b` | these sizes instead, every route at each: to look at one part |
| `FC_FUZZ_REPLY=1` | keep each mesher's whole reply in the record |

Each line of `out.jsonl` is one mesh: the part, route, size, verdict, volume and area with their errors, cracks, lost bodies and what the mesher said. `TALLY` lines at the end count the verdicts. To test our pull requests, cherry-pick the study onto a branch that merges them, as we did.

## Results, 1 January 2027

200 parts, seed 1, 1,380 meshes on develop 24a0926a.

| Route | Right | Refused, with a reason | Wrong, nothing said |
|---|---|---|---|
| Structured Hex (`mesh.hex.generate`) | 397 | 1 ("no structured hex method fits") | 0 |
| Partitioned (`mesh.cells`) | 358 | 0 | 40: two overlapping blocks are tied with no word about the overlap |
| Octree (`mesh.hex.octree`) | 74 | 5 ("inverted or flat after 3 tries", "regions meet where the part has no corner") | 21: 20 touching pairs left cracked ([#1996](https://github.com/tangency-labs/fieldcraft/issues/1996)); one rounded box 3.8 % too large at a coarse size ([#1488](https://github.com/tangency-labs/fieldcraft/issues/1488)) |
| Tet4 (`mesh.tet.generate`) | 214 | 0 | 24: 15 overlapping pairs joined with no word about the overlap; 4 gapped pairs closed with no word; 5 touching or overlapping pairs with a face reported as shared but partly cracked ([#2394](https://github.com/tangency-labs/fieldcraft/issues/2394)) |
| Tet10 | 198 | 0 | 40: 30 pairs across a 0.02 mm gap or 0.05 mm overlap cracked at every mid-side node and called "apart" ([#2399](https://github.com/tangency-labs/fieldcraft/issues/2399)); 10 touching pairs partly cracked (#2394) |

Nothing else went wrong on single parts. No body was lost and no element was invalid on any route. Every volume and area was right: plates with holes, pockets, shafts, ribs, rounded boxes, thin-walled boxes and plain blocks, at both sizes.

**With our pull requests.** Here all our ready PRs were merged, plus today's commits on #2290 and #1997:
- The octree says when touching bodies are cracked, and when its volume is off the part's (#1997).
- Partitioned says when it ties across an overlap or a gap (#2050), and the tet meshes say when they join across one (#2290).
- Tets say when a face they joined is left partly cracked (#2290).
- Tet10 joins across a gap or an overlap node for node (#2400). In a rerun of the first 16 gapped and overlapping pairs on develop with #2400, tet10 joined wherever tet4 did, with the same crack counts.

What is left is the octree's volume itself, which fluxxnexus is fixing in #1488. It is now said.

**Pulled with 1,000 N.** Each part's mean end movement was compared with the exact value or with tet10 at the fine size:
- blocks: exact to P L / (E A) on every route;
- holed plate: tet4 and hex 1.1 % stiffer, octree within 0.1 %;
- shafts: the octree up to 3.2 % softer at the coarse size, hex 2.2 % stiffer.

