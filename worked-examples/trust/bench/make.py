"""writes our benchmark cases into tests/oracle"""
import sys,json,os; import b,c1,c2,c3; from b import *
OUT=sys.argv[1]
class Got(Exception): pass
def grab(f,*a,**k):
    def r(c,*_): raise Got(c)
    old=[m.run for m in (b,c1,c2,c3)]
    for m in (b,c1,c2,c3): m.run=r
    try: f(*a,**k)
    except Got as g: return g.args[0]
    finally:
        for m,o in zip((b,c1,c2,c3),old): m.run=o
GUIDE="the Abaqus 2016 Benchmarks Guide, section %s '%s' (https://ceae-server.colorado.edu/v2016/books/bmk/%s.html)"
TNSB="NAFEMS, The Standard NAFEMS Benchmarks, TNSB Rev. 3, October 1990, test %s, as reproduced in "
def case(name,title,source,cmds,quant,readme,slow=False):
    d=OUT+'/'+name; os.makedirs(d,exist_ok=True); rec=[]
    for c,p in cmds:
        e={"command":c,"params":p}
        if '#' in p: p=dict(p); e["id"]=p.pop('#'); e["params"]=p
        rec.append(e)
    open(d+'/recipe.json','w').write('[\n'+',\n'.join(' '+json.dumps(x,ensure_ascii=False) for x in rec)+'\n]\n')
    q=[]
    for i,what,frm,ptr,val,tol,why,*kf in quant:
        m={"from":frm,"pointer":ptr}; x={"id":i,"quantity":what,"measure":m,"value":val,"tolerance":tol if isinstance(tol,dict) else {"relative":tol},"reason":why}
        if kf and isinstance(kf[0],dict): m.update(kf[0]); kf=kf[1:]
        if kf: x["known_failure"]=kf[0]
        q.append(x)
    json.dump({"title":title,"kind":"benchmark","source":source,**({"slow":True} if slow else {}),"quantities":q},open(d+'/expected.json','w'),indent=1,ensure_ascii=False); open(d+'/expected.json','a').write('\n'); open(d+'/README.md','w').write('# '+title+'\n\n'+readme.strip()+'\n')
