"""Parts whose largest stress is known, each in several meshes: from a formula, or from the finest second-order mesh"""
import sys,os,math,json,random; H=os.path.dirname(os.path.abspath(__file__))+'/'; WE=H+'../../'; sys.path.insert(0,WE); from fc import run
vm=lambda s:math.sqrt(max(0,.5*((s[0]-s[1])**2+(s[1]-s[2])**2+(s[2]-s[0])**2)+3*(s[3]**2+s[4]**2+s[5]**2)))
U=("model.units",{"system":"mm-t-s-N-MPa"}); IM={"incompatible_modes":True}
def mat(nu=.3,E=2e5): return ("model.material.create",{"name":"M","elastic":{"type":"isotropic","young":E,"poisson":nu}})
def sec(kind,form=None): return ("model.section.create",{"name":"s","set":"all","material":"M","kind":kind,**({"formulation":form} if form else {})})
def end(bc,loads): return [("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":bc,"loads":loads}),("solve.static",{"step":"S","max_factor_entries":1200000000})]
geo=lambda n,*f:("model.set.create",{"name":n,"geometry":[{"body":"P",**({"face":"F1:face:%d"%i} if i is not None else {})} for i in (f or (None,))]})
disp=lambda n,v,t=None:("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":t or n},"values":v+[None]*(6-len(v))})
def solids(mesh,**k):
    """tet4 tet10 hex8 hex8im hex20 from a CAD part"""
    o=2 if mesh in('tet10','hex20') else 1; return (("mesh.tet.generate",{"order":"quadratic" if o==2 else "linear",**k}) if mesh[0]=='t' else ("mesh.hex.generate",{"order":o,**k})),sec({"type":"solid"},IM if mesh=='hex8im' else None)
def ell(r,mesh,n,size):
    h=(math.pi*max(r,3)/2/n); f=[8] if r else [4,6]; m,s=solids(mesh,size=size); c=[U,("geometry.open",{"path":H+'ell%d.step'%r})]
    if r: c.append(("mesh.size.set",{"name":"fil","size":min(h,size),"faces":[{"body":"P","face":"F1:face:8"}],"growth":.4}))
    c+=[m,geo('all'),geo('root',5),geo('tip',7),mat(),s,disp('root',[0,0,0]),("model.load.create",{"name":"F","type":"force","target":{"set":"tip"},"vector":[0,0,-1000.]}),*end(['root'],['F'])]
    return c,(lambda p:p[2]>20 and p[0]<60),None
def shoulder(r,mesh,n,size,load):
    h=math.pi*r/2/n; m,s=solids(mesh,size=size); c=[U,("geometry.open",{"path":H+'shoulder%d.step'%r}),("mesh.size.set",{"name":"fil","size":min(h,size),"faces":[{"body":"P","face":"F1:face:0"}],"growth":.4}),m,geo('all'),geo('root',5),geo('tip',2),mat(),s,disp('root',[0,0,0]),("model.reference_point.create",{"name":"Q","xyz":[0,0,0]}),("model.coupling.create",{"name":"q","reference_point":"Q","set":"tip","kind":"distributing"}),("model.load.create",{"name":"F","type":"moment","target":{"reference_point":"Q"},"vector":[0,1e5,0] if load=='bend' else [1e5,0,0]}),*end(['root'],['F'])]
    return c,(lambda p:60<p[0]<90),None
def tee(mesh,n,size):
    h=math.pi*4/2/n; m,s=solids(mesh,size=size); c=[U,("geometry.open",{"path":H+'tee.step'}),("mesh.size.set",{"name":"fil","size":min(h,size),"faces":[{"body":"P","face":"F1:face:%d"%i} for i in (10,11)],"growth":.4}),m,geo('all'),geo('root',0,1),geo('tip',6),mat(),s,disp('root',[0,0,0]),("model.load.create",{"name":"F","type":"force","target":{"set":"tip"},"vector":[1000.,0,0]}),*end(['root'],['F'])]
    return c,(lambda p:abs(p[0])<30),None
