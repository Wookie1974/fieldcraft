"""the second round of cases: LE4, LE8, LE9, tests 21, 21H, 21T, R0031/1 and /3"""
import sys,os; src=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'make.py')).read(); exec(src[:src.index('# T1\n')]); import c4,c5,c6
SHELL="; x is the radius and y the axis"
TN=TNSB
c=tag(c4.LE4(100),-1,'K')
case('nafems-le4','NAFEMS LE4 hyperbolic shell of revolution under pressure (axisymmetric shell)',TN%'LE4 (σ along the meridian −50 MPa, round 50 MPa, at K on the middle surface)'+GUIDE%('4.2.4','LE4: Axisymmetric hyperbolic shell under uniform internal pressure','ch04s02anf04'),c,
 [('along_K','stress along the meridian at K (1, 0), middle surface (Pa)','K','/elements/0/middle/0/1',-5e7,.005,"balance along the axis gives it: the pressure on the flared wall, p π (2 − 1) m², is carried by the ring 2 π · 1 m · t at K"),
  ('round_K','hoop stress at K (1, 0), middle surface (Pa)','K','/elements/0/middle/0/2',5e7,.005,"membrane theory with the two curvatures 1 and −1 at K: σ_round − σ_along = p / t = 100 MPa")],'''
A shell with the meridian r² = 1 + y², y from 0 to 1 m, 10 mm thick; 1 MPa inside; E = 210 GPa, ν = 0.3. y = 0 is a plane of symmetry, the upper rim is
free. (The guide's drawing gives the shape; that the rim is free follows from the target: balance along the axis needs it.)

| Elements along the meridian | along (MPa) | round (MPa) |
|---|---|---|
| NAFEMS, and membrane theory | −50 | 50 |
| 25 | −49.99 | 49.99 |
| 50 | −50.00 | 50.03 |
| **100** | −50.00 | 50.04 |
| 800 | −50.00 | 50.05 |
''')
c=tag(c4.LE8(100),-1,'D')
case('nafems-le8','NAFEMS LE8 shell of revolution under pressure (axisymmetric shell)',TN%'LE8 (hoop stress 94.5 MPa on the outer surface at D)'+GUIDE%('4.2.8','LE8: Axisymmetric shell under pressure','ch04s02anf08')+"; the exact thin-shell value is our own (README)",c,
 [('round_D','hoop stress at D, outer surface, torus side: thin-shell theory (Pa)','D','/elements/0/top/1/2',87.9e6,.01,"our own thin-shell solution on the true curved meridian, settled to 0.1 %: 87.9 MPa"),
  ('round_D_published','hoop stress at D, outer surface, torus side: the published target (Pa)','D','/elements/0/top/1/2',94.5e6,.02,"the published target","the published 94.5 MPa is 7 % above thin-shell theory (87.9 MPa) and above the solid vessel (86.7 MPa) for the drawn shape; this mesh gives 87.9")],'''
A pressure vessel in one piece with its end: a cylinder (radius 0.25 m, half its length 0.5 m), a torus of radius 0.0625 m over the rim, and a dish of radius 0.25 m
curved inwards. 10 mm thick, 1 MPa inside, E = 210 GPa, ν = 0.3. D is where torus and dish meet. The drawing says 36°; the two arcs touch
without a kink at arcsin 0.6 = 36.87°.

| | Hoop stress at D, outside (MPa) |
|---|---|
| NAFEMS | 94.5 |
| thin-shell theory, our own solution | 87.9 |
| the vessel as a solid, `quad8` axisymmetric, 4 through the wall, two meshes | 86.71, 86.68 |
| this shell, 25, 50, **100**, 200, 800 elements to the metre of the cylinder's half | 88.5, 88.2, **87.9**, 87.7, 87.5 |

**The published target is not met, and we think it is off,** or belongs to a slightly different shape. "Our own solution" is a separate program of two
pages: a Kirchhoff shell on the true curved meridian, cubic displacements, 15 to 60 elements a piece (88.8, 88.1, 88.0 from the torus side and
88.1, 87.95, 87.9 from the dish side). It gives 100 MPa for a plain tube and 25 and 12.5 MPa at this vessel's foot, as it must.
''')
c=tag(c4.LE9g(.0002),-1,'C')
case('nafems-le9','NAFEMS LE9 branched shell of revolution under pressure (axisymmetric shell)',TN%'LE9 (axial stress −319.9 MPa on the outer surface of the upper cylinder at C)'+GUIDE%('4.2.9','LE9: Axisymmetric branched shell under pressure','ch04s02anf09'),c,
 [('along_C','axial stress at C on the outer surface of the upper cylinder (Pa)','C','/elements/0/top/0/1',-319.9e6,.02,"thin-shell theory, our own solution: −318.6; the bending moment is constant in an element, so the value at the junction comes in with the element size there: 0.2 mm is 1.4 % low")],'''
A cylinder of radius 1/√2 m, 2 m high, with a dish of radius 1 m in its middle; 10 mm thick, held at its foot; 1 MPa on the dish and inside the upper half.
E = 210 GPa, ν = 0.3. Three walls meet at C.

| Element size at C (mm), growing to 20 | 2 | 1 | 0.5 | **0.2** | 0.1 |
|---|---|---|---|---|---|
| axial stress, upper cylinder, outside (MPa) | −304.9 | −310.0 | −313.1 | −315.3 | −316.2 |

NAFEMS: −319.9. Our own thin-shell solution (see `nafems-le8`) gives −306.6, −315.6, −317.9 with 30, 60 and 120 elements a piece, on the way to −318.6. This
element also gives way in shear and settles near −317.3.
''')
R16="J. Maguire, D. J. Dawswell, L. Gould, Selected Benchmarks for Forced Vibration, NAFEMS R0016, 1993, "
PLATE='''
A plate 10 × 10 × 1 m, simply supported on its four edges (also against turning along them); E = 200 GPa, ν = 0.3, ρ = 8000 kg/m³.'''
SER='''
"Exact" is the double series of a Mindlin plate (shear factor 5/6) with %s.
'''
c5_,bc=c5.plate('quad4',32); c=c5_+[step({"type":"frequency","modes":8},bc,[]),("solve.frequency",{"step":"S","#":"modes"})]
case('nafems-test-21','NAFEMS R0016 Test 21: thick simply supported plate, natural frequencies (MITC4 shells)',R16+"Test 21 (45.897, 109.41 twice, 167.89, 204.51 twice, 256.50 twice), as reproduced in "+GUIDE%('4.5.9','Test 21: Simply supported thick square plate: frequency extraction','ch04s05anf34'),c,
 [('f%d'%(i+1),'frequency %d (Hz)'%(i+1),'modes','/modes/%d/frequency'%i,t,.01 if i<7 else .012,"the exact Mindlin plate: %s Hz; 32 × 32 elements are within 1 %% of it"%e) for i,(t,e) in enumerate(zip((45.897,109.41,109.41,167.89,204.51,204.51,256.5,256.5),('45.911','109.53','109.53','168.07','204.78','204.78','256.91','256.91')))],PLATE+'''

| Hz | 1 | 2, 3 | 4 | 5, 6 | 7, 8 |
|---|---|---|---|---|---|
| NAFEMS | 45.897 | 109.41 | 167.89 | 204.51 | 256.50 |
| exact, Mindlin | 45.911 | 109.53 | 168.07 | 204.78 | 256.91 |
| `quad4` 8 × 8 | 46.67 | 115.99 | 178.45 | 234.03 | 286.69 |
| 16 × 16 | 46.10 | 111.08 | 170.59 | 211.55 | 263.90 |
| **32 × 32** | 45.96 | 109.91 | 168.70 | 206.44 | 258.63 |
| `tri3` 32 × 32 | 46.02 | 110.12 | 169.51 | 206.76 | 260.23 |
''')
D2=" and Rayleigh damping α = 5.772 1/s, β = 6.929·10⁻⁵ s (2 % in the first mode)"
c=tag(c5.T21H('quad4',8),-1,'sweep')
case('nafems-test-21h','NAFEMS R0016 Test 21H: thick simply supported plate under a harmonic pressure (MITC4 shells)',R16+"Test 21H (peak deflection 58.33 mm at 45.90 Hz), as reproduced in "+GUIDE%('4.5.10','Test 21H: Simply supported thick square plate: harmonic forced vibration','ch04s05anf35')+"; the exact value is the Mindlin series",c,
 [('amplitude','largest amplitude of the middle in the sweep: exact (m)','sweep','/peak/amplitude',.060008,.005,"the Mindlin series with the same damping; 8 × 8 elements on a quarter are 0.2 % below it"),
  ('amplitude_published','the same, against the published target (m)','sweep','/peak/amplitude',.05833,.03,"58.33 mm is the static deflection over twice the damping, 2.333 / 0.04: the one-mode estimate. All modes together give 60.01 mm, 2.9 % more"),
  ('frequency','frequency of the largest amplitude (Hz)','sweep','/peak/frequency',45.90,.006,"exact 45.89 Hz; the mesh raises the first frequency by 0.4 %")],PLATE+'''
A pressure of 1 MN/m² swings over the whole plate; 2 % damping. A quarter is modelled.

| | Largest amplitude (mm) | at (Hz) |
|---|---|---|
| NAFEMS | 58.33 | 45.90 |
| exact, Mindlin | 60.01 | 45.89 |
| `quad4`, 4 × 4 on the quarter | 59.53 | 46.65 |
| **8 × 8** | 59.88 | 46.10 |
| 16 × 16 | 59.98 | 45.95 |
| `tri3` 16 × 16 | 59.82 | 46.00 |
'''+SER%('400 terms'+D2)+'''
**The published target is the estimate with one mode:** 2.333 mm / (2 × 0.02) = 58.33 mm. The other modes add 2.9 %.

The random test of the same series, 21R, asks for the peak of the response spectrum under a white pressure: that is this amplitude squared
(58.33² = 3,402; published 3,401.8 mm²/Hz). 5R and 13R belong to 5H and 13H in the same way.
''')
c=c5.T21T('quad4',8)[:-1]; tag(c,-1,'dyn')
case('nafems-test-21t','NAFEMS R0016 Test 21T: thick simply supported plate under a sudden pressure (MITC4 shells)',R16+"Test 21T (peak deflection 4.524 mm at 0.0108 s), as reproduced in "+GUIDE%('4.5.11','Test 21T: Simply supported thick square plate: transient forced vibration','ch04s05anf36')+"; the exact value is the Mindlin series",c,
 [('peak','largest deflection of the middle: exact (m)','dyn','/max_displacement/value',.0046013,.007,"the Mindlin series with the same damping; 8 × 8 elements on a quarter and steps of 0.05 ms are 0.5 % below it"),
  ('peak_published','the same, against the published target (m)','dyn','/max_displacement/value',.004524,.02,"the published value is 1.7 % below the exact one")],PLATE+'''
1 MN/m² put on at once and held; 2 % damping. A quarter is modelled.

| | Largest deflection (mm) | at (ms) |
|---|---|---|
| NAFEMS | 4.524 | 10.8 |
| exact, Mindlin | 4.601 | 10.64 |
| `quad4`, 4 × 4 on the quarter | 4.529 | 10.7 |
| **8 × 8** | 4.579 | 10.6 |
| 16 × 16 | 4.596 | 10.6 |
| `tri3` 16 × 16 | 4.583 | 10.6 |
'''+SER%('100 terms'+D2))
c=c6.R1('hex20',10,2); tag(c,-2,'E'); tag(c,-1,'D')
case('nafems-r0031-1','NAFEMS R0031/1 laminated strip in three-point bending (hex20, one layer of elements a ply)',"NAFEMS, Composites Benchmarks, R0031, 1995, test R0031/1 (σ 684 MPa and deflection −1.06 mm at E, shear −4.1 MPa at D), as reproduced in "+GUIDE%('4.9.1','R0031(1): Laminated strip under three-point bending','ch04s09anf81'),c,
 [('w_E','deflection at E, under the load (mm)','E','/nodes/0/displacement/2',-1.06,.01,"settled at −1.058 with every quadratic mesh"),
  ('s_E','stress along the strip at E, outer ply (MPa)','E','/nodes/0/stress/0',684.,.025,"684 is laminate theory, M z E / Σ E I = 683.9; in solids the load is a line on the opposite face and the strip has a width: 698, 2 % more"),
  ('t_D','shear stress between the second and the first ply at D (MPa)','D','/nodes/0/stress/4',-4.1,.04,"laminate theory: 4.10; read at the node between two plies, so averaged over both: 4.14 to 4.22")],'''
Seven plies, 0/90/0/90/0/90/0, 0.1 mm each and 0.4 mm the middle one; 50 × 10 × 1 mm, supported 30 mm apart, 10 N/mm across the middle. Along the fibres
100 GPa, across 5 GPa, ν₁₂ = 0.4, ν₁₃ = ν₂₃ = 0.3, G₁₂ = 3, G₁₃ = G₂₃ = 2 GPa. A quarter is modelled. D is read halfway between support and load.

| | w at E (mm) | σ at E (MPa) | τ at D (MPa) |
|---|---|---|---|
| NAFEMS | −1.06 | 684 | −4.1 |
| laminate theory | −1.03 without shear | 683.9 | −4.10 |
| `hex8`, 20 × 4 | −1.009 | 634 | −2.6 |
| `hex8`, incompatible modes, 20 × 4 | −1.056 | 666 | −3.1 |
| **`hex20`, 10 × 2** | −1.058 | 692 | −4.22 |
| `hex20`, 20 × 4 | −1.058 | 697 | −4.14 |
| `hex20`, reduced, 20 × 4 | −1.059 | 698 | −4.18 |

Layered shells do not exist here yet (#887), so every ply is a layer of bricks.
''')
c=c6.R3('hex20',8); c[-1]=(c[-1][0],{"step":"S","at":[[5,5,0],[5,5,-.389],[2.5,2.5,-.389]],"#":"P"})
case('nafems-r0031-3','NAFEMS R0031/3 sandwich plate under pressure (hex20, faces and core as solids)',"NAFEMS, Composites Benchmarks, R0031, 1995, test R0031/3 (deflection −0.123 in, σ₁ 34,449, σ₂ 13,350 at C, τ₁₂ −5,068 psi at E), as reproduced in "+GUIDE%('4.9.3','R0031(3): Three-layer sandwich shell under normal pressure loading','ch04s09anf83'),c,
 [('w_C','deflection of the middle, C (in)','P','/nodes/0/displacement/2',-.123,.01,"sandwich theory: 0.1222"),
  ('s1_C','σ₁ at C, middle of the face (psi)','P','/nodes/1/stress/0',34449.,.015,"sandwich theory in the middle of the face: 34,345"),
  ('s2_C','σ₂ at C, middle of the face (psi)','P','/nodes/1/stress/1',13350.,.02,"sandwich theory in the middle of the face: 13,412"),
  ('t_E','τ₁₂ at E, middle of the face (psi)','P','/nodes/2/stress/3',-5068.,.02,"sandwich theory in the middle of the face: 5,079")],'@@R3@@')