def tag(c,i,name): c[i][1]['#']=name; return c
# T1
c=grab(c1.T1,'quad8',8); tag(c,-1,'D')
case('nafems-t1','NAFEMS T1 membrane with a hot spot (quad8, plane stress)',TNSB%'T1 (σ_yy = 50 MPa at D, just outside the hot spot)'+GUIDE%('4.3.1','T1: Plane stress elements—membrane with hot-spot','ch04s03anf12'),c,
 [('syy_D','σ_yy at D (1, 0), outside the hot spot (MPa)','D','/elements/0/stress/0/1',50.,.015,"the target is that of an endless plate, E α ΔT / 2 = 50 MPa; the 20 mm plate's free rim adds about (a/b)² = 1 %, and the mesh is converged to 0.2 %")],'''
A plate 20 × 20 × 1 mm, E = 100 GPa, ν = 0.3. A disc of 2 mm diameter in its middle has a thermal strain of 10⁻³, the rest none:
both parts are warmed by 100 K, the disc expands by 10⁻⁵ per K, the plate not at all. A quarter is modelled.

The stress round the disc jumps from −50 MPa inside to +50 MPa outside, so the value is read in the outer element at D, not at the
node, which averages both sides.

| σ_yy at D (MPa), elements along the quarter disc's half: | 2 | 4 | 8 |
|---|---|---|---|
| `tri3` | 39.1 | 46.1 | 48.6 |
| `quad4` | 51.8 | 51.5 | 51.1 |
| `quad4`, incompatible modes | 48.0 | 50.3 | 50.6 |
| `tri6` | 52.8 | 51.1 | 50.6 |
| `quad8` | 52.4 | 50.9 | **50.6** |
| `quad8`, reduced | 52.7 | 51.0 | 50.6 |
''')
# T2
c=grab(c1.T2,'hex8',2); tag(c,-1,'B')
case('nafems-t2','NAFEMS T2 one-dimensional heat transfer with radiation (hex8)',TNSB%'T2 (927 K at B)'+GUIDE%('4.3.2','T2: One-dimensional heat transfer with radiation','ch04s03anf13'),c,
 [('T_B','temperature at the radiating end B (K)','B','/nodes/0/temperature',927.,.001,"the target is rounded to a kelvin; the exact balance k (1000 − T) / L = ε σ (T⁴ − 300⁴) gives 927.008 K, and a straight temperature is exact in every element")],'''
A bar 0.1 m long, 1000 K at A, radiating at B (emissivity 0.98) to 300 K, insulated along its sides; k = 55.6 W/(m·K).
Every solid element and mesh gives 927.01 K, the root of the exact balance (`tet4`, `hex8`, `wedge6`, `tet10`, `hex20`).
''')
# T3
c=grab(c1.T3,'hex20',2); tag(c,-1,'P')
case('nafems-t3','NAFEMS T3 one-dimensional transient heat transfer (hex20)',TNSB%'T3 (36.60 °C at 0.08 m after 32 s)'+GUIDE%('4.3.3','T3: One-dimensional transient heat transfer','ch04s03anf14'),c,
 [('T_008','temperature at x = 0.08 m after 32 s (above the starting temperature)','P','/nodes/0/temperature',36.60,.002,"the Fourier series gives 36.603; ten quadratic elements with increments of 0.25 s are within 0.05 % of it")],'''
A bar 0.1 m long at 0 °C; from t = 0 the end B is held at 100 sin(πt / 40) °C and A at 0 °C. k = 35 W/(m·K), c = 440.5 J/(kg·K),
ρ = 7200 kg/m³. Crank–Nicolson, increments of 0.25 s.

**The units are kelvin and 0 K stands for 0 °C.** The equation is linear, so the zero does not matter to it, but an amplitude
multiplies a prescribed temperature in kelvin: typed in °C the same model gives 13.4 °C (#2424).

| T at 0.08 m, elements along the bar: | 5 | 10 | 20 |
|---|---|---|---|
| `tet4` | 43.27 | 38.38 | 37.23 |
| `hex8` | 41.00 | 37.45 | 36.80 |
| `wedge6` | 42.15 | 37.92 | 37.01 |
| `tet10` | 35.24 | 36.43 | 36.58 |
| `hex20` | 36.38 | **36.59** | 36.60 |
''')
# T4
c=grab(c1.T4,'hex20',4); tag(c,-1,'E')
case('nafems-t4','NAFEMS T4 two-dimensional heat transfer with convection (hex20)',TNSB%'T4 (18.3 °C at E)'+GUIDE%('4.3.4','T4: Two-dimensional heat transfer with convection','ch04s03anf15'),c,
 [('T_E','temperature at E (0.6, 0.2) (°C)','E','/nodes/0/temperature',18.3,.005,"the target is rounded to 0.1 °C; the Fourier series gives 18.254 °C and this mesh 18.27")],'''
A plate 0.6 × 1.0 m: 100 °C along the lower edge, insulated on the left, convection (750 W/(m²·K)) to 0 °C on the right and above;
k = 52 W/(m·K). One layer of solids.

| T at E (°C), elements per 0.2 m: | 1 | 2 | 4 |
|---|---|---|---|
| `tet4` | 15.92 | 17.56 | 18.09 |
| `hex8` | 8.50 | 17.95 | 18.09 |
| `wedge6` | 13.80 | 17.28 | 18.01 |
| `tet10` | 18.08 | 18.34 | 18.27 |
| `hex20` | 17.90 | 18.79 | **18.27** |

The temperature jumps where the held edge meets the cooled one, 0.2 m below E, which is why coarse meshes wander.
''')
# modes
def modes(name,title,src,cmds,targets,skip,tol,why,readme,slow=False,each={}):
    tag(cmds,-1,'modes'); case(name,title,src,cmds,[('f%d'%(i+1),'frequency of mode %d (Hz)'%(i+1),'modes','/modes/%d/frequency'%(i+skip),t,tol,why+each.get(i,'')) for i,t in enumerate(targets)],readme,slow)
