# I-beam cantilever as a midsurface shell model

The part is the solid I-beam of `structured-i-beam-bending`: two 40 × 3 mm flanges, a 2 × 34 mm
web and a length of 400 mm (E = 70000 MPa, ν = 0). Here it is not meshed with solids.
`geometry.midsurface` replaces it with its midsurface: one sheet halfway through each flange and
one through the web, joined along the flange midplanes. `mesh.shell` meshes that with 5 mm quad4
shells, and the reply's thicknesses (2 mm for the web, 3 mm for the flanges) become the two shell
sections. The start edges are clamped. A 1000 N force on the end edges acts first across the
flanges (step Across) and then in the plane of the web (step Down).

The model is the midsurface's own, so the references use the midsurface section. The web runs
from flange midplane to flange midplane: it is 37 mm deep instead of 34 mm, and it overlaps the
flanges at the two junctions. This is the known junction error of midsurface models (Rezayat
1996). It barely changes bending across the flanges (I = 32024.67 mm⁴ against the solid's
32022.67 mm⁴), but it makes the section 2.1 % stiffer in the plane of the web (90762.17 mm⁴
against 88870.67 mm⁴).

| | Theory, midsurface section | Shell model | Solid section, theory | Solid hex20 model |
|---|---|---|---|---|
| Across the flanges | 9.5165 mm (Euler–Bernoulli) | 9.646 mm | 9.5171 mm | 9.677 mm (`structured-i-beam-bending`) |
| In the plane of the web | 3.5122 mm (Timoshenko) | 3.522 mm | 3.597 mm | 3.589 mm (the same recipe, force along y) |

Across the flanges, the shell and solid models agree to 0.3 %. Both are above Euler–Bernoulli,
because the flanges bend in their own plane and their shear deformation and the clamp add to the
deflection. In the plane of the web, each model is within 0.3 % of its own Timoshenko value, and
the shell model is 1.8 % stiffer than the solid one: that is the junction overlap.

The midsurface is built with `max_thickness` 4. Without it, the suggested limit is 2.5 mm and
only the web is built. The flanges are then listed as `out_of_range` among the uncovered faces.
