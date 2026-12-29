import sys,math; sys.path.insert(0,'..'); from fc import *
R,r,T,t,P=4.95,2.475,.1,.05,50.
GD=[0,.125,.25,.375,.5,.625,1,1.5,2]
def dist(n1): # distances from the junction along the gauge lines, the gauges on nodes
    D=[0.]
    for a,b in zip(GD,GD[1:]):
        k=max(1,round((b-a)/.125*n1)) if b<=.625 else max(1,round((b-a)/.25*max(1,n1/2)))
        D+=[a+(b-a)*(i+1)/k for i in range(k)]
    return D
def mesh(nphi=72,n1=3):
    m=Mesh(tol=1e-5); wrap=lambda x,s:(x,R*math.cos(s/R),R*math.sin(s/R))
    J=lambda f:(r*math.cos(f),R*math.asin(r*math.sin(f)/R))
    def nrm(f):
        e=1e-5; a,b=J(f-e),J(f+e); tx,ts=b[0]-a[0],b[1]-a[1]; l=math.hypot(tx,ts); return (ts/l,-tx/l)
    D=dist(n1); XB=12.; SB=math.pi*R; F=[2*math.pi*i/nphi for i in range(nphi+1)]
    # box corners at multiples of the angle step: sides by angle, corner at 45 deg
    def box(f):
        k=f/(math.pi/4); s=[(1,k),(3-0-k+0,1)] # placeholder
        f8=k%8
        if f8<=1: return (XB,SB*f8)
        if f8<=3: return (XB*(2-f8),SB)
        if f8<=5: return (-XB,SB*(4-f8))
        if f8<=7: return (XB*(f8-6),-SB)
        return (XB,SB*(f8-8))
    out=graded(0,1,.03,.12)[1:]
    ring=[]
    for f in F:
        a,n=J(f),nrm(f); line=[(a[0]+n[0]*d,a[1]+n[1]*d) for d in D]; e=line[-1]; b=box(f)
        line+=[(e[0]+(b[0]-e[0])*w,e[1]+(b[1]-e[1])*w) for w in out]; ring.append([wrap(*p) for p in line])
    m.grid(ring,'cyl')
    sx=lambda f:box(f)
    ss=[box(f)[1] for f in F if abs(box(f)[0]-XB)<1e-9]; ss=sorted(set(round(x,9) for x in ss))
    for sg in (1,-1): m.grid([[wrap(sg*(XB+7.5*i/10),s) for s in ss] for i in range(11)],'cyl')
    yj=lambda f:math.sqrt(R*R-(r*math.sin(f))**2); top=19.5; up=graded(0,1,.03,.08)[1:]
    m.grid([[(r*math.cos(f),yj(f)+d,r*math.sin(f)) for d in D]+[(r*math.cos(f),yj(f)+D[-1]+(top-yj(f)-D[-1])*w,r*math.sin(f)) for w in up] for f in F],'noz')
    return m,J,nrm,yj
LO={"p":None,"MZN":2400.,"MXN":600.,"FYN":300.,"FXN":200.,"FZN":100.,"MYN":2000.,"MZC":20000.,"MXC":20000.,"MYC":20000.,"FXC":5000.,"FYC":2000.,"FZC":1200.}
def orient(m):
    for (k,part),els in m.el.items():
        for l,n in els:
            a,b,d=[m.xyz[i-1] for i in (n[0],n[1],n[-1])]; u=[b[i]-a[i] for i in range(3)]; v=[d[i]-a[i] for i in range(3)]; N=(u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]); rad=(0,a[1],a[2]) if part=='cyl' else (a[0],0,a[2])
            if sum(x*y for x,y in zip(N,rad))<0: n.reverse()