def hole(mesh,n):
    R,W,S=10.,50.,60.; x=1-R/W; K=(2+.284*x-.6*x*x+1.32*x**3)/x; g=lambda *l:[{"body":"P","face":f} for f in l]; o=2 if mesh in('tet10','hex20') else 1; D=WE+'trust/notch/plate.solidcraft'
    m,s=solids(mesh,size=12); c=[U,("geometry.open",{"path":D}),("mesh.size.set",{"name":"Hole","size":math.pi*R/2/n,"faces":g(*HOLE),"growth":.3}),m,geo('all'),*[("model.set.create",{"name":a,"geometry":g(b)}) for a,b in (('x0','F1:-x'),('y0','F1:-y'),('x1','F1:+x'),('z0','F1:-z'),('z1','F1:+z'))],mat(),s,*[("model.boundary_condition.create",{"name":a,"type":"symmetry","target":{"set":a},"plane":p}) for a,p in (('x0','x'),('y0','y'),('z0','z'),('z1','z'))],("model.load.create",{"name":"F","type":"traction","set":"x1","vector":[S,0,0]}),*end(['x0','y0','z0','z1'],['F'])]
    return c,None,K*S*math.sqrt(1-.3+.09)
HOLE=['F2']
def cavity(mesh,n):
    f=lambda k:"F1:face:%d"%k; S=100.; nu=.3; k=(27-15*nu)/(2*(7-5*nu)); th=-0.; m,s=solids(mesh,size=12); c=[U,("geometry.open",{"path":WE+'trust/proof/cavity.step'}),("geometry.bodies",{})]; b=run(c)[-1][0]['name']; c=c[:2]; g=lambda n,i:("model.set.create",{"name":n,"geometry":[{"body":b,**({"face":f(i)} if i is not None else {})}]})
    c+=[("mesh.size.set",{"name":"h","size":math.pi*3/n,"faces":[{"body":b,"face":f(6)}],"growth":.25}),m,g('all',None),g('x0',3),g('y0',4),g('z0',5),g('z1',1),mat(),s,*[("model.boundary_condition.create",{"name":a,"type":"symmetry","target":{"set":a},"plane":a[0]}) for a in ('x0','y0','z0')],("model.load.create",{"name":"F","type":"traction","set":"z1","vector":[0,0,S]}),*end(['x0','y0','z0'],['F'])]
    return c,None,None
