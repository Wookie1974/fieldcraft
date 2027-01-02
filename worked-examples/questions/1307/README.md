# Thin sheets with large movements: cases to check a shell against

*For [issue #1307](https://github.com/tangency-labs/fieldcraft/issues/1307) and [PR #1682](https://github.com/tangency-labs/fieldcraft/pull/1682), both by smathles. We build nothing of our own here. Values from FieldCraft develop 24a0926a (1 January 2027) and from equations. We have not run the branch of #1682. AI-assisted.*

FieldCraft today refuses shells and beams in a nonlinear step, in plain words. A linear step says nothing when a sheet moves too far for it ([#2203](https://github.com/tangency-labs/fieldcraft/issues/2203)).

## Exact, from an equation

**Round plate, rim clamped, under pressure.** Von Karman's equations, solved by differences; ν = 0.3, Q = q R⁴ / (E t⁴). Movement of the middle, in thicknesses. Script: `exact.py`; bricks: `plate.py`.

| Q | Exact | Bricks (axisymmetric quad8), t/R = 0.01 | Linear | Linear too large by |
|---|---|---|---|---|
| 1 | 0.1680 | 0.1672 | 0.171 | 2 % |
| 2 | 0.3228 | | 0.341 | 6 % |
| 5 | 0.6796 | | 0.853 | 26 % |
| 10 | 1.0519 | 1.0490 | 1.706 | 62 % |
| 20 | 1.4937 | | 3.413 | 2.3 times |
| 50 | 2.1979 | 2.1939 | 8.531 | 3.9 times |

The equations assume small turning, so keep the plate thin.

**Strip clamped at one end, force across the other.** The elastica, no stretching, no shear. Share of the length.

| P L² / (E I) | Down | Back |
|---|---|---|
| 1 | 0.30172 | 0.05643 |
| 4 | 0.66996 | 0.32894 |
| 10 | 0.81061 | 0.55500 |

## From our bricks, with the mesh made finer

hex20, reduced integration, large movements. **These are our results, not published references.** They show what a good shell should come close to.

**Hemisphere with an 18° hole.** Radius 10, thickness 0.04, E 6.825e7, ν 0.3, two pulls and two pushes of 400. Script: `hemi.py`.

| Elements along each side of the quarter | Out, at the pull | In, at the push |
|---|---|---|
| 8 | 3.870 | 7.587 |
| 16 | 4.048 | 8.091 |
| 24 | 4.071 | 8.145 |
| 32 | 4.074 | 8.152 |

With full integration the bricks are still 7 and 9 % short at 24.

**Ring plate with a slit.** Radii 6 and 10, thickness 0.03, E 21e6, ν 0, one side of the slit clamped, the other lifted by 0.8 per length. Script: `slit.py`.

| Thickness, with load / thickness³ kept the same | Elements | Inner corner | Outer corner |
|---|---|---|---|
| 0.05 | 6 × 60 | 14.454 | 18.060 |
| 0.05 | 8 × 80 | 14.456 | 18.061 |
| 0.04 | 6 × 60 | 14.159 | 17.782 |
| 0.035 | 6 × 60 | 14.014 | 17.644 |
| **0.03, drawn on from these** | | **13.87** | **17.51** |

At 0.03 itself the solver stops with "stiffness is singular", so the last row is extrapolated. The three choices of points we tried agree within 0.02.

**A machine cover with a person leaning on it.** A real part with holes and bolts: [the job](../../job-cover/README.md), [the STEP file](../../job-cover/cover.step). 1 kN on the sheet: 18.5 mm in a linear step, **6.6 mm** in bricks with large movements (6.54 with 30 mm elements, 6.60 with 20 mm).

## What is missing

- **The printed tables** of Sze, Liu and Lo (2004), the usual reference for the hemisphere, the ring and the hinged roof. The paper is free to read at the [University of Hong Kong](https://hub.hku.hk/handle/10722/54269), but only for a person in a browser: the site turns programs away. We have not read it.
- **Care with second-hand data for the ring.** One open paper ([arXiv 1904.04714](https://arxiv.org/abs/1904.04714)) gives E 2.1e8 with load 4.034, another ([arXiv 2010.08799](https://arxiv.org/abs/2010.08799)) 21e6 with 0.8. The ratio of load to E differs, so the results cannot be the same.
- **The hinged roof that snaps through:** we have no value we trust, and did not compute it.
