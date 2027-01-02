"""Third round: FC=... python3 c7.py RAASCH COOK LTB SHEAR"""
import sys,os,math,json; HERE=os.path.dirname(os.path.abspath(__file__)); sys.path[:0]=[os.environ.get('WE',HERE+'/../..')]; from fc import run,Mesh
def deck(m,units="mm-t-s-N-MPa"):
    f='/tmp/_c7_%d.inp'%os.getpid(); m.write(f); return [("deck.read",{"format":"abaqus","units":units,"path":f})]
def mat(E,nu,rho=None): return ("model.material.create",{"name":"M","elastic":{"type":"isotropic","young":E,"poisson":nu},**({"density":rho} if rho else {})})
def nset(m,name,f): return ("model.set.create",{"name":name,"nodes":[i+1 for i,p in enumerate(m.xyz) if f(*p)]})
def solid(part='all',form=None): return ("model.section.create",{"name":"s","set":part,"material":"M","kind":{"type":"solid"},**({"formulation":form} if form else {})})
def shell(t,part='all',form=None): return ("model.section.create",{"name":"s","set":part,"material":"M","kind":{"type":"shell","thickness":t},**({"formulation":form} if form else {})})
def bc(name,s,v): return ("model.boundary_condition.create",{"name":name,"type":"displacement","target":{"set":s},"values":v})
def edge_forces(ids,total):
    "consistent shares of an even line load along nodes given in order (linear: 2 per element; quadratic: 3)"
# ---- the hook: clamp at x=0, radius 14 over 60 degrees, then 46 over 150 the other way; width 20 along z
def hookline(s):
    "s 0..2: point of the middle line and its normal"
    if s<=1: a=math.radians(60)*s; return (14*math.sin(a),14-14*math.cos(a)),(-math.sin(a),math.cos(a))
    a=math.radians(60)-math.radians(150)*(s-1); x0,y0=14*math.sin(math.radians(60)),7.; cx,cy=x0+46*math.sin(math.radians(60)),y0-23.
    return (cx-46*math.sin(a),cy+46*math.cos(a)),(-math.sin(a),math.cos(a))