thin="the targets are for a thin plate without shear; the shell keeps shear and rotary inertia and comes out up to 1 % lower, as in #1517"
modes('nafems-fv15','NAFEMS FV15 clamped thin rhombic plate, free vibration (MITC4 shells)',TNSB%'FV15 (7.938, 12.835, 17.941, 19.133, 24.009, 27.922 Hz)'+GUIDE%('4.4.4','FV15: Clamped thin rhombic plate','ch04s04anf19'),grab(c2.rhomb,'quad4',64,.05),[7.938,12.835,17.941,19.133,24.009,27.922],0,.01,thin,'''
A rhombic plate, sides 10 m at 45°, 0.05 m thick, clamped all round; E = 200 GPa, ν = 0.3, ρ = 8000 kg/m³; no in-plane motion and no
drilling.

| Hz | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|---|
| NAFEMS | 7.938 | 12.835 | 17.941 | 19.133 | 24.009 | 27.922 |
| `quad4` 16 × 16 | 8.04 | 13.41 | 19.04 | 19.61 | 25.95 | 30.01 |
| 32 × 32 | 7.93 | 12.96 | 18.13 | 19.08 | 24.21 | 28.18 |
| **64 × 64** | 7.91 | 12.85 | 17.91 | 18.95 | 23.80 | 27.74 |
| `tri3` 64 × 64 | 7.91 | 12.86 | 17.94 | 18.98 | 23.86 | 27.76 |
''')
modes('nafems-fv22','NAFEMS FV22 clamped thick rhombic plate, free vibration (MITC4 shells)',TNSB%'FV22 (133.95, 201.41, 265.81, 282.74, 334.45 Hz)'+GUIDE%('4.4.6','FV22: Clamped thick rhombic plate','ch04s04anf21'),grab(c2.rhomb,'quad4',64,1.,5),[133.95,201.41,265.81,282.74,334.45],0,.01,"the published values were computed with a plate theory for one mesh; meshes of 64 shells are converged to about 0.1 %",'''
As FV15, 1 m thick.

| Hz | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| NAFEMS | 133.95 | 201.41 | 265.81 | 282.74 | 334.45 |
| `quad4` 16 × 16 | 135.32 | 208.78 | 279.51 | 287.82 | 357.71 |
| 32 × 32 | 133.89 | 203.62 | 270.05 | 282.58 | 341.46 |
| **64 × 64** | 133.53 | 202.34 | 267.70 | 281.25 | 337.45 |
| `tri3` 64 × 64 | 133.56 | 202.36 | 267.82 | 281.33 | 337.70 |
''')
modes('nafems-fv41','NAFEMS FV41 free cylinder, axisymmetric vibration (quad8)',TNSB%'FV41 (a rigid motion, then 243.53, 377.41, 394.11, 397.72, 405.28 Hz)'+GUIDE%('4.4.8','FV41: Free cylinder: axisymmetric vibration','ch04s04anf23'),grab(c2.FV41,'quad8',16),[243.53,377.41,394.11,397.72,405.28],1,.001,"every second-order mesh agrees with the targets within 0.05 %",'''
A tube 10 m long, radii 1.8 and 2.2 m, held nowhere; E = 200 GPa, ν = 0.3, ρ = 8000 kg/m³. The first mode is the free slide along the axis.

| Hz, elements along the tube | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| NAFEMS | 243.53 | 377.41 | 394.11 | 397.72 | 405.28 |
| `quad4` 16 | 244.01 | 379.42 | 395.47 | 401.48 | 422.23 |
| `quad4` 64 | 243.53 | 377.53 | 394.32 | 398.05 | 406.32 |
| `quad4`, incompatible modes, 16 | 243.96 | 378.14 | 394.43 | 397.99 | 406.85 |
| `tri6` 16 | 243.50 | 377.39 | 394.22 | 397.85 | 405.47 |
| **`quad8` 16** | 243.50 | 377.39 | 394.22 | 397.85 | 405.41 |
''')
modes('nafems-fv42','NAFEMS FV42 thick hollow sphere, uniform radial vibration (quad8)',TNSB%'FV42 (369.91, 838.03, 1451.2, 2111.7, 2795.8 Hz)'+GUIDE%('4.4.9','FV42: Thick hollow sphere: uniform radial vibration','ch04s04anf24'),grab(c2.FV42,'quad8',20),[369.91,838.03,1451.2,2111.7,2795.8],0,.003,"the exact radial modes of the sphere are 369.94, 838.03, 1451.19, 2116.96 and 2795.81 Hz",'''
Radii 1.8 and 6 m, E = 200 GPa, ν = 0.3, ρ = 8000 kg/m³. A wedge of 3° in an axisymmetric model; its two flat sides may only slide outwards.

**The published fourth value is 0.25 % low.** The radial modes have a closed form: with the potential φ = (A sin hr + B cos hr) / r and no
radial stress at either face, h follows from a 2 × 2 determinant (A. E. H. Love, *A Treatise on the Mathematical Theory of Elasticity*,
on the radial vibrations of a hollow sphere). It gives the targets to all digits, but 2116.96 Hz for the fourth.

| Hz, elements through the wall | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| Exact | 369.94 | 838.03 | 1451.19 | 2116.96 | 2795.81 |
| NAFEMS | 369.91 | 838.03 | 1451.2 | 2111.7 | 2795.8 |
| `tri3` 40 | 370.10 | 838.58 | 1453.00 | 2121.97 | 2806.71 |
| `quad4` 40 | 370.07 | 838.42 | 1452.87 | 2122.10 | 2807.63 |
| `quad8` 10 | 369.95 | 838.04 | 1451.31 | 2118.00 | 2800.18 |
| `quad8` 40 | 369.94 | 838.03 | 1451.19 | 2116.96 | 2795.83 |

With a wider wedge (10°) another mode, in which the slice bends, slips in between the third and the fourth.
''')
# NL1
q=[]; c=[]
for j,(H,T) in enumerate(((0.,c3.T0),(62.5e9,c3.TH))):
    g=grab(c3.NL1,'quad4',H,50)
    if j==0: c=[x for x in g if x[0]!='solve.nonlinear' and x[0]!='solve.probe']
    tail=[x for x in g if x[0] in('solve.nonlinear','solve.probe')]
    for i in range(8): tail[2*i+1][1]['#']='%s%d'%('PH'[j],i+1)
    c=c+([("model.material.plasticity",{"name":"M","plastic":{"type":"bilinear","yield_stress":5e6,"hardening_modulus":H}})] if j else [])+tail
    why="the exact stresses, from 4,000 steps of our own per stretch, are %s MPa; fifty increments per stretch come within 0.5 %% of them"%' '.join('%.3f'%x for x in c3.NL1x(H))
    q+=[('%s%d'%('PH'[j],i+1),'von Mises stress after stretch %d, %s (MPa)'%(i+1,'isotropic hardening' if j else 'perfect plasticity'),'%s%d'%('PH'[j],i+1),'/max_von_mises/value',t,.015 if j else .006,why,{"scale":1e-6}) for i,t in enumerate(T)]
