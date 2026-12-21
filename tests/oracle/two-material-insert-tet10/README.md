# Insert enclosed in a matrix under uniform pressure on one conforming mesh, tet10

A unit cube (E = 1500, ν = 0.2) fills the cavity in the middle of a 3 × 3 × 3 matrix (E = 1000,
ν = 0.3), built with SolidCraft from `design.json`. `mesh.tet.generate` meshes both in tet10
elements and puts one triangulation on each of the six pairs of faces where they touch. There is
no tie, bond or contact: only shared nodes hold the insert. Symmetry on x = 0, y = 0 and z = 0; a
pressure p = 10 on x = 3, y = 3 and z = 3.

The two materials have the same bulk modulus K = E/(3(1 − 2ν)) = 2500/3 and different shear moduli
(384.6 and 625). Under uniform pressure each body on its own shrinks by the same strain
−p/(3K) = −0.004 in every direction, so they fit without acting on each other. The exact solution
is σ = −p I and u = −0.004 (x, y, z) in both, whatever the shape of the interface. It is linear,
so a mesh that conforms at the interface reproduces it exactly whatever its size: a patch test
across a closed interface. An insert that is not joined leaves the stiffness singular.
