"""third round of cases: Cook, Raasch, sideways buckling, shear buckling, roller, Lee's frame, bent bars, NL3, NL4. make3.py tests/oracle"""
import sys,os; src=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'make.py')).read(); OUT_=sys.argv[1]; exec(src[:src.index('# T1\n')]); import c7,c8,c9
from fc import Mesh; KIND={'C3D20':'hex20','S4':'quad4','S3':'tri3'}
def inline(m,units="mm-t-s-N-MPa"):
    c=[("model.units",{"system":units})]+[("mesh.node.add",{"label":i+1,"xyz":[round(x,10) for x in p]}) for i,p in enumerate(m.xyz)]
    for (k,pt),els in m.el.items(): c+=[("mesh.element.add",{"label":l,"kind":KIND[k],"nodes":n}) for l,n in els]
    return c+[("model.set.create",{"name":p,"elements":l}) for p,l in m.sets.items()]
def take(mod,f,*a,**k):
    "the commands a script would run, its mesh written out"
    def r(c,*_,**__): raise Got(c)
    o,d=mod.run,mod.deck; mod.run=r; mod.deck=inline
    try: f(*a,**k)
    except Got as g: return list(g.args[0])
    finally: mod.run,mod.deck=o,d
def until(c,name): i=[k for k,x in enumerate(c) if x[0]==name][0]; return c[:i+1]
def keep(c,drop): return [x for x in c if x[0] not in drop]
TN="NAFEMS, NAFEMS Non-Linear Benchmarks, NNB Rev. 1, October 1989, test %s, as reproduced in "
R24="NAFEMS R0024, A Review of Benchmark Problems for Geometric Non-linear Behaviour of 3D Beams and Shells (Summary), test %s, as described in "
def stepx(c,**p):
    c=[(a,dict(b)) for a,b in c]
    for a,b in c:
        if a=='model.step.create': b['procedure']={**b['procedure'],**p}
    return c
