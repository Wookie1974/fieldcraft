# Steel roller on an aluminium block, Hertz contact (quad4, plane strain)

A roller of radius 50 mm (E = 210 GPa) pressed on a block (E = 70 GPa), both ν = 0.3, plane strain, no friction, 35 kN per mm of length. Half is modelled. The roller's top is
pushed down by the distance that gives the load. Hertz: p₀ = 3585 MPa over a half width of 6.21 mm.

| Elements at the contact | 1 mm | 0.5 mm | 0.25 mm |
|---|---|---|---|
| `quad4` with incompatible modes, small movements | **−0.1 %** | −0.2 % | −0.2 % |
| `quad4`, large movements | | −2.8 % | −2.8 % |
| `tri3`, large movements | | −0.5 % | −1.5 % |

With large movements the pressure lies below Hertz by a share that falls in step with the pressure: −2.8 % at 3585 MPa, −1.4 % at 1793, −0.7 % at 897. Hertz's theory is for small
strains, and here the aluminium is squeezed by about 5 %.
