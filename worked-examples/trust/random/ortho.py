"""Direction-dependent materials (wood, fibres): solids in layers of two such materials. Turned so that X becomes Y, Y becomes Z and Z becomes X, with the constants renamed to fit, everything must turn with them; in other units it must convert. Besides, one material squeezed evenly or warmed evenly strains by its own constants, exactly."""
import sys,random,math; import world as w, kinds; from world import mul,back,Units,I3
from vib import far
CYC=[[0,0,1],[1,0,0],[0,1,0]]                                             # x -> y, y -> z, z -> x
def mat(r):
    while 1:
        E=[r.uniform(500,200000) for _ in range(3)]; n=[r.uniform(0,.45) for _ in range(3)]; G=[r.uniform(200,60000) for _ in range(3)]; a=[r.uniform(-1e-6,6e-5) for _ in range(3)]
        n12,n13,n23=n; n21,n31,n32=n12*E[1]/E[0],n13*E[2]/E[0],n23*E[2]/E[1]
        if 1-n12*n21-n23*n32-n13*n31-2*n21*n32*n13>.05 and n12*n21<.9 and n13*n31<.9 and n23*n32<.9: return E,n,G,a
def cyc(m):
    E,(n12,n13,n23),(G12,G13,G23),a=m; return [E[2],E[0],E[1]],[n13*E[2]/E[0],n23*E[2]/E[1],n12],[G13,G23,G12],[a[2],a[0],a[1]]