def solve(cases,nphi=72,n1=3,ang=(0,30,60,90,120,150,180,210,240,270,300,330)):
    m,J,nrm,yj=mesh(nphi,n1); orient(m); m._n0=len(m.xyz); m.write('v.inp'); c=[("deck.read",{"format":"abaqus","units":"in-lbf-s-psi","path":os.path.abspath('v.inp')}),("model.units",{"system":"in-lbf-s-psi"}),("model.material.create",{"name":"St","elastic":{"type":"isotropic","young":30e6,"poisson":.3}})]
    for q,th in (('cyl',T),('noz',t)): c+=[("model.set.create",{"name":"e"+q,"elements":m.sets[q],"faces":[{"element":e,"face":1} for e in m.sets[q]]}),("model.section.create",{"name":q,"set":"e"+q,"material":"St","kind":{"type":"shell","thickness":th}})]
    S=lambda name,f:c.append(("model.set.create",{"name":name,"nodes":[i+1 for i,p in enumerate(m.xyz) if f(p)]})); e=1e-6
    S('fix',lambda p:abs(p[0]+19.5)<e); S('cend',lambda p:abs(p[0]-19.5)<e); S('nend',lambda p:abs(p[1]-19.5)<e)
    c.append(("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"fix"}}))
    for q,xyz in (('cend',[21.,0,0]),('nend',[0,21.,0])): c+=[("model.reference_point.create",{"name":"RP"+q,"xyz":xyz}),("model.coupling.create",{"name":q,"reference_point":"RP"+q,"set":q,"kind":"kinematic"})]
    # orientation: is face 1 (normal side) outward?
    el={l:n for els in m.el.values() for l,n in els}; prt={l:part for (k,part),els in m.el.items() for l,n in els}
    def outward(l):
        n=el[l]; a,b,d=[m.xyz[i-1] for i in (n[0],n[1],n[-1])]; u=[b[i]-a[i] for i in range(3)]; v=[d[i]-a[i] for i in range(3)]; N=(u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]); rad=(0,a[1],a[2]) if prt[l]=='cyl' else (a[0],0,a[2]); return sum(x*y for x,y in zip(N,rad))>0
    osgn={'cyl':True,'noz':True}
    want={}
    for a in ang:
        f=math.radians(a); j,n=J(f),nrm(f)
        for d in GD:
            x,s=j[0]+n[0]*d,j[1]+n[1]*d; want['cyl',a,d]=m.node((x,R*math.cos(s/R),R*math.sin(s/R))),(n,s)
            want['noz',a,d]=m.node((r*math.cos(f),yj(f)+d,r*math.sin(f))),(f,)
    if len(m.xyz)!=c_count(m): raise SystemExit('a gauge is not on a node')
    near={}
    for l,n in el.items():
        for i in n: near.setdefault(i,[]).append(l)
    pe=sorted({l for i,_ in want.values() for l in near[i]}); res={}
    c+=[("model.load.create",{"name":"p"+q,"type":"pressure","set":"e"+q,"magnitude":(-1 if 0 else 1)*P*k*(-1 if osgn[q] else 1)}) for q,k in (('cyl',4.9/4.95),('noz',2.45/2.475))]
    c+=[("model.load.create",{"name":"capc","type":"force","target":{"reference_point":"RPcend"},"vector":[P*math.pi*4.9**2,0,0]}),("model.load.create",{"name":"capn","type":"force","target":{"reference_point":"RPnend"},"vector":[0,P*math.pi*2.45**2,0]})]
    pos=[]
    for q in cases:
        if q=='p': ls=["pcyl","pnoz","capc","capn"]
        else:
            v=[0,0,0]; v['XYZ'.index(q[1])]=LO[q]; ls=[q]; c.append(("model.load.create",{"name":q,"type":"force" if q[0]=='F' else "moment","target":{"reference_point":"RPnend" if q[2]=='N' else "RPcend"},"vector":v}))
        c+=[("model.step.create",{"name":"S"+q,"procedure":{"type":"static"},"boundary_conditions":["fix"],"loads":ls}),("solve.static",{"step":"S"+q}),("solve.probe",{"step":"S"+q,"nodes":[1],"elements":pe})]; pos.append(q)
    rs=run(c,'v.json'); n0=len(c)
    out={}; pr=[x for x,(cc,_) in zip(rs,c) if cc=='solve.probe']; so=[x for x,(cc,_) in zip(rs,c) if cc=='solve.static']
    for q,x,s in zip(pos,pr,so):
        E={z['element']:z for z in x['elements']}
        for (part,a,d),(i,geo) in want.items():
            for side in 'OI':
                sel='top' if (side=='O')==osgn[part] else 'bottom'; acc=[0]*6; cnt=0
                for l in near[i]:
                    if prt[l]!=part: continue
                    z=E[l][sel][el[l].index(i)]; acc=[u+w for u,w in zip(acc,z)]; cnt+=1
                g=[v/cnt for v in acc]; Smat=[[g[0],g[3],g[4]],[g[3],g[1],g[5]],[g[4],g[5],g[2]]]
                if part=='cyl':
                    (nx,ns),ss=geo; th=ss/R; ln=(nx,-ns*math.sin(th),ns*math.cos(th)); tr=(-ns,-nx*math.sin(th),nx*math.cos(th))
                else: f=geo[0]; ln=(0,1,0); tr=(-math.sin(f),0,math.cos(f))
                pj=lambda u,v:sum(u[a_]*Smat[a_][b_]*v[b_] for a_ in range(3) for b_ in range(3))
                tt,ll,tl=pj(tr,tr),pj(ln,ln),pj(tr,ln); h=math.hypot((tt-ll)/2,tl); out[q,side,part,a,d]=(tt,ll,tl,max(abs((tt+ll)/2+h),abs((tt+ll)/2-h)))
    return out,m,so
def c_count(m): return m._n0 if hasattr(m,'_n0') else len(m.xyz)
if __name__=="__main__":
    out,m,so=solve(['p']); print(len(m.xyz),m.n,so[0]['reaction_total'],so[0]['warnings'])
    for part in('cyl','noz'):
        for side in 'IO':
            for d in GD[1:]: print(side,part,0,d,[round(v) for v in out['p',side,part,0,d]],[round(v) for v in out['p',side,part,90,d]])