p=OUT+'/nafems-r0031-3/README.md'; t=open(p).read().replace('@@R3@@','''
10 × 10 in, faces 0.028 in, core 0.75 in, 100 psi, simply supported. Faces: 10⁷ and 4·10⁶ psi, ν₁₂ = 0.3, G = 1.875·10⁶ psi. Core: 10 psi in the plane,
G₁₃ = 30,000, G₂₃ = 12,000 psi. A quarter is modelled, a face is one element thick, the core four. Through its thickness the core gets 10⁷ psi: the test
leaves out that it is squeezed.

| | w at C (in) | σ₁ at C | σ₂ at C | τ₁₂ at E (psi) |
|---|---|---|---|---|
| NAFEMS | −0.123 | 34,449 | 13,350 | −5,068 |
| sandwich theory, middle of the face | −0.1222 | 34,345 | 13,412 | −5,079 |
| the same, outer surface | | 35,581 | 13,895 | −5,262 |
| `hex8`, incompatible modes, 8 × 8, face in 2 layers | −0.1222 | 34,254 | 13,386 | −5,040 |
| `hex20`, 4 × 4 | −0.1221 | 34,962 | 13,615 | −5,162 |
| **`hex20`, 8 × 8** | −0.1222 | 34,492 | 13,461 | −5,097 |
| `hex20`, 16 × 16 | −0.1222 | 34,376 | 13,424 | −5,083 |

**The published stresses are those in the middle of the face,** not on its surface, where they are 3.6 % higher. The guide doesn't say so; the theory shows
it. It is the series of a simply supported plate that also shears, the core carrying the shear (stiffness G (c + t)² / c). E is taken at a quarter of each side:
the drawing has no number for it, and there the theory gives the target.
'''); open(p,'w').write(t)
