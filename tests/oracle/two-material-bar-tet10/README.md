# Two-material bar in tension on one conforming mesh, tet10

Two 2 × 3 × 4 blocks that touch on the plane x = 2, built with SolidCraft from `design.json`:
a soft one (E₁ = 1000, ν₁ = 0.1) and a stiff one (E₂ = 3000, ν₂ = 0.3). `mesh.tet.generate`
meshes both in tet10 elements and puts one triangulation on the faces where they touch. There is no
tie, bond or contact: only shared nodes hold the blocks together. Symmetry on x = 0, y = 0 and
z = 0; a tension P = 10 on x = 4.

ν₁/E₁ = ν₂/E₂, so both blocks contract by the same ν P/E across the bar and nothing constrains
them at the interface. The exact solution is then σ_xx = P with every other stress zero in both,

- u_x = P x/E₁ in the soft block, and 2P/E₁ + P (x − 2)/E₂ in the stiff one,
- u_y = −ν₁ P y/E₁ and u_z = −ν₁ P z/E₁ in both.

It is linear in each block, so a mesh that conforms at the interface reproduces it exactly whatever
its size: a patch test across the interface. Blocks that are not joined leave the stiffness
singular, and a material on the wrong side of the interface changes u_x.
