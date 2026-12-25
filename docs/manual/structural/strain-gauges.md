# Virtual strain gauges

A virtual strain gauge reads what a real one glued to the part would: the mean strain along its
direction over its measuring grid. Beside a test, it is the number to compare with, where a contour
shows a stress at a node.

| | |
|---|---|
| **Commands** | `model.strain_gauge.create`, `.edit`, `.delete`; `results.gauges`; `model.rename` with `"kind": "strain_gauge"` |
| **Steps** | Static, linear and nonlinear with their frames, and explicit steps solved on a mesh |
| **Code** | `crates/engine/src/gauge.rs` (placing and reading), `crates/fem/src/pierce.rs` (lines onto element faces), `crates/model/src/strain_gauges.rs` (definition) |
| **Verified by** | `crates/engine/src/gauge/tests.rs`: a pulled bar along, across and at 45° on five element and mesh combinations, rosettes at any rotation, fields with a known mean over the grid, a cantilever, a hoop gauge on Lamé's tube, a rigid turn |

## Synopsis

```json
[
  {"command": "model.strain_gauge.create", "params": {
    "name": "SG3", "surface": "arm_top", "at": [42, 10, 8], "direction": [1, 0, 0],
    "length": 3, "width": 1.5, "rosette": [0, 45, 90]}},
  {"command": "model.strain_gauge.create", "params": {
    "name": "Hoop", "surface": "outside", "at": [40, 0, 5], "direction": [0, 1, 0], "axes": "Bore",
    "length": 3, "width": 1.5}},
  {"command": "results.gauges", "params": {"step": "Load"}}
]
```

## Parameters

| Field | Value | Default | Meaning |
|---|---|---|---|
| `surface` | set | required | The faces of the solid elements the gauge is glued to |
| `at` | point | required | The grid's centre; the gauge sits at the surface point nearest to it |
| `direction` | vector | required | The measuring direction; its part along the surface's normal is dropped |
| `axes` | [coordinate system](coordinate-systems.md) | global | What `direction` is given in: (0, 1, 0) in a cylindrical system is the hoop direction |
| `length`, `width` | lengths | required | The grid's size along the direction and across it |
| `rosette` | up to 6 angles in degrees | one grid | A grid at each angle from the direction, counter-clockwise seen from outside |

## Method

A bonded gauge gives the change of its grid's length over its length (Hoffmann 1989). The reading is
that ratio for lines on the surface along the measuring direction,

ε = ∫ t · du / ∫ ds,

t being the surface's tangent and u its displacement, averaged over the grid's width with a
four-point Gauss rule. On a flat surface the integral along a line is exact: the difference of the
displacements of its ends.

- It is the mean over the grid, not the strain at its centre or at a node. Under a steep gradient,
  such as beside a notch, the two differ, as they do in a test.
- It uses displacements and no material, so it holds with plasticity.
- In a step with large deformation it is the change of the deformed length: turning reads no strain.
- With temperatures it is the **total** strain, free expansion included. A real gauge may be
  compensated for its material's expansion; the reply notes it.
- The strain of a coarse mesh of linear elements is constant over an element. A gauge smaller than
  an element reads that constant.

A rosette with three or more different angles gives the principal strains in the surface and the
angle from the gauge's direction to the larger one, from ε(θ) = εₓ cos²θ + ε_y sin²θ + γ sin θ cos θ
(Perry & Lissner 1962), by least squares when there are more than three.

## Where a gauge sits

The gauge is stored with the model and placed again on the set's faces at every reading, so it
follows a new mesh. It reads nothing, and says why, when its point is beside the surface or farther
from it than half its length, its grid hangs over the surface's edge, or its direction is along the
normal. `distance` in the reply is how far the surface was from `at`; on a coarse mesh of a round
face it is the facets' distance from the design.

Not covered yet: gauges on shells and 2D sections, mode shapes and harmonic steps, and the transverse
sensitivity of real gauges.

## References

- K. Hoffmann, *An Introduction to Measurements using Strain Gages*, HBM, 1989.
- C. C. Perry, H. R. Lissner, *The Strain Gage Primer*, 2nd ed., McGraw-Hill, 1962.
- S. P. Timoshenko, J. N. Goodier, *Theory of Elasticity*, 3rd ed., McGraw-Hill, 1970.
