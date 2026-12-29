from p import *
a=4*d; hs,ts=100.,10.; A=hs*ts; I=ts*hs**3/12; J=hs*ts**3/3*(1-.63*ts/hs); G=E/2.6
g=E*I/d/D; al=A/d/t; gj=G*J/d/D
sig0=1.
def buckle(c,name,modes=3):
    c+=[("model.step.create",{"name":"B","procedure":{"type":"buckle","modes":modes},"boundary_conditions":[x[1]["name"] for x in c if x[0]=="model.boundary_condition.create"],"loads":[x[1]["name"] for x in c if x[0]=="model.load.create"]}),("solve.buckle",{"step":"B"})]
    r=run(c,name+'.json')[-1]; return r
def report(name,r,n):
    m=r['modes']; ev=[x.get('eigenvalue',x.get('load_factor')) for x in m]; k=[v*sig0*d*d*t/math.pi**2/D for v in ev]; print(name,n,'nodes; sigma_cr',round(ev[0]*sig0,2),'k',[round(x,4) for x in k]); return k[0]
def shell(h=25.,kind='beam',gjf=1.,hsw=8):
    m=Mesh(); nx,ny=round(a/h),2*round(d/h); X=[a*i/nx for i in range(nx+1)]; Y=[b*j/ny for j in range(ny+1)]
    m.grid([[(x,y,0) for y in Y] for x in X],'pl')
    if kind=='shell': m.grid([[(x,d,z) for z in [-hs/2+hs*q/hsw for q in range(hsw+1)]] for x in X],'st')
    m.write(kind+'.inp'); c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":os.path.abspath(kind+'.inp')}),("model.material.create",{"name":"St","elastic":{"type":"isotropic","young":E,"poisson":NU}})]
    for q,th in (('pl',t),('st',ts)):
        if q in m.sets: c+=[("model.set.create",{"name":"e"+q,"elements":m.sets[q]}),("model.section.create",{"name":q,"set":"e"+q,"material":"St","kind":{"type":"shell","thickness":th}})]
    S=lambda name,f:c.append(("model.set.create",{"name":name,"nodes":[i+1 for i,p in enumerate(m.xyz) if f(p)]}))
    if kind=='beam':
        c+=[("mesh.element.add",{"label":m.n+1+i,"kind":"beam2","nodes":[m.node((X[i],d,0)),m.node((X[i+1],d,0))]}) for i in range(nx)]
        c+=[("model.set.create",{"name":"bm","elements":list(range(m.n+1,m.n+1+nx))}),("model.section.create",{"name":"bm","set":"bm","material":"St","kind":{"type":"beam","profile":{"type":"general","area":A,"iy":I,"iz":hs*ts**3/12,"torsion":J*gjf,"shear_y":A*5/6,"shear_z":A*5/6},"orientation":[0,1,0]}})]
    e=1e-6; S('edge',lambda p:min(p[0],a-p[0],p[1],b-p[1])<e and (abs(p[2])<e)); 
    if kind=='shell': S('stend',lambda p:min(p[0],a-p[0])<e and abs(p[1]-d)<e)
    S('px',lambda p:abs(p[0]-a/2)<e and abs(p[1]-d)<e and abs(p[2])<e); S('py',lambda p:min(p[0],a-p[0])<e and abs(p[1]-d)<e and abs(p[2])<e)
    dis=lambda n,v:c.append(("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":n},"values":v}))
    dis('edge',[None,None,0,None,None,None]); dis('px',[0]+[None]*5); dis('py',[None,0]+[None]*4)
    # uniform stress: nodal end forces by tributary width
    f={}
    for i,p in enumerate(m.xyz):
        s=1 if p[0]<e else -1 if p[0]>a-e else 0
        if not s: continue
        w=0.
        if abs(p[2])<e: w+=t*(b/ny)*(.5 if min(p[1],b-p[1])<e else 1)
        if abs(p[1]-d)<e:
            if kind=='shell': w+=ts*hs/hsw*(.5 if abs(abs(p[2])-hs/2)<e else 1)
            elif kind=='beam': w+=A
        f.setdefault((s,round(w,6)),[]).append(i+1)
    for q,((s,w),ns) in enumerate(f.items()): c+=[("model.set.create",{"name":"f%d"%q,"nodes":ns}),("model.load.create",{"name":"f%d"%q,"type":"force","distribution":"per_node","target":{"set":"f%d"%q},"vector":[s*w*sig0,0,0]})]
    return report('shell plate + %s stiffener (torsion x%g) h=%g'%(kind,gjf,h),buckle(c,kind),len(m.xyz))
def solid(h=50.,nt=2):
    m=Mesh(); nx=round(a/h); X=[i/nx for i in range(nx+1)]; ny=round((d-ts/2)/h)
    B=lambda y0,y1,z0,z1:(lambda u,v,w:(u*a,y0+v*(y1-y0),z0+w*(z1-z0))); y1,y2=d-ts/2,d+ts/2; out=[]
    for y,yy,z,zz,n1,n2 in ((0,y1,-t/2,t/2,ny,nt),(y1,y2,-t/2,t/2,1,nt),(y2,b,-t/2,t/2,ny,nt),(y1,y2,t/2,hs/2,1,3),(y1,y2,-hs/2,-t/2,1,3)): out+=m.hexes(B(y,yy,z,zz),X,n1,n2,'all_')
    m.write('solid.inp'); c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":os.path.abspath('solid.inp')}),("model.material.create",{"name":"St","elastic":{"type":"isotropic","young":E,"poisson":NU}}),("model.set.create",{"name":"a","elements":m.sets['all_']}),("model.section.create",{"name":"a","set":"a","material":"St","kind":{"type":"solid"}})]
    e=1e-6; S=lambda name,f:c.append(("model.set.create",{"name":name,"nodes":[i+1 for i,p in enumerate(m.xyz) if f(p)]}))
    S('edge',lambda p:min(p[0],a-p[0],p[1],b-p[1])<e and abs(p[2])<e); S('px',lambda p:abs(p[0]-a/2)<e and abs(p[1]-y1)<e and abs(p[2])<e); S('py',lambda p:min(p[0],a-p[0])<e and abs(p[1]-y1)<e and abs(p[2])<e)
    dis=lambda n,v:c.append(("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":n},"values":v+[None]*3}))
    dis('edge',[None,None,0]); dis('px',[0,None,None]); dis('py',[None,0,None])
    # hexes u=x: face at u=0 is Abaqus S6 (4158), u=1 is S4 (2376)
    c+=[("model.set.create",{"name":"ends","faces":[{"element":el,"face":6 if i==0 else 4} for (i,j,k),el in out if i in(0,nx-1)]}),("model.load.create",{"name":"p","type":"pressure","set":"ends","magnitude":sig0})]
    return report('solid h=%g'%h,buckle(c,'solid'),len(m.xyz))
if __name__=="__main__":
    print('gamma',g,'A/dt',al,'GJ/dD',gj); th=ritz(a,g,al); print('NACA theory k',th,'sigma_cr',th[0]*math.pi**2*D/d**2/t,'; with torsion',ritz(a,g,al,GJ=gj))
    shell(50.,"shell")
    shell(25.,'shell'); shell(12.5,'shell',hsw=16); solid(50.); solid(33.3333)
