# Thin tube in torsion as a midsurface shell model

A tube with outer and inner radii 50 and 48 mm and length 400 mm (E = 70000 MPa, ν = 0.3) is
replaced by its midsurface, the cylinder of radius 49 mm. It is meshed with 5 mm quad4 shells 2 mm
thick. The start edge is clamped. The end edge is coupled kinematically to a reference point on
the axis, which carries a moment T = 10⁶ N·mm.

The rotation of the end is T L / (G J). For the shell model, J = 2π r³ t + 2π r t³ / 3: the thin
tube's shear flow plus the wall's own Saint-Venant torsion, which adds 0.05 %. A circular tube
does not warp, so neither the clamp nor the rigid coupling changes the result. The exact J of the
solid tube, π (50⁴ − 48⁴) / 2, is within 0.04 % of this one.

The flat facets of the 5 mm mesh make the shell model 0.30 % soft. A 2.5 mm mesh is 0.09 % soft.