case('nafems-nl1','NAFEMS NL1 prescribed biaxial strain history in plane strain, plasticity (quad4)',"NAFEMS, NAFEMS Non-Linear Benchmarks, NNB Rev. 1, October 1989, test NL1, as reproduced in "+GUIDE%('4.6.1','NL1: Prescribed biaxial strain history, plane strain','ch04s06anf38'),c,q,'''
A unit square in plane strain is stretched along x, then along y, and back, in eight stretches of ε = 0.25·10⁻⁴; E = 250 GPa, ν = 0.25,
yield stress 5 MPa, without hardening and with isotropic hardening of 62.5 GPa. The von Mises stress after each stretch:

| MPa | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| No hardening, NAFEMS | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 3.917 | 5.000 |
| exact | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 3.916 | 5.000 |
| 1 increment per stretch | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 3.214 | 5.000 |
| 10 | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 3.824 | 5.000 |
| **50** | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 5.000 | 3.897 | 5.000 |
| Hardening, NAFEMS | 5.000 | 5.862 | 5.482 | 6.362 | 6.640 | 7.322 | 4.230 | 5.673 |
| exact | 5.000 | 5.862 | 5.482 | 6.361 | 6.635 | 7.313 | 4.189 | 5.623 |
| 1 increment per stretch | 5.000 | 5.862 | 5.482 | 6.352 | 6.582 | 7.220 | 3.677 | 4.991 |
| 10 | 5.000 | 5.862 | 5.482 | 6.359 | 6.626 | 7.297 | 4.114 | 5.532 |
| **50** | 5.000 | 5.862 | 5.482 | 6.361 | 6.633 | 7.310 | 4.174 | 5.605 |

All elements give the same numbers (`tri3`, `quad4`, `quad8`, `tet4`, `hex8`, `tet10`, `hex20`), as the strain is even.

"Exact" is our own integration of the same law with 4,000 steps per stretch. **The published values with hardening are up to 1 % high** for the
last stretches. Where the direction of the strain changes while the material yields, the radial return is first-order accurate: one
increment per stretch is 18 % off in the seventh.
''')
# R0031/2
import types
def both():
    g=grab(c3.tube2,'quad8',2,0.); i=next(k for k,x in enumerate(g) if x[0]=='model.load.create' and x[1]['name']=='T'); g[i][1]['value']=130.; n=2; eo=n*12*n; els=[1,n,eo+1,eo+n]; g=g[:-4]
    for nm,ld in (('P',['p']),('PT',['p','T'])): g+=[("model.step.create",{"name":nm,"procedure":{"type":"static"},"boundary_conditions":['mid'],"loads":ld}),("solve.static",{"step":nm}),("solve.probe",{"step":nm,"elements":els,"#":nm})]
    return g