def ask(seed,k,U,fine=1,one=False,kind=None):
    """k: how often the axes are renamed"""
    R=I3; 
    for _ in range(k): R=[mul(CYC,[R[i][j] for i in range(3)]) for j in range(3)]; R=[[R[j][i] for j in range(3)] for i in range(3)]
    r=random.Random(seed); kind=kind or r.choice(['tet4','tet10','wedge6','hex8','hex20','pyramid5','hex8+im']); B=kinds.block(seed,R,U,fine,kind=kind,curved=False); rr=random.Random(seed+31); M=[mat(rr),mat(rr)]; raw=M
    for _ in range(k): M=[cyc(m) for m in M]
    c=[x for x in B['c'] if x[0] not in('model.material.create','model.section.create')]; n=B['n']; lay=[[],[]]
    for e,(f,N,C) in enumerate(B['EL']): lay[0 if one or sum(x[2] for x in C)/len(C)<n[2] else 1].append(e+1)
    fo={"formulation":{"incompatible_modes":True}} if kind=='hex8+im' else {}
    for j,(E,nu,G,a) in enumerate(M):
        if lay[j]: c+=[("model.material.create",{"name":"M%d"%j,"elastic":{"type":"engineering_constants","young":[U(v,-1,1,-2) for v in E],"poisson":nu,"shear":[U(v,-1,1,-2) for v in G]},"density":U(2e-9,-3,1),"thermal":{"expansion":[U(v,q=-1) for v in a],"reference_temperature":U.temp(20.)}}),("model.set.create",{"name":"l%d"%j,"elements":lay[j]}),("model.section.create",{"name":"s%d"%j,"set":"l%d"%j,"material":"M%d"%j,"kind":{"type":"solid"},**fo})]
    root=[l for u,l in B['lab'].items() if u[0]==0]; V=lambda v,*d:[U(x,*d) for x in mul(R,v)]; c+=[("model.set.create",{"name":"root","nodes":root}),("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"root"}}),("model.load.create",{"name":"p","type":"pressure","set":"top","magnitude":U(1.,-1,1,-2)}),("model.load.create",{"name":"t","type":"traction","set":"top","vector":V([.3,-.5,.2],-1,1,-2)}),("model.load.create",{"name":"T","type":"temperature","target":{"set":"nodes"},"value":U.temp(75.)})]
    if one:
        A=B['lab'][0,0,0]; c+=[("model.set.create",{"name":"A","nodes":[A]}),("model.boundary_condition.create",{"name":"A","type":"fixed","target":{"set":"A"}}),("model.load.create",{"name":"q","type":"pressure","set":"skin","magnitude":U(1.,-1,1,-2)})]
        for a,(u,d) in enumerate((((2*n[0],0,0),1),((2*n[0],0,0),2),((0,2*n[1],0),2))): c+=[("model.set.create",{"name":"h%d"%a,"nodes":[B['lab'][u]]}),("model.spring.create",{"name":"h%d"%a,"type":"spring","stiffness":U(.1,0,1,-2),"first":{"set":"h%d"%a},"direction":{"vector":mul(R,I3[d])}})]
        st=[('q',['A'],['q']),('T',['A'],['T'])]
    else: st=[('S',['fix'],['p','t']),('T',['fix'],['T'])]
    ask=[]
    for s,b,l in st: c.append(("model.step.create",{"name":s,"procedure":{"type":"static"},"boundary_conditions":b,"loads":l})); ask+=[("solve.static",{"step":s}),("solve.probe",{"step":s,"set":"nodes"})]
    if not one: c.append(("model.step.create",{"name":"F","procedure":{"type":"frequency","modes":5},"boundary_conditions":["fix"]})); ask.append(("solve.frequency",{"step":"F"}))
    q=w.run(c+ask); i=dict(seed=seed,kind=kind,n=n,layers=1 if one or not lay[1] else 2)
    if isinstance(q,str): return i,q,None,None
    q=q[len(c):]; o={}
    for j,(s,_,_) in enumerate(st): N=sorted(q[2*j+1]['nodes'],key=lambda z:z['node']); o[s]=[back(R,[v/U(1,1) for v in z['displacement']]) for z in N]; o[s+' stress']=[[z['von_mises']/U(1,-1,1,-2)] for z in N]; o[s+' sig']=[[v/U(1,-1,1,-2) for v in z['stress']] for z in N]
    if not one: o['f']=[[x['frequency']/U(1,0,0,-1) for x in q[-1]['modes']]]
    return i,None,o,(B,raw[0])
def judge(seed):
    r=random.Random(seed+5); U=Units(r.choice(list(Units.P)[1:]),r.choice(['K','°F','°C'])); i,e,A,_=ask(seed,0,Units()); V=[('X is Y',ask(seed,1,Units())),('X is Z',ask(seed,2,Units())),(U.name+' '+U.deg,ask(seed,0,U))]; bad=[]
    if e: return 'refused',i,e
    for n,(_,e2,X,_) in V:
        if e2: bad.append(n+' refused: '+e2[:200]); continue
        for k in ('S','S stress','T','T stress','f'): d=far(X[k],A[k]); d>1e-6 and bad.append('%s: %s %.1e'%(n,k,d))
    for k in (0,1):
        _,e,O,Z=ask(seed,k,Units(),one=True)
        if e: bad.append('one material: '+e[:200]); continue
        B,(E,(n12,n13,n23),G,a)=Z
        X=B['X']; o=X[B['lab'][0,0,0]-1]; n21,n31,n32=n12*E[1]/E[0],n13*E[2]/E[0],n23*E[2]/E[1]; sq=[-(1-n12-n13)/E[0],-(1/E[1]-n12/E[0]-n23/E[1]),-(1/E[2]-n13/E[0]-n23/E[1])]; 
        for nme,eps in (('q',sq),('T',[v*55. for v in a])):
            want=[[eps[j]*(x[j]-o[j]) for j in range(3)] for x in X]; d=far(O[nme],want); d>(3e-4 if B['kind']!='tet10' else 1e-2) and bad.append('squeezed or warmed evenly (%s, turn %d): %.1e'%(nme,k,d))
    return ('ok' if not bad else 'LOOK'),i,' ; '.join(bad) or 'ok'
if __name__=='__main__': from flat import main; main(judge)