if __name__=='__main__':
    # Cook
    c=tag(take(c7,c7.cook,'quad8',16),-1,'tip')
    case('cook-membrane-small-strain',"Cook's tapered panel, small strain (quad8, plane stress)","R. D. Cook, Improved two-dimensional finite element, Journal of the Structural Division ASCE 100(9):1851–1863, 1974; J. C. Simo, M. S. Rifai, A class of mixed assumed strain methods and the method of incompatible modes, IJNME 29:1595–1638, 1990 (the panel and its converged deflection of about 23.96)",c,
     [('v_tip','deflection at the middle of the loaded edge','tip','/nodes/0/displacement/1',23.96,.003,"every element settles at 23.966 (README); this mesh is at 23.94")],'''
A panel clamped at its left edge, 44 high there and 16 at the right, 48 long, 1 thick; E = 1, ν = 1/3, a shear force of 1 spread over the right edge.

| Elements along each side | 2 | 4 | 8 | 16 | 32 | 64 | 128 |
|---|---|---|---|---|---|---|---|
| `tri3` | 6.74 | 11.25 | 17.33 | 21.59 | 23.28 | 23.77 | 23.91 |
| `quad4` | 11.85 | 18.30 | 22.08 | 23.43 | 23.82 | 23.93 | 23.96 |
| `quad4`, incompatible modes | 21.05 | 23.02 | 23.69 | 23.88 | 23.94 | 23.96 | 23.964 |
| `tri6` | 21.65 | 23.48 | 23.86 | 23.93 | 23.95 | 23.96 | 23.965 |
| `quad8` | 22.72 | 23.71 | 23.88 | **23.94** | 23.96 | 23.96 | 23.966 |
''')
    # Raasch
    for k,n,w,nm in (('hex20',36,6,'solid'),('quad4',144,20,'shell')):
        c=take(c7,c7.raasch,k,n,w); e_=c7.hookline(2.)[0]; c[-2]=('solve.probe',{'step':'S','at':[[e_[0],e_[1],10.]]}); tag(c,-2,'mid')
        case('raasch-hook-'+nm,"Raasch's hook under a shear force across its end (%s)"%k,"N. F. Knight, The Raasch challenge for shell elements, AIAA Journal 35(2):375–381, 1997, as described in "+GUIDE%('2.3.6','Tip in-plane shear load on a cantilevered hook','ch02s03ach152')+", which prints 5.020 in for a converged solid",c[:-1],
         [('uz_end','movement of the middle of the loaded end along the force (in)','mid','/nodes/0/displacement/2',5.020,.01 if k=='hex20' else .02,"our own solids settle there: 4.948, 4.985, 4.990, 5.020 (README)",*(["flat shells settle about 3 % above: the spring that holds a node against turning about its normal is soft, so a strip that twists while it is bent is too soft by a share that falls with the square of its thickness, #1077"] if k!='hex20' else []))],'''
A strip 20 in wide and 2 in thick, clamped, curved by 60° on a radius of 14 in and then by 150° the other way on 46 in; E = 3300 psi, ν = 0.35, a force of 1 lb spread
along its free end, across the strip. It bends and, above all, twists. (The numbers stand in millimetres, newtons and megapascals here; the movement is the same number.)

| Elements along × across | 18 × 3 | 36 × 5 | 72 × 10 | 144 × 20 | 288 × 40 |
|---|---|---|---|---|---|
| `hex20` reduced, one layer (two at 144) | 4.948 | 4.985 | 4.990 | 5.020 | |
| the same, **36 × 6**, this case | | 4.985 | | | |
| `quad4` | 4.841 | 4.967 | 5.083 | 5.153 | 5.179 |
| `tri3` | | | 5.023 | 5.124 | |

As a plain curved bar (bending, St Venant twist, shear) it would move by 5.27. Shells against solids for other thicknesses: 2 in +3.2 %, 1 in +0.9 %, 0.5 in −0.0 %.
''')
    # sideways buckling
    def one(): 
        L,b_,t,E=100.,5.,.2,1e4; m=Mesh(1e-5); n,w=80,8; G=[[(L*i/n,0,b_*j/w) for j in range(w+1)] for i in range(n+1)]; [m.quad([G[i][j],G[i+1][j],G[i+1][j+1],G[i][j+1]],'all') for i in range(n) for j in range(w)]
        return inline(m)+[c7.mat(E,0.),c7.shell(t),c7.nset(m,'fix',lambda x,y,z:x<1e-6),c7.nset(m,'in',lambda x,y,z:x>L-1e-6 and 1e-6<z<b_-1e-6),c7.nset(m,'rim',lambda x,y,z:x>L-1e-6 and not 1e-6<z<b_-1e-6),("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"fix"}}),("model.load.create",{"name":"P","type":"force","target":{"set":"in"},"vector":[0,0,-.01/w],"distribution":"per_node"}),("model.load.create",{"name":"Q","type":"force","target":{"set":"rim"},"vector":[0,0,-.005/w],"distribution":"per_node"}),("model.step.create",{"name":"B","procedure":{"type":"buckle","modes":2},"boundary_conditions":["fix"],"loads":["P","Q"]}),("solve.buckle",{"step":"B"})]
    c=tag(one(),-1,'B')
    case('nafems-3dnlg-4-buckling-load','Sideways buckling of a narrow cantilever under a force at its end (quad4 shells)',R24%'3DNLG-4 (geometry and material)'+GUIDE%('4.10.4','3DNLG-4: Lateral torsional buckling of an elastic cantilever subjected to a transverse end load','ch04s10anf87')+"; the load from S. P. Timoshenko, J. M. Gere, Theory of Elastic Stability, 2nd ed. 1961, §6.3, with the warping the clamp prevents",c,
     [('P_cr','lowest buckling load (N)','B','/modes/0/load_factor',.019073,.015,"the equation E Γ φ'''' − G J φ'' = P² (L − x)² φ / (E I) solved numerically; without warping it gives the textbook's 4.013 √(E I G J) / L² = 0.018677",{"scale":.01})],'''
A strip 100 × 5 × 0.2 mm standing on edge, clamped at one end, a downward force at the middle of the other; E = 10,000 MPa, ν = 0. NAFEMS follows its path
beyond the buckling load with an initial bow; its published path was computed with a program, so it is not used. Here only the buckling load.

| | P (N) | against the theory with the clamp |
|---|---|---|
| Textbook, the root free to warp | 0.018677 | −2.1 % |
| with the root clamped against warping (Γ = b³ t³ / 144) | 0.019073 | |
| `quad4` 20 × 2, 40 × 4, **80 × 8**, 160 × 16, 240 × 32 | 0.01946, 0.01931, **0.01924**, 0.01917, 0.01911 | +2.0, +1.2, **+0.9**, +0.5, +0.2 % |
| `hex20` 20 × 1, 40 × 2, 80 × 4, one through the thickness | 0.01960, 0.01936, 0.01924 | +2.8, +1.5, +0.9 % |

For longer strips the clamp counts less: +2.1, 1.0, 0.5 and 0.3 % above the textbook for 100, 200, 400 and 800 mm by the equation; `quad4` with 4 elements across the
height +3.2, 2.1, 1.6 and 1.3 %, of which 1.1 % is that mesh.
''')
    # shear buckling
    for hold,k0 in (('simple',9.3245),('clamped',14.642)):
        L=[]; 
        def r(c,*_,**__): L.append(c); raise Got(c)
        import math as M_
        o,d=c7.run,c7.deck; c7.deck=inline; got={}
        def rr(c,*_,**__): got.setdefault(len(got),c); return [{"modes":[{"load_factor":1.}]}]
        c7.run=rr; c7.SHEAR(); c7.run,c7.deck=o,d; c=list(got[1 if hold=='simple' else 6]); tag(c,-1,'B'); s1=M_.pi**2*2e5/12/(1-.09)*1e-4
        case('plate-shear-buckling-'+hold,'Square plate buckling under shear along its edges, %s (quad4 shells)'%({'simple':'simply supported','clamped':'clamped'}[hold]),"Thin-plate theory (Kirchhoff): k = 9.3245 simply supported and 14.642 clamped, from our own Ritz series of Legendre polynomials (README). The problem is the classic one of S. P. Timoshenko, J. M. Gere, Theory of Elastic Stability, 2nd ed. 1961, article 9.7",c,
         [('k','buckling coefficient k = τ a² t / (π² D)','B','/modes/0/load_factor',k0,.015,"the shell lies within 0.4 %% of the thin plate when the mesh is fine; this mesh is %s"%('at 9.36' if hold=='simple' else 'at 14.80'),{"scale":1/s1})],'''
A plate 100 × 100 × 1 mm, E = 200 GPa, ν = 0.3, a shear force along every edge, τ = 1 MPa. τ_cr = k π² D / (a² t).

| k | `quad4` 16 | **32** | 64 | `tri3` 32 | 64 | thin plate |
|---|---|---|---|---|---|---|
| simply supported | 9.61 | **9.36** | 9.29 | 9.33 | 9.29 | 9.3245 |
| clamped | 15.47 | **14.80** | 14.64 | 14.77 | 14.63 | 14.642 |

**The exact values are our own.** The energy D/2 ∫(w_xx + w_yy)² = τ t ∫ w_x w_y over the square −1…1, with w = (1 − x²)^s (1 − y²)^s times Legendre polynomials in x and y, s = 1 for
a simple support and 2 for a clamp. With 4, 6, 8, 10 and 12 polynomials each way: k = 9.8322, 9.3282, 9.3247, 9.3245, 9.3245 and 14.7016, 14.6424, 14.6421, 14.6420, 14.6420. The
rounded 9.34 and 14.71 often quoted are older approximations.
''')
    # roller
    import tempfile
    def roll(h):
        n,f,pm,p,a,k,u,r,c=c8.roller(h,False); return c,u,f
    def rc(c,*_,**__): raise Got(c)
    h=1.; n,f,pm,p,a,k,u,res,_=c8.roller(h,False); u*=(35e3/f)**.93
    for _i in range(3):
        o=c8.run; box={}
        def cap(c,**kw): box['c']=c; return o(c,**kw)
        # one run at a given push
        src8=open(c8.__file__).read()
        ns={}
        break
    def given(u):
        "the commands at a push u, the mesh written out"
        o,rm=c8.run,os.remove; keep_={}
        def cap(c,*_,**__): keep_['c']=c; keep_['f']=open(c[0][1]['path']).read(); raise Got(c)
        c8.run=cap
        try: c8.roller(h,False)
        except Got: pass
        finally: c8.run=o
        c=list(keep_['c']); nodes=[];els=[];sets={}; mode=None
        for l in keep_['f'].split('\n'):
            if l.startswith('*NODE'): mode='n'; continue
            if l.startswith('*ELEMENT'): mode='e'; st=l.split('ELSET=')[1].strip(); continue
            if l.startswith('*') or not l.strip() or mode is None: continue
            v=l.split(',')
            if mode=='n': nodes.append(("mesh.node.add",{"label":int(v[0]),"xyz":[round(float(v[1]),10),round(float(v[2]),10),0]}))
            else: els.append(("mesh.element.add",{"label":int(v[0]),"kind":"quad4","nodes":[int(x) for x in v[1:]]})); sets.setdefault(st,[]).append(int(v[0]))
        c=[("model.units",{"system":"mm-t-s-N-MPa"})]+nodes+els+[("model.set.create",{"name":a,"elements":b}) for a,b in sets.items()]+c[1:]
        for a,b in c:
            if a=='model.boundary_condition.create' and b['name']=='push': b['values'][1]=-u
        return c
    from fc import run as RUN
    for _i in range(6):
        c=given(u); r=RUN(c,threads=4); f=2*r[-2]['contacts'][0]['normal_force']
        if abs(f/35e3-1)<2e-5: break
        u*=(35e3/f)**.93
    print('roller: push',u,'load',f); c=c[:-1]; tag(c,-1,'S')
    case('roller-on-block','Steel roller on an aluminium block, Hertz contact (quad4, plane strain)',"A. W. A. Konter, Advanced Finite Element Contact Benchmarks, NAFEMS R0094, 2006, the first benchmark, as described in the COMSOL Application Library, 'Cylinder Roller Contact' (https://doc.comsol.com/6.3/doc/com.comsol.help.models.sme.cylinder_roller_contact/models.sme.cylinder_roller_contact.pdf); the pressure from H. Hertz, Über die Berührung fester elastischer Körper, 1882: p₀ = √(F E* / (2 π R))",c,
     [('p_max','highest contact pressure (MPa)','S','/contacts/0/max_pressure/value',3585.4,.01,"Hertz at 35 kN/mm; three meshes with elements of 1, 0.5 and 0.25 mm at the contact are within 0.25 %"),
      ('load','force between roller and block, one half of it (N)','S','/contacts/0/normal_force',17500.,.001,"the push is chosen so that the half model carries 17.5 kN")],"""
A roller of radius 50 mm (E = 210 GPa) pressed on a block (E = 70 GPa), both ν = 0.3, plane strain, no friction, 35 kN per mm of length. Half is modelled. The roller's top is
pushed down by the distance that gives the load. Hertz: p₀ = 3585 MPa over a half width of 6.21 mm.

| Elements at the contact | 1 mm | 0.5 mm | 0.25 mm |
|---|---|---|---|
| `quad4` with incompatible modes, small movements | **−0.1 %** | −0.2 % | −0.2 % |
| `quad4`, large movements | | −2.8 % | −2.8 % |
| `tri3`, large movements | | −0.5 % | −1.5 % |

With large movements the pressure lies below Hertz by a share that falls in step with the pressure: −2.8 % at 3585 MPa, −1.4 % at 1793, −0.7 % at 897. Hertz's theory is for small
strains, and here the aluminium is squeezed by about 5 %.
""")
    # Lee
    c=tag([x for x in take(c9,c9.LEE,((40,1),)) if x[0]!='solve.history'],-1,'S'); c=stepx(c,arc_length={"max_load_factor":.95})
    for a,b_ in c:
        if a=='model.step.create': b_['procedure']['arc_length']={"max_load_factor":1.6,"displacement_limit":{"node":c[[i for i,x in enumerate(c) if x[0]=='model.step.create'][0]][1]['procedure'].get('_',0) or next(d['nodes'][0] for e,d in c if e=='model.set.create' and d['name']=='A'),"direction":2,"displacement":-.6}}
    case('nafems-nl7','NAFEMS NL7 Lee frame, snap-through (hex20, arc length)',TN%'NL7 (P L² / (E I) = 18.552 at the first limit point)'+GUIDE%('4.6.7',"NL7: Lee's frame buckling problem",'ch04s06anf44'),c,
     [('limit','first limit load, P L² / (E I)','S','/critical_points/0/load_factor',18.552,.005,"our own elastica of the frame, without stretching, gives 18.558; finer bricks and shorter arcs 18.56 to 18.59",{"scale":20})],"""
Two bars of 1.2 m, 30 × 20 mm, joined stiffly at a right angle, hinged at both ends; a force down on the upper bar at a fifth of its length from the corner.
E = 71.74 GPa, ν = 0. The frame gives way at the first limit point and passes a second one, where the force points the other way.

| | first limit | second limit |
|---|---|---|
| NAFEMS | 18.552 | |
| elastica, our own solution (the two bars as bent lines, followed along their path) | 18.558 | −9.42 |
| `hex20`, 20 along each bar, one through | 18.71 | −9.51 |
| `hex20`, **40**, one | **18.56** | −9.25 |
| `hex20`, 40, one, and short arcs | 18.59 | −9.30 |
| `hex20`, 80, two, and short arcs | 18.56 | −9.29 |
""")
    # bent bars
    def one_load(f,mesh,P,pos,**k):
        c=[x for x in take(c9,f,(mesh,),**k) if x[0]!='solve.history']
        for a,b_ in c:
            if a=='model.load.create': b_['vector']=[0,0,P]
            if a=='model.step.create': b_['procedure'].pop('load_path',None); b_['procedure'].update(initial_increment=.05 if f is c9.BEND else .01,max_increment=.1)
        return c+[("solve.probe",{"step":"S","at":[pos]})]
    import math as M_
    A=M_.pi/4; c=tag(one_load(c9.BEND,(32,2),600.,[100*M_.sin(A),100-100*M_.cos(A),0],form={"integration":"reduced"}),-1,'tip')
    case('nafems-3dnlg-5','Curved bar of 45°, bent far out of its plane (hex20)',R24%'3DNLG-5 (geometry, material and load)'+GUIDE%('4.10.5','3DNLG-5: Large deflection of a curved elastic cantilever under transverse end load','ch04s10anf88')+"; first in K.-J. Bathe, S. Bolourchi, Large displacement analysis of three-dimensional beam structures, IJNME 14:961–986, 1979; the values are our own solution of the exact rod equations (E. Reissner, On finite deformations of space-curved beams, ZAMP 32:734–744, 1981)",c,
     [('along','end, movement along the clamped direction','tip','/nodes/0/displacement/0',-23.819,.01,"rod equations by shooting, settled to 1e-5"),('across','end, movement towards the centre','tip','/nodes/0/displacement/1',-13.732,.01,"as above"),('up','end, movement along the force','tip','/nodes/0/displacement/2',53.608,.01,"as above")],"""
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
""")
    c=tag(one_load(c9.ZED,(16,2),4000.,[180,10,30],form={"integration":"reduced"}),-1,'tip')
    case('nafems-3dnlg-1','Z-shaped strip pulled nearly straight (hex20)',R24%'3DNLG-1 (geometry and load)'+GUIDE%('4.10.1','3DNLG-1: Elastic large deflection response of a Z-shaped cantilever under an end load','ch04s10anf84')+"; ν = 0 here; the value is our own elastica (README)",c,
     [('up','movement of the end at 4000 N (mm)','tip','/nodes/0/displacement/2',143.152,.005,"elastica of the three pieces without stretching; stretching adds about 0.1 mm")],"""
Three pieces of a strip 20 × 1.7 mm: 60 along, 60 along and 30 up, 60 along. E = 205 GPa, clamped at one end, 4000 N up at the other.
NAFEMS has ν = 0.3; then a strip this wide is neither a bar nor a plate, so the case takes ν = 0, for which the elastica is exact.

| Movement (mm) | 104.5 N | 1263 N | 4000 N |
|---|---|---|---|
| elastica | 79.43 | 132.79 | 143.15 |
| `hex20`, 8, 16, 32 along each piece | 79.20, 79.36, 79.40 | 132.42, 132.81, 132.84 | 142.49, 143.20, 143.27 |
| ν = 0.3: `hex20`, 32 | 78.42 | 132.12 | 142.66 |
| ν = 0.3, elastica as a bar, as a wide plate | 79.43, 75.60 | 132.79, 131.81 | 143.15, 142.44 |
| printed for NAFEMS, computed with a program | 80.42 | 133.1 | 143.5 |

The printed 80.42 at the first load is 1 to 2.5 % above all of these. At 4000 N the elastica has three equilibria; the one reached from rest is meant.
""")
    # NL3
    c=take(c9,c9.NL3); c=[x for x in c if x[0] not in('solve.history','solve.nonlinear','model.step.create','model.load.create')]; q=[]
    T={3300:(8.515,180.7),4400:(1339,2189),5500:(3468,2280),6600:(4986,236.3)}
    for p_,(u_,v_) in T.items():
        c+=[("model.load.create",{"name":"P%d"%p_,"type":"force","target":{"reference_point":"n1"},"vector":[p_,0,0]}),("model.step.create",{"name":"S%d"%p_,"procedure":{"type":"nonlinear_static","nonlinear_geometry":True,"initial_increment":.02,"max_increment":.05,"max_increments":900,"max_iterations":40,"line_search":True},"boundary_conditions":["h1","h9"],"loads":["P%d"%p_]}),("solve.nonlinear",{"step":"S%d"%p_,"#":"S%d"%p_})]
        for w,i,x in (('u',0,u_),('v',1,v_)): q.append(('%s_%d'%(w,p_),'%s at P = %d N (mm)'%({'u':'movement of the loaded end','v':'rise of the sprung end'}[w],p_),'S%d'%p_,'/reference_points/%d/displacement/%d'%(i,i),x,.001,"the two equilibrium equations by hand give the same digits"))
    case('nafems-nl3','NAFEMS NL3 bar on springs, load control (one hex20 bar with stiff ends)',TN%'NL3 (movements at six loads)'+GUIDE%('4.6.3','NL3: Hardening with two variables under load control','ch04s06anf40'),c,q,"""
A bar 2500 long and 25 high (A E = 5e7 N) is pushed at its lower end, which slides; its upper end slides upwards against a spring of 1.5 N/mm, the lower one against 2 N/mm.
The bar swings right over. Here it is a bar of four 20-node bricks, 100 × 100 mm, each end stiff on a reference point that may turn: this tests large turns, couplings
and springs at reference points.

| P (N) | NAFEMS: u, v | by hand | this model |
|---|---|---|---|
| 1100 | 0.1803, 10.37 | 0.1803, 10.374 | 0.1803, 10.374 |
| 2200 | 0.7160, 35.45 | 0.7160, 35.453 | 0.7160, 35.453 |
| 3300 | 8.515, 180.7 | 8.5149, 180.678 | 8.5149, 180.678 |
| 4400 | 1339, 2189 | 1339.32, 2189.16 | 1339.32, 2189.16 |
| 5500 | 3468, 2280 | 3468.48, 2279.72 | 3468.48, 2279.72 |
| 6600 | 4986, 236.3 | 4986.26, 236.32 | 4986.27, 236.26 |
""")
    # NL4
    o4=c9.bars(1.5,.25,1.,0); top=max(x[0] for x in o4[:4000]); print('NL4 limit load by hand',top)
    c=tag([x for x in take(c9,c9.NL4) if x[0]!='solve.history'],-1,'S'); c=stepx(c,initial_increment=.02,max_increment=.03,max_increments=400,arc_length={"max_load_factor":1.0})
    for a,b_ in c:
        if a=='model.load.create': b_['vector']=[6600,0,0]
    case('nafems-nl4','NAFEMS NL4 bar on springs, snap-back (arc length)',TN%'NL4 (the path of the loaded end)'+GUIDE%('4.6.4','NL4: Snap-back under displacement control','ch04s06anf41')+"; the limit load from the two equilibrium equations (README)",c,
     [('limit','first limit load (N)','S','/critical_points/0/load_factor',round(top,2),.002,"by hand from the two equilibrium equations",{"scale":6600})],"""
NL3 with a softer spring beside the bar (0.25 N/mm) and a third one (1 N/mm) through which the load is put in. Under a moving end the load falls back.
The path was followed by arc length and read at the movements NAFEMS lists:

| End moved by | NAFEMS: P, u, v | by hand | this model |
|---|---|---|---|
| 650 | 649.9, 0.0904, 5.241 | 649.91, 0.0904, 5.241 | 649.91, 0.090, 5.242 |
| 1300 | 1300, 0.2328, 13.26 | 1299.77, 0.2328, 13.263 | 1299.77, 0.233, 13.264 |
| 1950 | 1949, 0.5149, 27.08 | 1949.49, 0.5149, 27.076 | 1949.49, 0.515, 27.079 |
| 2600 | 2599, 1.334, 56.50 | 2598.67, 1.3339, 56.502 | 2598.67, 1.334, 56.511 |
| 3250 | 3243, 7.089, 162.6 | 3242.91, 7.0889, 162.634 | 3242.91, 7.091, 162.653 |
| 3900, after the fall | −1099, 4999, 41.95 | −1099.07, 4999.07, **43.39** | −1099, 4999, 45.7 (long arcs, read between two stops) |

The last v of NAFEMS is 3 % low; the two equations leave no room for it.
""")