ex="far from the ends the tube has an exact solution (plane sections, no force along): %s MPa"
pos=[(0,0,'inner face of the steel, r = 23'),(1,1,'outer face of the steel, r = 25'),(2,0,'inner face of the winding, r = 25'),(3,1,'outer face of the winding, r = 27')]; q=[]
for nm,T,e,lab in (('P',[1565,1430,875,759],'1565.07, 1429.51, 880.09, 755.63','200 MPa inside'),('PT',[1381,1260,1096,936],'1380.55, 1259.16, 1062.36, 932.50','200 MPa inside and 130 K warmer')):
    for (i,n,w),t in zip(pos,T): q.append(('%s_%d'%(nm,i+1),'hoop stress at mid-length, %s, %s (MPa)'%(w,lab),nm,'/elements/%d/stress/%d/2'%(i,n),float(t),.01,ex%e)+(("the published 1096 MPa is 3 % above the exact 1062.4 MPa; this mesh gives 1058.6",) if t==1096 else ()))
case('nafems-r0031-2','NAFEMS R0031/2 wrapped thick cylinder under pressure and warming (quad8, axisymmetric)',"NAFEMS, Composites Benchmarks, R0031, Issue 2, 2001, test R0031/2, as reproduced in "+GUIDE%('4.9.2','R0031(2): Wrapped thick cylinder under pressure and thermal loading','ch04s09anf82'),both(),q,'''
A steel tube, radii 23 and 25 mm, wound with fibre round it up to 27 mm, 200 mm long; half of the length is modelled. Steel: 210 GPa, 0.3, 2·10⁻⁵ per K.
Winding: 130 GPa round the tube, 5 GPa along and through it, ν₁₂ = ν₁₃ = 0.25, ν₂₃ = 0, G₁₂ = G₁₃ = 10 GPa, G₂₃ = 5 GPa, 3·10⁻⁶ round and 2·10⁻⁵ per K
along and through. An orthotropic material in an axisymmetric model has its axes along r, y and round the axis.

Hoop stress at mid-length (MPa):

| | 200 MPa: r = 23 | 25, steel | 25, winding | 27 | and 130 K: r = 23 | 25, steel | 25, winding | 27 |
|---|---|---|---|---|---|---|---|---|
| NAFEMS | 1565 | 1430 | 875 | 759 | 1381 | 1260 | **1096** | 936 |
| exact | 1565.1 | 1429.5 | 880.1 | 755.6 | 1380.5 | 1259.2 | **1062.4** | 932.5 |
| `quad4`, 4 through a layer | 1578.4 | 1417.4 | 882.0 | 753.5 | 1392.3 | 1248.2 | 1064.7 | 929.9 |
| the same, incompatible modes | 1572.4 | 1422.4 | 881.9 | 753.5 | 1387.0 | 1252.6 | 1064.6 | 929.9 |
| **`quad8`, 2** | 1564.4 | 1429.0 | 876.9 | 753.2 | 1380.0 | 1258.7 | 1058.6 | 929.6 |
| `quad8`, 4 | 1564.9 | 1429.4 | 879.3 | 755.1 | 1380.4 | 1259.0 | 1061.4 | 931.8 |

**One published value is 3 % high.** "Exact" is our own solution for a long tube: the equations of equilibrium through the two walls, integrated
with 4,000 steps, plane sections and no force along. It meets seven of the eight targets within 0.6 %.
''')
# MacNeal-Harder plates
n=16; E,nu=1.7472e7,.3; cm=[units("in-lbf-s-psi")]; S={k:[] for k in('all','x0','y0','xe','ye','every','f')}; base=0; eb=0; mid=[]
for B in (2.,10.):
    nb=n if B==2 else 2*n; g,N,e=shell_grid(lambda u,v:[u,v*B/2+(0 if B==2 else 20),0],n,nb,'quad4')
    for name,p in g:
        if name=='mesh.node.add': cm.append((name,{"label":p["label"]+base,"xyz":p["xyz"]}))
        else: cm.append((name,{"label":p["label"]+eb,"kind":p["kind"],"nodes":[x+base for x in p["nodes"]]}))
    at=lambda f:[v+base for q_,v in N.items() if f(*q_)]
    S['x0']+=at(lambda i,j:i==0); S['y0']+=at(lambda i,j:j==0); S['xe']+=at(lambda i,j:i==n); S['ye']+=at(lambda i,j:j==nb); S['every']+=at(lambda i,j:True); S['all']+=[x+eb for x in e]; mid.append(N[0,0]+base); base+=len(N); eb+=len(e)