def hook_s(n): k=max(1,round(n*14*60/(14*60+46*150))); return [i/k for i in range(k+1)]+[1+(i+1)/(n-k) for i in range(n-k)]
TH=2.
def raasch(kind,n,w,t=1):
    m=Mesh(1e-5); S=hook_s(n)
    if kind in('quad4','tri3'):
        G=[[(*hookline(s)[0],20*j/w) for j in range(w+1)] for s in S]
        for i in range(n):
            for j in range(w):
                q=[G[i][j],G[i+1][j],G[i+1][j+1],G[i][j+1]]; [m.quad(q,'all')] if kind=='quad4' else [m.quad(x,'all') for x in ((q[0],q[1],q[2]),(q[0],q[2],q[3]))]
    else: m.hexes(lambda u,v,z:(lambda p,nn:(p[0]+nn[0]*(v-.5)*TH,p[1]+nn[1]*(v-.5)*TH,20*z))(*hookline(u)),S,t,w,'all')
    E=hookline(2.)[0]; end=lambda x,y,z:abs(y-E[1])<1e-3 and abs(x-E[0])<TH/2+.01; c=deck(m)
    c+=[mat(3300.,.35),shell(TH) if kind in('quad4','tri3') else solid(form={"integration":"reduced"}),nset(m,'fix',lambda x,y,z:x<1e-6 and abs(y)<TH/2+.01),nset(m,'end',end),nset(m,'mid',lambda x,y,z:end(x,y,z) and abs(z-10)<10/w+1e-6 and abs(x-E[0])<(1e-3 if t==1 and kind[0]!='h' else TH/2+.1)),
        ("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"fix"}})]
    # even shear over the end: consistent nodal shares
    ids=[i+1 for i,p in enumerate(m.xyz) if end(*p)]; W={}
    if kind in('quad4','tri3'):
        for i in ids: z=m.xyz[i-1][2]; W[i]=1/w*(.5 if z<1e-6 or z>20-1e-6 else 1)
    else:
        for (i,j,k),sh in [(e,0) for e in [(0,0,0)]]: pass
        for a in range(t):
            for b in range(w):
                P=lambda u,v:min(ids,key=lambda q:math.dist(m.xyz[q-1],(E[0]+hookline(2.)[1][0]*((a+u)/t-.5)*TH,E[1],20*(b+v)/w)))
                for u,v in ((0,0),(1,0),(1,1),(0,1)): W[P(u,v)]=W.get(P(u,v),0)-1/12/t/w
                for u,v in ((.5,0),(1,.5),(.5,1),(0,.5)): W[P(u,v)]=W.get(P(u,v),0)+1/3/t/w
    V={}; [V.setdefault(round(x,12),[]).append(i) for i,x in W.items()]; L=[]
    for k,(f,ii) in enumerate(sorted(V.items())): c+=[("model.set.create",{"name":"e%d"%k,"nodes":ii}),("model.load.create",{"name":"l%d"%k,"type":"force","target":{"set":"e%d"%k},"vector":[0,0,f],"distribution":"per_node"})]; L.append("l%d"%k)
    c+=[("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":["fix"],"loads":L}),("solve.static",{"step":"S"}),("solve.probe",{"step":"S","set":"mid"}),("results.reactions",{"step":"S","sets":["fix"]})]
    r=run(c,threads=5); return len(m.xyz),sum(q['displacement'][2] for q in r[-2]['nodes'])/len(r[-2]['nodes']),sum(W.values()),[w_[:90] for w_ in r[-3]['warnings']][:2]
def RAASCH():
    for k,n,w,t in (('quad4',18,3,1),('quad4',36,5,1),('quad4',72,10,1),('quad4',144,20,1),('quad4',288,40,1),('tri3',72,10,1),('tri3',144,20,1),('hex20',18,3,1),('hex20',36,5,1),('hex20',72,10,1),('hex20',144,20,2)): print('Raasch',k,n,w,t,'nodes %d: %.4f in (load %.3f) %s'%raasch(k,n,w,t),flush=True)
def RTHIN():
    global TH
    for TH in (2.,1.,.5): a=raasch('quad4',288,40)[1]; b=raasch('hex20',144,20,2 if TH>1 else 1)[1]; print('hook %.1f in thick: quad4 %.5g, hex20 %.5g, %+.2f %%'%(TH,a,b,100*(a/b-1)),flush=True)
# ---- Cook's panel, plane stress, E 1, nu 1/3, shear 1 on the right edge
def cook(kind,n,form=None):
    c=[("model.units",{"system":"mm-t-s-N-MPa"}),("mesh.block",{"body":"P","kind":kind,"corners":[[0,0,0],[48,44,0],[48,60,0],[0,44,0]],"divisions":[n,n],"edges":[{"corners":[2,3],"name":"end"},{"corners":[4,1],"name":"root"}]}),
       ("model.set.create",{"name":"all","geometry":[{"body":"P","face":"area"}]}),("model.set.create",{"name":"root","geometry":[{"body":"P","edge":"root"}]}),("model.set.create",{"name":"end","geometry":[{"body":"P","edge":"end"}]}),
       mat(1.,1/3),("model.section.create",{"name":"s","set":"all","material":"M","kind":{"type":"plane_stress","thickness":1.},**({"formulation":form} if form else {})}),bc('root','root',[0,0,None,None,None,None]),
       ("model.load.create",{"name":"F","type":"force","target":{"set":"end"},"vector":[0,1,0]}),("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":["root"],"loads":["F"]}),("solve.static",{"step":"S"}),("solve.probe",{"step":"S","at":[[48,52,0]]})]
    r=run(c,threads=4); return r[-1]['nodes'][0]['displacement'][1]
def COOK():
    for k,f in (('tri3',None),('quad4',None),('quad4',{"incompatible_modes":True}),('tri6',None),('quad8',None),('quad8',{"integration":"reduced"})): print('Cook',k,f or '',['%d: %.3f'%(n,cook(k,n,f)) for n in (2,4,8,16,32,64,128)],flush=True)
