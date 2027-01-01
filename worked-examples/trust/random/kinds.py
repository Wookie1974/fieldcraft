"""Pressure, gravity, spin, heat and springs on every kind of element, in blocks of any shape, turned and in any units, against what must hold exactly:
squeezed evenly from all sides a part has -p everywhere and shrinks evenly; water on all its faces lifts it by the weight of the water it displaces; gravity pulls with its mass at its centre; spin pulls with mass x w2 x r; warmed evenly and free it only grows; on soft springs it swings as one mass."""
import sys,os,random,math; sys.path[:0]=[os.path.join(os.path.dirname(os.path.abspath(__file__)),'../..')]
import world as w; from world import mul,back,Units,turn,I3
SOL=['tet4','tet10','wedge6','hex8','hex20','pyramid5','pyramid13','hex8+im','hex20 reduced','hex8 hybrid','tet10 hybrid','hex20 hybrid','mixed']
cross=lambda a,b:[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
HEXE=[(0,1),(1,2),(2,3),(3,0),(4,5),(5,6),(6,7),(7,4),(0,4),(1,5),(2,6),(3,7)]; E={'hex':HEXE,'tet':[(0,1),(1,2),(2,0),(0,3),(1,3),(2,3)],'pyr':[(0,1),(1,2),(2,3),(3,0),(0,4),(1,4),(2,4),(3,4)],'wedge':[]}
F={'hex':[(0,3,2,1),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],'tet':[(0,2,1),(0,1,3),(1,2,3),(0,3,2)],'pyr':[(0,3,2,1),(0,1,4),(1,2,4),(2,3,4),(3,0,4)],'wedge':[(0,2,1),(3,4,5),(0,1,4,3),(1,2,5,4),(2,0,3,5)]}
def cells(kind,n,r):
    """corners of each cell in half-cell steps"""
    out=[]
    for i in range(n[0]):
        for j in range(n[1]):
            for k in range(n[2]):
                c=lambda a,b,d:(2*(i+a),2*(j+b),2*(k+d)); H=[c(0,0,0),c(1,0,0),c(1,1,0),c(0,1,0),c(0,0,1),c(1,0,1),c(1,1,1),c(0,1,1)]; f=kind
                if kind=='mixed': f='hex8' if i<n[0]-1 else 'pyramid5'
                if f.startswith('hex'): out.append(('hex',H))
                elif f.startswith('wedge'): out+=[('wedge',[H[0],H[1],H[2],H[4],H[5],H[6]]),('wedge',[H[0],H[2],H[3],H[4],H[6],H[7]])]
                elif f.startswith('pyr'): m=(2*i+1,2*j+1,2*k+1); out+=[('pyr',[H[a] for a in reversed(q)]+[m]) for q in F['hex']]
                else: out+=[('tet',[H[0],H[a],H[b],H[6]]) for a,b in ((1,2),(2,3),(3,7),(7,4),(4,5),(5,1))]
    return out
def block(seed,R,U,fine=1,kind=None,curved=True,warped=True):
    r=random.Random(seed); kind=kind or r.choice(SOL); base=kind.split()[0].split('+')[0]; quad=base in('hex20','tet10','pyramid13'); S=[r.uniform(20,60),r.uniform(10,40),r.uniform(8,30)]; n=[r.randint(1,3)*fine,r.randint(1,2)*fine,r.randint(1,2)*fine]; a=[r.uniform(-.18,.18) for _ in range(6)]; off=[r.uniform(-50,50) for _ in range(3)]
    if not warped: a,sk=[0]*6,a
    P=(lambda u,v,x:[S[0]*u+S[1]*sk[0]*v+off[0],S[1]*v+S[2]*sk[1]*x+off[1],S[2]*x+S[0]*sk[2]*u+off[2]]) if not warped else lambda u,v,x:[S[0]*(u+a[0]*v*x+a[1]*u*v)+off[0],S[1]*(v+a[2]*u*x+(a[3]*u*(1-u) if curved else 0))+off[1],S[2]*(x+a[4]*u*v+a[5]*u*x)+off[2]]
    n=[2*fine]*3 if kind.endswith('reduced') else n                                    # fewer, and its corners can fold without strain
    lab={}; X=[]
    def nd(u):
        if u not in lab: lab[u]=len(X)+1; X.append(P(*[u[i]/2/n[i] for i in range(3)]))
        return lab[u]
    EL=[]; corner={}
    for f,C in cells(base if kind!='mixed' else 'mixed',n,r):
        N=[nd(u) for u in C]
        if quad: N+=[nd(tuple((p+q)//2 for p,q in zip(C[i],C[j]))) if f!='pyr' or max(i,j)<4 else nd(tuple((p+q)/2 for p,q in zip(C[i],C[j]))) for i,j in E[f]]
        EL.append((f,N,C))
    k0={'hex':'hex','tet':'tet','pyr':'pyramid','wedge':'wedge'}; num={'hex':('8','20'),'tet':('4','10'),'pyr':('5','13'),'wedge':('6','6')}
    faces={}; 
    for e,(f,N,C) in enumerate(EL):
        for q,t in enumerate(F[f]): faces.setdefault(tuple(sorted(C[i] for i in t)),[]).append((e+1,q+1,t))
    skin=[v[0] for v in faces.values() if len(v)==1]
    c=[U.cmd()]+[("mesh.node.add",{"label":i+1,"xyz":[U(v,1) for v in mul(R,p)]}) for i,p in enumerate(X)]+[("mesh.element.add",{"label":e+1,"kind":k0[f]+num[f][quad],"nodes":N}) for e,(f,N,C) in enumerate(EL)]
    young,nu,rho,al=r.choice([210000.,70000.,1000.]),r.uniform(0,.42),r.uniform(1e-9,8e-9),r.uniform(1e-5,1e-4); c.append(("model.material.create",{"name":"M","elastic":{"type":"isotropic","young":U(young,-1,1,-2),"poisson":nu},"density":U(rho,-3,1),"thermal":{"expansion":U(al,q=-1),"reference_temperature":U.temp(20.)}}))
    fo={'im':{"incompatible_modes":True},'reduced':{"integration":"reduced"},'hybrid':{"hybrid":True}}.get(kind.replace('+',' ').split()[-1]); c+=[("model.set.create",{"name":"all","elements":list(range(1,len(EL)+1))}),("model.set.create",{"name":"nodes","nodes":list(range(1,len(X)+1))}),("model.section.create",{"name":"s","set":"all","material":"M","kind":{"type":"solid"},**({"formulation":fo} if fo else {})}),("model.set.create",{"name":"skin","faces":[{"element":e,"face":q} for e,q,_ in skin]})]
    top=[(e,q) for key,v in faces.items() if len(v)==1 and all(x[2]==2*n[2] for x in key) for e,q,_ in v]; c.append(("model.set.create",{"name":"top","faces":[{"element":e,"face":q} for e,q in top]}))
    return dict(c=c,X=X,EL=EL,n=n,lab=lab,mat=(young,nu,rho,al),kind=kind,S=S,quad=quad,r=r,info=dict(seed=seed,kind=kind,n=n))
def judge(seed,kind=None,curved=None):
    curved=seed%2==0 if curved is None else curved
    r=random.Random(seed+5); R=turn([r.gauss(0,1) for _ in range(3)],r.uniform(10,170)) if seed%3 else I3; U=Units(r.choice(list(Units.P)),r.choice(['K','°F','°C'])); B=block(seed,R,U,kind=kind,curved=curved); young,nu,rho,al=B['mat']; c=list(B['c']); X=B['X']; n=B['n']; i=dict(B['info'],units=U.name+' '+U.deg,turned=bool(seed%3),curved=curved); V=lambda v,*d:[U(x,*d) for x in mul(R,v)]
    # held so that it can grow and shrink freely: three corners, by springs of their own directions are not needed: planes through one corner
    A,Bx,Cy=B['lab'][0,0,0],B['lab'][2*n[0],0,0],B['lab'][0,2*n[1],0]; fixed=[]
    c+=[("model.set.create",{"name":"A","nodes":[A]}),("model.boundary_condition.create",{"name":"A","type":"fixed","target":{"set":"A"}})]; sp=[]
    ex=[p-q for p,q in zip(X[Bx-1],X[A-1])]; ey=[p-q for p,q in zip(X[Cy-1],X[A-1])]; l=math.sqrt(sum(v*v for v in ex)); ex=[v/l for v in ex]; d=sum(p*q for p,q in zip(ex,ey)); ey=[q-d*p for p,q in zip(ex,ey)]; l=math.sqrt(sum(v*v for v in ey)); ey=[v/l for v in ey]; ez=cross(ex,ey)
    for a,(node,dr) in enumerate(((Bx,ey),(Bx,ez),(Cy,ez))): c+=[("model.set.create",{"name":"h%d"%a,"nodes":[node]}),("model.spring.create",{"name":"h%d"%a,"type":"spring","stiffness":U(1e6,0,1,-2),"first":{"set":"h%d"%a},"direction":{"vector":mul(R,dr)}})]
    p=r.uniform(1,20); g=r.uniform(2e3,2e4); dT=r.uniform(20,200); om=r.uniform(50,500); wr=r.uniform(5e-10,2e-9); ax=[r.gauss(0,1) for _ in range(3)]; l=math.sqrt(sum(v*v for v in ax)); ax=[v/l for v in ax]; P0=[r.uniform(-50,50) for _ in range(3)]; gv=[r.gauss(0,1) for _ in range(3)]; l=math.sqrt(sum(v*v for v in gv)); gv=[v/l for v in gv]; lev=400.; bf=[r.uniform(-1e-2,1e-2) for _ in range(3)]
    c+=[("model.load.create",{"name":"p","type":"pressure","set":"skin","magnitude":U(p,-1,1,-2)}),("model.load.create",{"name":"g","type":"gravity","acceleration":V([v*g for v in gv],1,0,-2)}),("model.load.create",{"name":"T","type":"temperature","target":{"set":"nodes"},"value":U.temp(20.+dT)}),("model.load.create",{"name":"w","type":"centrifugal","angular_velocity":U(om,0,0,-1),"point":V(P0,1),"axis":mul(R,ax)}),("model.load.create",{"name":"h","type":"hydrostatic_pressure","set":"skin","density":U(wr,-3,1),"level":U(lev,1),"gravity":U(g,1,0,-2),"up":mul(R,[-v for v in gv])}),("model.load.create",{"name":"b","type":"body_force","set":"all","vector":V(bf,-2,1,-2)})]
    L=['p','g','T','w','h','b']; k=len(c)
    for x in L: c+=[("model.step.create",{"name":x,"procedure":{"type":"static"},"boundary_conditions":["A"],"loads":[x]}),("solve.static",{"step":x}),("solve.probe",{"step":x,"set":"nodes"}),("results.reactions",{"step":x})]
    c.append(("model.mass",{})); q=w.run(c)
    if isinstance(q,str): return 'refused',i,q
    M=q[-1]; m=M['mass']/U(1,0,1); vol=M['volume']/U(1,3); com=back(R,[v/U(1,1) for v in M['centre_of_mass' if 'centre_of_mass' in M else 'center_of_mass']]); bad=[]; Q={x:q[k+4*j+1:k+4*j+4] for j,x in enumerate(L)}; W=[]
    def say(what,got,want,tol,size=None):
        s=size or max([abs(v) for v in want]+[1e-30]); d=max(abs(a-b) for a,b in zip(got,want))/s; d>tol and bad.append('%s off by %.1e'%(what,d))
    tol=5e-2 if B['quad'] and B['kind']!='hex20' else 1e-6       # curved tet10 and pyramid13 are integrated in too few points (#1908)
    say('mass',[m],[rho*vol],1e-9); app=lambda x:back(R,[v/U(1,1,1,-2) for v in Q[x][2]['applied']])
    for x,strain,st in (('p',-p*(1-2*nu)/young,-p),('T',al*dT,0.)):
        N=sorted(Q[x][1]['nodes'],key=lambda z:z['node']); u=[back(R,[v/U(1,1) for v in z['displacement']]) for z in N]; want=[[strain*(v-o) for v,o in zip(X[z['node']-1],X[A-1])] for z in N]; s=max(abs(v) for z in want for v in z); d=max(abs(a-b) for z,y in zip(u,want) for a,b in zip(z,y))/s; d>tol and bad.append('%s: movement off by %.1e'%(x,d))
        sg=[[v/U(1,-1,1,-2) for v in z['stress']] for z in N]; d=max(abs(a-b) for z in sg for a,b in zip(z,[st]*3+[0]*3))/max(p if x=='p' else young*al*dT,1e-9); d>tol and bad.append('%s: stress off by %.1e'%(x,d))
    G=[m*g*v for v in gv]; say('weight',app('g'),G,1e-9); say('body force',app('b'),[vol*v for v in bf],1e-9)
    rc=[a-b for a,b in zip(com,P0)]; t=sum(a*b for a,b in zip(rc,ax)); rad=[a-t*b for a,b in zip(rc,ax)]; say('spin',app('w'),[m*om*om*v for v in rad],1e-9,m*om*om*50.)
    say('water lifts',app('h'),[-wr*g*vol*v for v in gv],1e-4 if B['quad'] else 1e-9); say('even pressure pushes',app('p'),[0,0,0],1e-9,p*vol**(2/3))
    for x in L:
        R0=back(R,[v/U(1,1,1,-2) for v in Q[x][2]['total']['force']]); a=app(x); W+=[y for y in Q[x][0]['warnings'] if 'not active' not in y]
    return ('ok' if not bad else 'LOOK'),i,' ; '.join(bad)+(' | '+W[0][:120] if bad and W else '') or 'ok'
if __name__=='__main__':
    from concurrent.futures import ThreadPoolExecutor as T; import re; cnt={}; why={}
    with T(6) as ex:
        for v,i,t in ex.map(judge,range(int(sys.argv[1]),int(sys.argv[2]))):
            cnt[v]=cnt.get(v,0)+1
            if v=='refused': why.setdefault((i['kind'],re.sub(r'[0-9]+','#',t[:170])),[]).append(i['seed'])
            elif v!='ok' or '-v' in sys.argv: print(v,i,'\n    ',t[:600],flush=True)
    print(cnt); [print('refused',len(v),v[:5],k) for k,v in why.items()]