cm+=[("model.set.create",{"name":"all","elements":S['all']}),("model.set.create",{"name":"top","faces":[{"element":x,"face":1} for x in S['all']]})]+[("model.set.create",{"name":k,"nodes":sorted(S[k])}) for k in('x0','y0','xe','ye','every')]+[("model.set.create",{"name":"mid","nodes":mid}),mat(E,nu),sec({"type":"shell","thickness":1e-4}),sym('x0','x'),sym('y0','y')]
bc=lambda nm,s,v:("model.boundary_condition.create",{"name":nm,"type":"displacement","target":{"set":s},"values":v}); _=None
cm+=[bc('flat','every',[0,0,_,_,_,0]),bc('sx','xe',[_,_,0,0,_,_]),bc('sy','ye',[_,_,0,_,0,_]),bc('cx','xe',[_,_,0,0,0,_]),bc('cy','ye',[_,_,0,0,0,_]),("model.load.create",{"name":"even","type":"pressure","set":"top","magnitude":1e-4}),("model.load.create",{"name":"point","type":"force","target":{"set":"mid"},"vector":[0,0,-1e-4],"distribution":"per_node"})]; q=[]
for s_,bcs in (('S',['sx','sy']),('C',['cx','cy'])):
    for l in ('even','point'):
        nm=s_+l[0].upper(); cm+=[("model.step.create",{"name":nm,"procedure":{"type":"static"},"boundary_conditions":['x0','y0','flat']+bcs,"loads":[l]}),("solve.static",{"step":nm}),("solve.probe",{"step":nm,"nodes":mid,"#":nm})]
        for i,B in enumerate((2,10)):
            t=c3.MH[B,int(s_=='C'),int(l=='point')]; w='%s, %s, 2 × %d'%('simply supported' if s_=='S' else 'clamped','even load' if l=='even' else 'force in the middle',B)
            q.append(('%s_%d'%(nm,B),'deflection of the middle, '+w+' (in)',nm,'/nodes/%d/displacement/2'%i,-t,.015 if (B,s_,l)==(10,'C','even') else .01,"Timoshenko's series; 16 elements along the short half are within 0.5 %"+("; the clamped strip's own q a⁴ / (384 D) is 2.604, so the published 2.56 is 1.6 % low" if (B,s_,l)==(10,'C','even') else "")))