# ---- shares of an even load on shell or hexahedron faces are made by the program: forces on face sets
def buckle(c,bcs,loads,n=3): return c+[("model.step.create",{"name":"B","procedure":{"type":"buckle","modes":n},"boundary_conditions":bcs,"loads":loads}),("solve.buckle",{"step":"B"})]
def factors(r): return [x.get('load_factor',x.get('eigenvalue',x.get('factor'))) for x in r[-1]['modes']]
LL=100.
def LTB():
    """narrow cantilever 100 x 5 x 0.2, E 1e4, nu 0, force across its end: P = 4.013 sqrt(E I G J)/L^2"""
    L,b,t,E,G=LL,5.,.2,1e4,5e3; I=b*t**3/12; J=b*t**3/3*(1-192*t/math.pi**5/b*sum(math.tanh(k*math.pi*b/2/t)/k**5 for k in range(1,40,2))); P=4.013*math.sqrt(E*I*G*J)/L**2; print('sideways buckling, theory P %.6f'%P)
    for k,n,w in (("quad4",80,8),("quad4",160,16),("quad4",240,32)):
        m=Mesh(1e-5); G_=[[(L*i/n,0,b*j/w) for j in range(w+1)] for i in range(n+1)]
        for i in range(n):
            for j in range(w): q=[G_[i][j],G_[i+1][j],G_[i+1][j+1],G_[i][j+1]]; [m.quad(x,'all') for x in ([q] if k=='quad4' else [q[:3],[q[0],q[2],q[3]]])]
        c=deck(m)+[mat(E,0.),shell(t),nset(m,'fix',lambda x,y,z:x<1e-6),nset(m,'in',lambda x,y,z:x>L-1e-6 and 1e-6<z<b-1e-6),nset(m,'rim',lambda x,y,z:x>L-1e-6 and not 1e-6<z<b-1e-6),("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"fix"}}),("model.load.create",{"name":"P","type":"force","target":{"set":"in"},"vector":[0,0,-.01/w],"distribution":"per_node"}),("model.load.create",{"name":"Q","type":"force","target":{"set":"rim"},"vector":[0,0,-.005/w],"distribution":"per_node"})]
        f=factors(run(buckle(c,["fix"],["P","Q"]),threads=5)); print('  ',k,n,w,'P %.6f, %+.2f %%'%(min(abs(x) for x in f)*.01,100*(min(abs(x) for x in f)*.01/P-1)),[round(x,3) for x in f],flush=True)
    for n,w in ((20,1),(40,2),(80,4)):
        c=[("model.units",{"system":"mm-t-s-N-MPa"}),("mesh.block",{"body":"P","kind":"hex20","corners":[[0,0,0],[L,0,0],[L,t,0],[0,t,0],[0,0,b],[L,0,b],[L,t,b],[0,t,b]],"divisions":[n,1,w],"faces":{"6":"root","4":"tip"}})]+[("model.set.create",{"name":a,"geometry":[g]}) for a,g in (('all',{"body":"P"}),('fix',{"body":"P","face":"root"}),('tip',{"body":"P","face":"tip"}))]+[mat(E,0.),solid(),("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"fix"}}),("model.load.create",{"name":"P","type":"force","target":{"set":"tip"},"vector":[0,0,-.01]})]
        f=factors(run(buckle(c,["fix"],["P"]),threads=5)); print('   hex20',n,w,'P %.6f, %+.2f %%'%(min(abs(x) for x in f)*.01,100*(min(abs(x) for x in f)*.01/P-1)),flush=True)
def LTBL():
    """is the difference the clamped end? longer beams in shells; the clamp stops the twisting at the root, about one unit of length"""
    global LL
    for LL in (100.,200.,400.,800.):
        L,b,t,E,G=LL,5.,.2,1e4,5e3; J=b*t**3/3*(1-192*t/math.pi**5/b*sum(math.tanh(k*math.pi*b/2/t)/k**5 for k in range(1,40,2))); P=4.013*math.sqrt(E*b*t**3/12*G*J)/L**2; n=int(L*.8); w=4; m=Mesh(1e-5); G_=[[(L*i/n,0,b*j/w) for j in range(w+1)] for i in range(n+1)]; [m.quad([G_[i][j],G_[i+1][j],G_[i+1][j+1],G_[i][j+1]],'all') for i in range(n) for j in range(w)]; q=P/4
        c=deck(m)+[mat(E,0.),shell(t),nset(m,'fix',lambda x,y,z:x<1e-6),nset(m,'in',lambda x,y,z:x>L-1e-6 and 1e-6<z<b-1e-6),nset(m,'rim',lambda x,y,z:x>L-1e-6 and not 1e-6<z<b-1e-6),("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"fix"}}),("model.load.create",{"name":"P","type":"force","target":{"set":"in"},"vector":[0,0,-q/w],"distribution":"per_node"}),("model.load.create",{"name":"Q","type":"force","target":{"set":"rim"},"vector":[0,0,-q/2/w],"distribution":"per_node"})]
        f=factors(run(buckle(c,["fix"],["P","Q"]),threads=5)); print('   length %g: %+.2f %% of the theory'%(L,100*(min(abs(x) for x in f)*q/P-1)),flush=True)
def SHEAR():
    """square plate under shear along its edges, 100 x 100 x 1: tau = k pi^2 D/(a^2 t), k 9.34 simply supported, 14.71 clamped"""
    a,t,E,nu=100.,1.,2e5,.3; s1=math.pi**2*E/12/(1-nu*nu)*(t/a)**2
    for hold,k0 in (('simple',9.34),('clamped',14.71)):
        for k,n in (('quad4',16),('quad4',32),('quad4',64),('tri3',32),('tri3',64)):
            m=Mesh(1e-5); G_=[[(a*i/n,a*j/n,0) for j in range(n+1)] for i in range(n+1)]
            for i in range(n):
                for j in range(n): q=[G_[i][j],G_[i+1][j],G_[i+1][j+1],G_[i][j+1]]; [m.quad(x,'all') for x in ([q] if k=='quad4' else [q[:3],[q[0],q[2],q[3]]])]
            c=deck(m)+[mat(E,nu),shell(t)]; F=1.*t*a/n; L=[]
            for nm,tst,v in (('b',lambda x,y,z:y<1e-6,[-1,0,0]),('t',lambda x,y,z:y>a-1e-6,[1,0,0]),('l',lambda x,y,z:x<1e-6,[0,-1,0]),('r',lambda x,y,z:x>a-1e-6,[0,1,0])):
                co=lambda x,y:(x<1e-6 or x>a-1e-6) and (y<1e-6 or y>a-1e-6)
                for q,g,sh in (('i',lambda x,y,z,tst=tst:tst(x,y,z) and not co(x,y),1.),('c',lambda x,y,z,tst=tst:tst(x,y,z) and co(x,y),.5)): c+=[nset(m,nm+q,g),("model.load.create",{"name":nm+q,"type":"force","target":{"set":nm+q},"vector":[x*F*sh for x in v],"distribution":"per_node"})]; L.append(nm+q)
            c+=[nset(m,'edge',lambda x,y,z:min(x,y,a-x,a-y)<1e-6),nset(m,'o',lambda x,y,z:x<1e-6 and y<1e-6),nset(m,'o2',lambda x,y,z:x>a-1e-6 and y<1e-6),bc('edge','edge',[None,None,0]+([None]*3 if hold=='simple' else [0,0,None])),bc('o','o',[0,0,None,None,None,None]),bc('o2','o2',[None,0,None,None,None,None])]
            f=factors(run(buckle(c,['edge','o','o2'],L,4),threads=5)); k_=min(abs(x) for x in f)/s1; print('shear,',hold,k,n,'k %.3f, %+.2f %% of %.2f'%(k_,100*(k_/k0-1),k0),[round(x,2) for x in f],flush=True)
if __name__=='__main__':
    for a in sys.argv[1:]: globals()[a]()
