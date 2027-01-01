"""Random models of solids, shells and beams, each told in several ways: turned against the axes, in other units, with a finer mesh. The answer must turn with the model, convert with the units and settle with the mesh. This file makes the models; vib.py, heat.py and mixed.py ask the questions."""
import sys,os,random,math,json,tempfile; sys.path[:0]=[os.path.join(os.path.dirname(os.path.abspath(__file__)),'../..')]; import fc; from fc import Mesh
CLI_T=120
FACES={'hex':[(0,1,2,3),(4,7,6,5),(0,4,5,1),(1,5,6,2),(2,6,7,3),(3,7,4,0)],'tet':[(0,1,2),(0,3,1),(1,3,2),(2,3,0)],'wedge':[(0,1,2),(3,5,4),(0,3,4,1),(1,4,5,2),(2,5,3,0)]}
DECK={'hex8':'C3D8','hex20':'C3D20','tet4':'C3D4','tet10':'C3D10','wedge6':'C3D6'}
def turn(axis,deg):
    a=math.radians(deg); n=math.sqrt(sum(x*x for x in axis)); x,y,z=[v/n for v in axis]; c,s=math.cos(a),math.sin(a); C=1-c
    return [[c+x*x*C,x*y*C-z*s,x*z*C+y*s],[y*x*C+z*s,c+y*y*C,y*z*C-x*s],[z*x*C-y*s,z*y*C+x*s,c+z*z*C]]
mul=lambda R,v:[sum(R[i][j]*v[j] for j in range(3)) for i in range(3)]
back=lambda R,v:[sum(R[j][i]*v[j] for j in range(3)) for i in range(3)]
I3=[[1,0,0],[0,1,0],[0,0,1]]
class Units:
    """from mm, t, s and kelvins to a preset: what a number of mm^l t^m s^t K^q becomes"""
    P={'mm-t-s-N-MPa':(1,1,1),'m-kg-s-N-Pa':(1e-3,1e3,1),'mm-kg-ms-kN-GPa':(1,1e3,1e3),'mm-g-ms-N-MPa':(1,1e6,1e3),'in-lbf-s-psi':(1/25.4,1e3/175.12683524647636,1)}
    def __init__(s,name='mm-t-s-N-MPa',deg='°C'): s.name=name; s.L,s.M,s.T=s.P[name]; s.deg=deg; s.Q=1.8 if deg=='°F' else 1.
    def __call__(s,v,l=0,m=0,t=0,q=0): return v*s.L**l*s.M**m*s.T**t*s.Q**q
    def temp(s,c): return {'°C':c,'K':c+273.15,'°F':c*1.8+32}[s.deg]        # a temperature given in °C
    def cmd(s): return ("model.units",{"system":s.name,"temperature":s.deg})