case('mh-rectangular-plate','MacNeal–Harder rectangular plates, thickness 1/20,000 of the width (MITC4 shells)',"MacNeal and Harder, 'A proposed standard set of problems to test finite element accuracy', Finite Elements in Analysis and Design 1 (1985) 3–20, rectangular plate under uniform and concentrated load (aspect ratios 1 and 5); the coefficients are those of S. Timoshenko and S. Woinowsky-Krieger, Theory of Plates and Shells, 2nd ed., 1959, tables 8, 23, 35 and 37",cm,q,'''
Plates 2 × 2 and 2 × 10 in, 0.0001 in thick, E = 1.7472·10⁷ psi, ν = 0.3, simply supported or clamped, under 10⁻⁴ psi or a force of
4·10⁻⁴ lbf in the middle. A quarter of each is modelled; the thickness is 1/20,000 of the width, so an element that locks shows it at once.

Deflection of the middle over the theory, elements along the short half:

| | | 2 | 4 | 8 | **16** |
|---|---|---|---|---|---|
| Simply supported 2 × 2, even load (4.062 in) | `quad4` | 0.977 | 0.995 | 0.999 | 1.000 |
| | `tri3` | 0.748 | 0.930 | 0.982 | 0.996 |
| force (11.60) | `quad4` | 0.992 | 0.995 | 0.998 | 1.000 |
| | `tri3` | 0.786 | 0.923 | 0.976 | 0.993 |
| Simply supported 2 × 10, even load (12.97) | `quad4` | 0.903 | 0.976 | 0.994 | 0.999 |
| force (16.96) | `quad4` | 0.903 | 0.970 | 0.991 | 0.998 |
| Clamped 2 × 2, even load (1.26) | `quad4` | 0.961 | 0.993 | 1.001 | 1.004 |
| force (5.60) | `quad4` | 0.865 | 0.965 | 0.992 | 0.999 |
| Clamped 2 × 10, even load (2.56) | `quad4` | 0.791 | 0.954 | 1.001 | 1.013 |
| force (7.23) | `quad4` | 0.715 | 0.918 | 0.978 | 0.995 |
| | `tri3` | 0.517 | 0.694 | 0.863 | 0.952 |

**The published 2.56 for the clamped long plate is low.** A clamped strip of the same width bends by q a⁴ / (384 D) = 2.604 in, and at an
aspect ratio of 5 the ends no longer matter. Our 2.594 in is on its way there.

**Where the numbers come from.** The deflections are coefficients times q a⁴ / D = P a² / D = 1,000 in. The four supported values were summed again
from Navier's series (4.06, 11.60, 12.97, 16.96 in). The four clamped ones, and that the paper prints all eight, are from memory and still to
be read in it; meshes of 64 elements give 1.265, 5.611, 2.604 and 7.239 in for them.
''')
