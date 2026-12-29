import sys,math; sys.path.insert(0,'..'); from fc import *
IN=.0254
W={'W30x99':(29.1,3990),'W30x108':(31.7,4470),'W24x131':(38.5,4020),'W27x84':(24.8,2850),'W24x62':(18.2,1550),'W21x50':(14.7,984),'W24x335':(98.4,11900),'W24x229':(67.2,7650),'W24x192':(56.3,6260),'W24x117':(34.4,3540),'W24x84':(24.7,2370)}
def prop(n):
    if n in W: a,i=W[n]
    else: t=float(n[3:]); b=15-2*t; a=225-b*b; i=(15**4-b**4)/12
    return a*IN**2,i*IN**4
Y=[0,3.65,7.30,12.79]+[12.79+3.96*k for k in range(1,20)]   # B-1, B-2, 1st ... 20th, roof
name=['B1','B2']+['L%d'%k for k in range(1,21)]+['roof']
lev={n:i for i,n in enumerate(name)}
def beam(l):
    if l=='roof': return 'W21x50'
    if l=='B2': return 'W30x99'
    k=int(l[1:]); return 'W30x99' if k<=5 else 'W30x108' if k<=11 else 'W30x99' if k<=17 else 'W27x84' if k<=19 else 'W24x62'
SPL=[Y[lev['L%d'%k]]+1.83 for k in (2,5,8,11,14,17,19)]
CI=['W24x335','W24x335','W24x229','W24x229','W24x192','W24x131','W24x117','W24x84']; CO=['box2.0','box1.25','box1.0','box1.0','box1.0','box0.75','box0.75','box0.5']
def model(ne=1,kscale=1.,theory='euler_bernoulli',modes=12,mass=True):
    c=[("model.units",{"system":"m-kg-s-N-Pa"})]; N={};El=[]
    def node(x,y):
        k=(round(x,6),round(y,6))
        if k not in N: N[k]=len(N)+1; c.append(("mesh.node.add",{"label":N[k],"xyz":[x,y,0]}))
        return N[k]
    secs={}
    def mem(p,q,key,n=ne):
        P=[node(p[0]+(q[0]-p[0])*i/n,p[1]+(q[1]-p[1])*i/n) for i in range(n+1)]
        for a,b in zip(P,P[1:]): El.append((a,b)); c.append(("mesh.element.add",{"label":len(El),"kind":"beam2","nodes":[a,b]})); secs.setdefault(key,[]).append(len(El))
    ys=sorted(Y+SPL)
    for i in range(6):
        for a,b in zip(ys,ys[1:]):
            s=sum(1 for z in SPL if z<=a+1e-9); mem((6.1*i,a),(6.1*i,b),((CO if i in(0,5) else CI)[s],0.))
    extra={'L1':2.54e5,'L2':2.70e5,'roof':2.79e5}
    for l in name[1:]:
        m=0 if l=='B2' else extra.get(l,2.63e5)
        if l=='B2': # simply connected: a strut without bending stiffness, its floors move with the columns
            continue
        for i in range(5): mem((6.1*i,Y[lev[l]]),(6.1*i+6.1,Y[lev[l]]),(beam(l),m))
    E=2.0e11*kscale
    for j,((s,m),els) in enumerate(secs.items()):
        A,I=prop(s); rho=7850+(m/(A*30.48) if mass else 0)
        c+=[("model.material.create",{"name":"m%d"%j,"elastic":{"type":"isotropic","young":E,"poisson":.3},"density":rho}),("model.set.create",{"name":"s%d"%j,"elements":els}),
            ("model.section.create",{"name":"s%d"%j,"set":"s%d"%j,"material":"m%d"%j,"kind":{"type":"beam","profile":{"type":"general","area":A,"iy":I,"iz":I/10,"torsion":I/50,"shear_y":A*.4,"shear_z":A*.4},"orientation":[0,0,1]},"formulation":{"beam_theory":theory}})]
    allb=[N[k] for k in N]; c.append(("model.set.create",{"name":"all","nodes":allb})); bc=["plane","base","side"]
    c.append(("model.boundary_condition.create",{"name":"plane","type":"displacement","target":{"set":"all"},"values":[None,None,0,0,0,None]}))
    c.append(("model.set.create",{"name":"base","nodes":[N[(round(6.1*i,6),0.)] for i in range(6)]})); c.append(("model.boundary_condition.create",{"name":"base","type":"displacement","target":{"set":"base"},"values":[0,0,None,None,None,None]}))
    L=lambda l:[n for (x,y),n in N.items() if abs(y-Y[lev[l]])<1e-6]
    for l in name[1:]:
        c+=[("model.set.create",{"name":l,"nodes":L(l)}),("model.reference_point.create",{"name":"R"+l,"xyz":[15.25,Y[lev[l]],0]}),("model.coupling.create",{"name":"c"+l,"reference_point":"R"+l,"set":l,"kind":"kinematic","dofs":[1]})]
        fix=[0 if l=='L1' else None,0,0,0,0,0]; c.append(("model.boundary_condition.create",{"name":"b"+l,"type":"displacement","target":{"reference_point":"R"+l},"values":fix})); bc.append("b"+l)
    bc.remove("side"); c.append(("model.step.create",{"name":"F","procedure":{"type":"frequency","modes":modes},"boundary_conditions":bc,"loads":[]})); c.append(("solve.frequency",{"step":"F"}))
    return c,N
if __name__=="__main__":
    PAP=[.26,.75,1.30,1.83,2.40,2.80,3.00,3.21,3.63,4.31]
    for kw in ({},{'ne':3},{'theory':'timoshenko'}):
        c,N=model(**kw); r=run(c)[-1]
        f=[m['frequency'] for m in r['modes']]; print(kw,[round(x,3) for x in f]); print('  paper',PAP); print('  diff %',[round(100*(a/b-1),1) for a,b in zip(f,PAP)],r.get('warnings'))