def solid(m,part,P,n,kind):
    """P maps the unit cube; n cells each way"""
    fam='hex' if kind.startswith('hex') else 'tet' if kind.startswith('tet') else 'wedge'; quad=kind in('hex20','tet10'); memo={}; out=[]
    def nd(u):                                                              # u in half cells
        if u not in memo: memo[u]=m.node(P(*[u[i]/2/n[i] for i in range(3)]))
        return memo[u]
    mid=lambda a,b: tuple((x+y)//2 for x,y in zip(a,b))
    for i in range(n[0]):
        for j in range(n[1]):
            for k in range(n[2]):
                c=lambda a,b,d:(2*(i+a),2*(j+b),2*(k+d)); H=[c(0,0,0),c(1,0,0),c(1,1,0),c(0,1,0),c(0,0,1),c(1,0,1),c(1,1,1),c(0,1,1)]
                if fam=='hex': cells=[H]
                elif fam=='wedge': cells=[[H[0],H[1],H[2],H[4],H[5],H[6]],[H[0],H[2],H[3],H[4],H[6],H[7]]]
                else: cells=[[H[0],H[a],H[b],H[6]] for a,b in ((1,2),(2,3),(3,7),(7,4),(4,5),(5,1))]
                for C in cells:
                    E={'hex':[(0,1),(1,2),(2,3),(3,0),(4,5),(5,6),(6,7),(7,4),(0,4),(1,5),(2,6),(3,7)],'tet':[(0,1),(1,2),(2,0),(0,3),(1,3),(2,3)]}.get(fam,[]) if quad else []
                    N=[nd(u) for u in C]+[nd(mid(C[a],C[b])) for a,b in E]; out.append((m.add(DECK[kind],N,part),fam,C))
    def faces(ax,side):
        w=2*n[ax] if side else 0; r=[]
        for e,f,C in out:
            for q,F in enumerate(FACES[f]):
                if all(C[a][ax]==w for a in F): r.append({"element":e,"face":q+1})
        return r
    nodes=lambda ax,side:sorted({v for u,v in memo.items() if u[ax]==(2*n[ax] if side else 0)})
    return faces,nodes,nd
def make(seed,R=I3,U=None,fine=1,parts=None,kind=None,shift=(0,0,0)):
    """R turns it, U tells it in other units, fine divides the elements"""
    U=U or Units(); r=random.Random(seed); pick=r.choice; kind0=pick(['hex8','hex20','hex20','tet10','tet10','tet4','wedge6']); kind=kind or kind0
    L,W,H=r.uniform(40,70),r.uniform(25,45),r.uniform(12,25); n=[r.randint(2,4),r.randint(1,3),r.randint(1,2)]; bend=r.uniform(-.15,.15); quad=kind in('hex20','tet10'); n=[x*fine for x in n]
    has=dict(plate=r.random()<.6,beam=r.random()<.6,point=r.random()<.5,mass=r.random()<.5,hinge=r.random()<.15); has.update(parts or {})
    m=Mesh(1e-4); warp=lambda u,v,w:(L*u+bend*W*v*(1-v)*4*u*(1-u),W*v*(1+.2*bend*u),H*w*(1+bend*u))
    put=lambda p:[a+b for a,b in zip(mul(R,p),shift)]; fac,nod,nd=solid(m,'solid',lambda a,b,c:put(warp(a,b,c)),n,kind); q=2 if quad else 1
    nx,ny=n[0]*q,n[1]*q; top=lambda i,j:warp(i/nx,j/ny,1.); hx=L/nx; sets={}
    X=[top(nx,j) for j in range(ny+1)]; out=r.uniform(20,50); drop=r.uniform(-10,10); no=max(1,round(out/hx)) if fine==1 else 2*max(1,round(out/(L/(nx//fine)))) ; no=max(1,round(out/(L*fine/nx)))*fine
    if has['plate']:
        tri=r.random()<.3; g=[[top(i,j) for j in range(ny+1)] for i in range(0 if not has['hinge'] else nx,nx+1)]+[[(x+out*k/no,y,z+drop*(k/no)**2) for x,y,z in X] for k in range(1,no+1)]
        pl=[]
        for a in range(len(g)-1):
            for b in range(ny):
                Q=[put(g[a][b]),put(g[a+1][b]),put(g[a+1][b+1]),put(g[a][b+1])]
                if tri: pl+=[m.quad(Q[:3],'plate'),m.quad([Q[0],Q[2],Q[3]],'plate')]
                else: pl.append(m.quad(Q,'plate'))
        free=g[-1][0]
    else: free=top(nx,0); r.random()
    nb=r.randint(2,4)*fine; lb=r.uniform(40,90); d=[r.uniform(-.3,.6),r.uniform(-.8,.2),r.uniform(-1,1)]; dl=math.sqrt(sum(x*x for x in d)); d=[x/dl for x in d]
    if has['beam'] and has['plate'] and not has['hinge']:                       # the beam first runs along the plate's edge, as a rib; on one node alone it would be far too soft
        rib=[m.node(put(p)) for p in g[-1]]; [m.add('B31',[a,b],'beam') for a,b in zip(rib,rib[1:])]
    if has['beam']:
        B=[m.node(put([free[i]+lb*k/nb*d[i] for i in range(3)])) for k in range(nb+1)]; [m.add('B31',[a,b],'beam') for a,b in zip(B,B[1:])]; end=B[-1]
    f=tempfile.mktemp(suffix='.inp'); keep=m.xyz; m.xyz=[[U(v,1) for v in p] for p in keep]; m.write(f); m.xyz=keep
    c=[("deck.read",{"format":"abaqus","units":U.name,"path":f}),U.cmd()]; E,nu,rho,al=pick([210000.,70000.,3000.]),r.uniform(.2,.38),r.uniform(1e-9,8e-9),r.uniform(1e-5,8e-5)
    k,cp=r.uniform(5,200),r.uniform(4e8,2e9)                                     # mW/(mm K) is t mm/s^3/K, mJ/(t K) is mm^2/s^2/K
    c.append(("model.material.create",{"name":"M","elastic":{"type":"isotropic","young":U(E,-1,1,-2),"poisson":nu},"density":U(rho,-3,1),"thermal":{"expansion":U(al,q=-1),"reference_temperature":U.temp(20.),"conductivity":U(k,1,1,-3,-1),"specific_heat":U(cp,2,0,-2,-1)}}))
    th=r.uniform(2,6); o=pick([0,0,.5,-.3]); pr=pick([{"type":"rectangle","width":5,"height":9},{"type":"circle","radius":4},{"type":"pipe","radius":5,"thickness":1.5},{"type":"i","height":12,"width":8,"web":2,"flange":2},{"type":"box","width":9,"height":9,"thickness":1.5}]); ori=[d[1],-d[0],0.] if abs(d[2])<.9 else [1,0,0]
    sec={'solid':{"type":"solid"},'plate':{"type":"shell","thickness":U(th,1),**({"offset":o} if o else {})},'beam':{"type":"beam","profile":{a:(U(b,1) if a!='type' else b) for a,b in pr.items()},"orientation":mul(R,ori)}}
    im=r.random()<.7
    for p in m.sets: c+=[("model.set.create",{"name":"e_"+p,"elements":m.sets[p]}),("model.section.create",{"name":p,"set":"e_"+p,"material":"M","kind":sec[p],**({"formulation":{"incompatible_modes":True}} if p=='solid' and kind=='hex8' and im else {})})]
    S=lambda a,**kw: c.append(("model.set.create",{"name":a,**kw}))
    S('root',nodes=nod(0,0)); S('rootf',faces=fac(0,0)); S('topf',faces=fac(2,1)); S('sidef',faces=fac(1,1)); S('lowf',faces=fac(2,0)); S('all',nodes=list(range(1,len(m.xyz)+1)))
    if has['beam']: S('end',nodes=[end])
    if has['plate']: S('platef',faces=[{"element":e,"face":1} for e in m.sets['plate']])
    if has['point']:
        c+=[("model.reference_point.create",{"name":"Q","xyz":[U(v,1) for v in put((L/2,W+12,H/2))]}),("model.coupling.create",{"name":"q","reference_point":"Q","set":"sidef","kind":pick(['kinematic','distributing'])})]
        if has['mass']:
            J=[[300.,40.,-20.],[40.,500.,10.],[-20.,10.,400.]]; G=[[sum(R[a][i]*J[i][j]*R[b][j] for i in range(3) for j in range(3)) for b in range(3)] for a in range(3)]
            c.append(("model.mass.create",{"name":"m","target":{"reference_point":"Q"},"mass":U(1e-4,m=1),"inertia":[U(v*1e-4,2,1) for v in (G[0][0],G[1][1],G[2][2],G[0][1],G[0][2],G[1][2])]}))
    info=dict(seed=seed,kind=kind+('+im' if kind=='hex8' and im else ''),n=n,has=''.join(a[0] if v else '-' for a,v in has.items()),E=E,nodes=len(m.xyz)); return m,c,info,has,r,U,R,f
def run(c,timeout=None,save=None):
    try: return fc.run(c,timeout=timeout or CLI_T,threads=2)
    except SystemExit as e: return ' '.join(str(e).split('error: ')[-1].split())[:330]
    except Exception as e: return 'timeout '+type(e).__name__