def nodes2(P,nu_,nv,kind,z=None):
    """a mapped patch P(u,v) in quad4 tri3 quad8 tri6"""
    q=kind in('quad8','tri6'); lab={}; c=[]; X=[]
    def nd(i,j):
        if (i,j) not in lab: lab[i,j]=len(lab)+1; p=P(i/2/nu_,j/2/nv); p=list(p)+[0.]*(3-len(p)); X.append(p); c.append(("mesh.node.add",{"label":lab[i,j],"xyz":p}))
        return lab[i,j]
    el=[]
    for i in range(nu_):
        for j in range(nv):
            C=[(2*i,2*j),(2*i+2,2*j),(2*i+2,2*j+2),(2*i,2*j+2)]; T=[C] if kind[0]=='q' else [[C[0],C[1],C[2]],[C[0],C[2],C[3]]] if (i+j)%2 else [[C[0],C[1],C[3]],[C[1],C[2],C[3]]]
            for t in T: N=[nd(*p) for p in t]; N+=[nd((t[k][0]+t[(k+1)%len(t)][0])//2,(t[k][1]+t[(k+1)%len(t)][1])//2) for k in range(len(t))] if q else []; el.append(N); c.append(("mesh.element.add",{"label":len(el),"kind":kind,"nodes":N}))
    c.append(("model.set.create",{"name":"all","elements":list(range(1,len(el)+1))})); at=lambda f:[l for (i,j),l in lab.items() if f(i/2/nu_,j/2/nv)]; return c,at,lab,X
def plate2(kind,n,what,form=None):
    """a quarter plate 100 wide and 200 long with a hole of 20, flat or as a shell"""
    a,bx,by=10.,100.,50.
    def P(u,v): u=1-u; t=u*math.pi/2; o=(bx,by*2*u) if u<=.5 else (bx*(2-2*u),by); w=(math.exp(2.3*v)-1)/(math.exp(2.3)-1); return (a*math.cos(t)*(1-w)+w*o[0],a*math.sin(t)*(1-w)+w*o[1])
    c,at,lab,X=nodes2(P,n,max(2,round(n*1.5)),kind); S=60.; shell=what!='plane'; c=[U]+c; ns=lambda n_,f:("model.set.create",{"name":n_,"nodes":at(f)}); c+=[ns('y0',lambda u,v:u==1),ns('x0',lambda u,v:u==0)]; ends=[l for l in lab.values() if abs(X[l-1][0]-bx)<1e-6]; ends.sort(key=lambda l:X[l-1][1]); q=kind in('quad8','tri6'); t=2. if shell else 1.
    c+=[mat(),sec({"type":"shell","thickness":t} if shell else {"type":"plane_stress","thickness":t},form)]; W={}
    for i in range(0,len(ends)-1,2 if q else 1):
        e=ends[i:i+3] if q else ends[i:i+2]; L=X[e[-1]-1][1]-X[e[0]-1][1]
        for l,w in zip(e,(1/6,2/3,1/6) if q else (.5,.5)): W[l]=W.get(l,0)+w*L
    ld=[]
    for l,w in W.items(): c+=[("model.set.create",{"name":"e%d"%l,"nodes":[l]}),("model.load.create",{"name":"e%d"%l,"type":"moment" if what=='bend' else "force","target":{"set":"e%d"%l},"vector":[0,w*S*t*t/6,0] if what=='bend' else [w*S*t,0,0]})]; ld.append("e%d"%l)
    if shell: c+=[disp('y0',[None,0,None,0,None,0]),disp('x0',[0,None,None,None,0,0]),("model.set.create",{"name":"one","nodes":[lab[2*n,0]]}),disp('one',[None,None,0])]; b=['y0','x0','one']
    else: c+=[disp('y0',[None,0]),disp('x0',[0,None])]; b=['y0','x0']
    x=1-.2; K=(2+.284*x-.6*x*x+1.32*x**3)/x; return c+end(b,ld),(lambda p:math.hypot(p[0],p[1])<40),K*S if what!='bend' else None
def tank(kind,h):
    R,t,L,p=1000.,10.,1000.,.1; nz=max(2,round(L/h)); na=max(1,round(R*.2/h/1.) ); P=lambda u,v:(R*math.cos(.2*u),R*math.sin(.2*u),L*v); c,at,lab,X=nodes2(P,na,nz,kind); ns=lambda n_,f:("model.set.create",{"name":n_,"nodes":at(f)}); ne=sum(x[0]=='mesh.element.add' for x in c)
    c=[U]+c+[ns('foot',lambda u,v:v==0),ns('a',lambda u,v:u==0),ns('b',lambda u,v:u==1),mat(),sec({"type":"shell","thickness":t}),("model.set.create",{"name":"in","faces":[{"element":i+1,"face":1} for i in range(ne)]}),disp('foot',[0]*6),("model.boundary_condition.create",{"name":"a","type":"symmetry","target":{"set":"a"},"plane":{"normal":[0,1,0]}}),("model.boundary_condition.create",{"name":"b","type":"symmetry","target":{"set":"b"},"plane":{"normal":[-math.sin(.2),math.cos(.2),0]}}),("model.load.create",{"name":"F","type":"pressure","set":"in","magnitude":p}),*end(['foot','a','b'],['F'])]
    nu=.3; be=(3*(1-nu*nu)/R/R/t/t)**.25; D=2e5*t**3/12/(1-nu*nu); M=2*be*be*D*p*R*R/2e5/t; return c,None,max(6*M/t/t*math.sqrt(1-nu+nu*nu),0)
def square(kind,n):
    a,t,p=200.,2.,.01; c,at,lab,X=nodes2(lambda u,v:(a/2*u,a/2*v),n,n,kind); ne=sum(x[0]=='mesh.element.add' for x in c); ns=lambda n_,f:("model.set.create",{"name":n_,"nodes":at(f)})
    c=[U]+c+[ns('x0',lambda u,v:u==0),ns('y0',lambda u,v:v==0),ns('rim',lambda u,v:u==1 or v==1),mat(),sec({"type":"shell","thickness":t}),("model.set.create",{"name":"in","faces":[{"element":i+1,"face":1} for i in range(ne)]}),disp('rim',[0]*6),disp('x0',[0,None,None,None,0,0]),disp('y0',[None,0,None,0,None,0]),("model.load.create",{"name":"F","type":"pressure","set":"in","magnitude":p}),*end(['rim','x0','y0'],['F'])]
    return c,None,.3078*p*a*a/t/t*math.sqrt(.79)
def ring(kind,n,form=None):
    a,b,p=50.,100.,100.; c,at,lab,X=nodes2(lambda u,v:(a+(b-a)*u,20*v),n,max(1,round(n*.4)),kind); ns=lambda n_,f:("model.set.create",{"name":n_,"nodes":at(f)}); nv=max(1,round(n*.4)); 
    ids=sorted((X[l-1][1],l) for l in at(lambda u,v:u==0)); q=kind in('quad8','tri6'); W={}
    for i in range(0,len(ids)-1,2 if q else 1):
        e=ids[i:i+3] if q else ids[i:i+2]; L=e[-1][0]-e[0][0]
        for (_,l),w in zip(e,(1/6,2/3,1/6) if q else (.5,.5)): W[l]=W.get(l,0)+w*L
    c=[U]+c+[ns('z',lambda u,v:v in(0,1)),mat(),sec({"type":"axisymmetric"},form),disp('z',[None,0])]; ld=[]
    for l,w in W.items(): c+=[("model.set.create",{"name":"e%d"%l,"nodes":[l]}),("model.load.create",{"name":"e%d"%l,"type":"force","target":{"set":"e%d"%l},"vector":[w*p*2*math.pi*a,0,0]})]; ld.append("e%d"%l)
    sr,st=-p,p*(a*a+b*b)/(b*b-a*a); sz=.3*(sr+st); return c+end(['z'],ld),None,vm([sr,sz,st,0,0,0])
def beam(kind,nx,nz,nu=0.,what='bend'):
    form=IM if kind=='hex8im' else None; k=kind[:4] if form else kind; C=[[0,0,0],[100,0,0],[100,10,0],[0,10,0],[0,0,10],[100,0,10],[100,10,10],[0,10,10]]
    b=lambda n,f=None:("model.set.create",{"name":n,"geometry":[{"body":"B",**({"face":f} if f else {})}]})
    c=[U,("mesh.block",{"body":"B","kind":k,"corners":C,"divisions":[nx,max(1,nz),nz],"faces":{"6":"root","4":"tip"}}),b('all'),b('root','root'),b('tip','tip'),mat(nu),sec({"type":"solid"},form),disp('root',[0,0,0]),("model.load.create",{"name":"F","type":"traction","set":"tip","vector":[0,0,1.] if what=='bend' else [60.,0,0]}),*end(['root'],['F'])]
    return c,None,60. if nu==0 else None
def shellbeam(kind,nx,nz,prof):
    """cantilevers of plates: a strip standing on edge, an angle, a tee, pushed down at the end"""
    L=400.; H=40.; B=40.; t=3.; par={'strip':[[(0,0),(0,H)]],'angle':[[(0,0),(0,H)],[(0,0),(B,0)]],'tee':[[(0,0),(0,H)],[(0,H),(B/2,H)],[(0,H),(-B/2,H)]],'box':[[(0,0),(0,H)],[(0,H),(B,H)],[(B,H),(B,0)],[(B,0),(0,0)]]}[prof]
    N={}; c=[U]; el=0
    def nd(p):
        p=tuple(round(x,5) for x in p)
        if p not in N: N[p]=len(N)+1; c.append(("mesh.node.add",{"label":N[p],"xyz":list(p)}))
        return N[p]
    for (y0,z0),(y1,z1) in par:
        for i in range(nx):
            for j in range(nz):
                P=lambda a,b:nd((L*a/nx,y0+(y1-y0)*b/nz,z0+(z1-z0)*b/nz)); q=[P(i,j),P(i+1,j),P(i+1,j+1),P(i,j+1)]
                for e in ([q] if kind=='quad4' else [[q[0],q[1],q[2]],[q[0],q[2],q[3]]]): el+=1; c.append(("mesh.element.add",{"label":el,"kind":kind,"nodes":e}))
    c+=[("model.set.create",{"name":"all","elements":list(range(1,el+1))}),("model.set.create",{"name":"root","nodes":[l for p,l in N.items() if p[0]==0]}),("model.set.create",{"name":"tip","nodes":[l for p,l in N.items() if p[0]==L]}),mat(0.),sec({"type":"shell","thickness":t}),disp('root',[0]*6),("model.load.create",{"name":"F","type":"force","target":{"set":"tip"},"vector":[0,0,-200.]}),*end(['root'],['F'])]
    return c,(lambda p:p[0]<200),None
def point(mesh,size):
    """a block pushed at one node: never settles"""
    c,_,_=beam('hex8' if mesh=='hex8' else mesh,max(2,round(100/size)),max(1,round(10/size)),.3); c=[x for x in c if x[1].get('name')!='F' and x[0] not in('model.step.create','solve.static')]; n=max(1,round(10/size)); return c+[("model.set.create",{"name":"pt","geometry":[{"body":"B","face":"tip"}]})],None,None
def cases():
    K=[]; A=lambda fam,f,*a,**k: K.append((fam,f,a,k))
    for m in ('tet4','tet10','hex8','hex8im','hex20'):
        for n in (1,2,4,8): A('hole',"hole",m,n)
        for n,s in ((1,15),(2,10),(4,8),(8,6)): A('ell6',"ell",6,m,n,s); A('ell2',"ell",2,m,n,s)
        for s in (15,10,6,4): A('ell0 sharp',"ell",0,m,1,s)
        for n,s in ((1,8),(2,6),(4,5)): A('tee',"tee",m,n,s)
        for nx,nz in ((5,1),(10,1),(10,2),(20,2),(20,4)): A('beam',"beam",m,nx,nz); A('pull',"beam",m,nx,nz,0.,'pull')
    for m in ('tet4','tet10'):
        for n,s in ((1,15),(2,12),(4,10),(6,8)):
            for l in ('bend','twist'): A('shoulder4 '+l,"shoulder",4,m,n,s,l)
        for n in (2,4,8): A('cavity',"cavity",m,n)
    for k in ('quad4','tri3','quad8','tri6'):
        for n in (2,4,8,16): A('hole flat',"plate2",k,n,'plane'); 
        for n in (1,2,4,8): A('ring',"ring",k,n)
    for n in (2,4,8,16): A('hole flat',"plate2",'quad4',n,'plane',IM)
    for k in ('quad4','tri3'):
        for n in (2,4,8,16,24): A('hole shell',"plate2",k,n,'pull'); A('hole shell bent',"plate2",k,n,'bend')
        for h in (200,100,50,25,12.5,8): A('tank foot',"tank",k,h)
        for n in (3,6,12,24): A('clamped plate',"square",k,n)
        for pr in ('strip','angle','tee','box'):
            for nx,nz in ((4,1),(10,1),(10,2),(20,2),(40,4),(80,8)): A("shell "+pr,"shellbeam",k,nx,nz,pr)
    return K
