# Square box tube in torsion as a midsurface shell model

A square box tube, 34 × 34 mm outside with 2 mm walls and 400 mm long (E = 70000 MPa, ν = 0.3),
is replaced by its midsurface: four 32 mm walls that meet at right angles on their midplanes. It
is meshed with 5 mm quad4 shells 2 mm thick. The start edges are clamped. The end edges are
coupled kinematically to a reference point on the axis, which carries a moment T = 10⁵ N·mm.

The rate of twist is T / (G J), with Bredt's closed-section stiffness 4 A_m² / ∮ds/t
(A_m = 32 × 32 mm², ∮ds/t = 128 / 2) plus the walls' own Saint-Venant torsion, 4 · 32 · t³ / 3,
which adds 0.5 %. A square box whose walls all have the same thickness does not warp, so the rate
between z = 150 and z = 250 is free of end effects. It is measured from the sideways displacement
of the wall at x = 16.

The shell model matches this to 0.01 % at 5, 4 and 2 mm. A solid hex20 model of the same tube
twists 3.4 % less. That is the thick-wall effect, which thin-wall theory and the midsurface model
both leave out: with t / b = 1/16, the corners and the wall thickness stiffen the real tube.

A rectangular box (40 × 30 outside) is not a good oracle. Its walls warp. Between the clamp and the
rigid coupling, its long and short walls rotate by different amounts in mid-span (2.5 % below and
1.5 % above Bredt in the shell model), so no single point gives the section's twist.
