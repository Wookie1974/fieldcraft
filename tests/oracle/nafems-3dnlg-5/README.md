# Curved bar of 45°, bent far out of its plane (hex20)

An eighth of a circle of radius 100, section 1 × 1, E = 1e7, ν = 0, clamped; a force of 600 at the free end, out of the plane. It bends and twists. The published values of
NAFEMS were computed with a program, so the target here is our own solution of the rod equations; it also gives the elastica of a straight bar to 5 digits.

| | along | across | up |
|---|---|---|---|
| rod equations | −23.819 | −13.732 | 53.608 |
| `hex20`, 16 × 2 × 2 | −23.523 | −13.756 | 53.364 |
| `hex20`, 32 × 2 × 2 | −23.775 | −13.717 | 53.575 |
| `hex20`, 64 × 2 × 2 | −23.797 | −13.717 | 53.594 |
| `hex20` reduced, **32 × 2 × 2** | −23.803 | −13.719 | 53.596 |

One reduced element across the section does not do: its free modes stop the iteration.
