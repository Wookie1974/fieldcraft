from v import *
from v import GD
ri,ro,Ri,Ro=2.45,2.5,4.9,5.0
def smesh(nphi=18,n1=3,nt=2):
    m=Mesh(tol=1e-5); 
    J=lambda f:(r*math.cos(f),R*math.asin(r*math.sin(f)/R)); yj=lambda f:math.sqrt(R*R-(r*math.sin(f))**2)
    def nrm(f):
        e=1e-5; a,b=J(f-e),J(f+e); tx,ts=b[0]-a[0],b[1]-a[1]; l=math.hypot(tx,ts); return (ts/l,-tx/l)
    lrp=lambda B,x:next((B[i]+(B[i+1]-B[i])*(x-i) for i in range(len(B)-1) if x<=i+1+1e-12),B[-1])
    F=[i/nphi for i in range(nphi+1)]; SB=math.pi*R; XB=12.
    box=lambda f:(XB,SB*f/(math.pi/4)) if f<=math.pi/4 else (XB*(2-f/(math.pi/4)),SB)
    D=dist(n1); fine=[0,.02,.05,.1] if n1<5 else [0,.01,.025,.05,.075,.1]
    dc=fine+[d-.025 for d in D if d>.126]; out=graded(0,1,.03,.12)[1:]; nd=len(dc)-1; no=len(out)
    def cyl(rho,f,j): # j: running station
        th0=math.asin(ro*math.sin(f)/rho); x0=ro*math.cos(f); n=nrm(f)
        d=lrp(dc,min(j,nd)); x,s=x0+n[0]*d,R*th0+n[1]*d
        if j>nd: w=lrp([0]+out,j-nd); b=box(f); x+=(b[0]-x)*w; s+=(b[1]-s)*w
        return (x,rho*math.cos(s/R),rho*math.sin(s/R))
    rho=lambda u:Ri+u*(Ro-Ri); rr=lambda u:ri+u*(ro-ri); H=math.pi/2; NN=nd+no
    # (f, radial out, up): choose order so that the map is right-handed: u=radial, v=-f... check by volume sign below
    A=m.hexes(lambda u,v,w:cyl(rho(w),(1-v)*H,u*NN),NN,F,nt,'cyl')
    B=m.hexes(lambda u,v,w:(rr(u)*math.cos((1-v)*H),math.sqrt(rho(w)**2-(rr(u)*math.sin((1-v)*H))**2),rr(u)*math.sin((1-v)*H)),nt,F,nt,'jun')
    up=graded(0,1,.03,.08)[1:]; top=19.5; fz=[0,.33,.66] if n1<5 else [0,.17,.4,.7]; gz=[d for d in D if d>.124]; stn=len(fz)+len(gz)-1; NU=stn+len(up)
    def noz(q,f,k):
        y0=math.sqrt(Ro**2-(q*math.sin(f))**2); y1=yj(f)
        hs=[y0+(y1+.125-y0)*z for z in fz]+[y1+g for g in gz]
        y=lrp(hs,min(k,stn))
        if k>stn: y+=(top-y)*lrp([0]+up,k-stn)
        return (q*math.cos(f),y,q*math.sin(f))
    C=m.hexes(lambda u,v,w:noz(rr(u),(1-v)*H,w*NU),nt,F,NU,'noz')
    ss=[SB*f/(H/2) for f in [x*H for x in F] if f<=H/2+1e-9]
    E=m.hexes(lambda u,v,w:(XB+7.5*u,rho(w)*math.cos(math.pi*(1-v)),rho(w)*math.sin(math.pi*(1-v))),10,[1-s/SB for s in reversed(ss)],nt,'cyl')
    return m,(A,B,C,E),(NN,nt,NU),J,nrm,yj
def go(nphi=18,n1=3,nt=2):
    m,(A,B,C,Ed),(NN,nt,NU),J,nrm,yj=smesh(nphi,n1,nt); m.write('s.inp'); n0=len(m.xyz)
    c=[("deck.read",{"format":"abaqus","units":"in-lbf-s-psi","path":os.path.abspath('s.inp')}),("model.units",{"system":"in-lbf-s-psi"}),("model.material.create",{"name":"St","elastic":{"type":"isotropic","young":30e6,"poisson":.3}}),("model.set.create",{"name":"a","elements":list(range(1,m.n+1))}),("model.section.create",{"name":"a","set":"a","material":"St","kind":{"type":"solid"}})]
    # Abaqus faces: w=0 S1, w=1 S2, v=0 S3, u=1 S4, v=1 S5, u=0 S6
    inn=[(e,1) for (i,j,k),e in A+Ed+B if k==0]+[(e,6) for (i,j,k),e in B+C if i==0]
    ce=[(e,4) for (i,j,k),e in Ed if i==9]; ne=[(e,2) for (i,j,k),e in C if k==NU-1]
    fs=lambda l:[{"element":e,"face":f} for e,f in l]
    for n,l in (('inn',inn),('ce',ce),('ne',ne)): c.append(("model.set.create",{"name":n,"faces":fs(l)}))
    S=lambda name,f:c.append(("model.set.create",{"name":name,"nodes":[i+1 for i,p in enumerate(m.xyz) if f(p)]})); e=1e-6
    S('sx',lambda p:abs(p[0])<e); S('sz',lambda p:abs(p[2])<e); S('y0',lambda p:abs(p[0]-19.5)<e and p[1]<-4.9 and abs(p[2])<e)
    for n,v in (('sx',[0,None,None]),('sz',[None,None,0]),('y0',[None,0,None])): c.append(("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":n},"values":v+[None]*3}))
    c+=[("model.load.create",{"name":"p","type":"pressure","set":"inn","magnitude":P}),("model.load.create",{"name":"cc","type":"force","target":{"set":"ce"},"vector":[P*math.pi*4.9**2/2,0,0]}),("model.load.create",{"name":"cn","type":"force","target":{"set":"ne"},"vector":[0,P*math.pi*2.45**2/4,0]}),
        ("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":["sx","sz","y0"],"loads":["p","cc","cn"]}),("solve.static",{"step":"S"})]
    want={}
    for a in (0,30,60,90):
        f=math.radians(a); j,n=J(f),nrm(f)
        for d in GD[1:]:
            for side,rh,q in (('O',Ro,ro),('I',Ri,ri)):
                th0=math.asin(ro*math.sin(f)/rh); x,s=ro*math.cos(f)+n[0]*(d-.025),R*th0+n[1]*(d-.025)
                want[side,'cyl',a,d]=(m.node((x,rh*math.cos(s/R),rh*math.sin(s/R))),(n,s)); want[side,'noz',a,d]=(m.node((q*math.cos(f),yj(f)+d,q*math.sin(f))),(f,))
    assert len(m.xyz)==n0
    c.append(("solve.probe",{"step":"S","nodes":sorted({i for i,_ in want.values()})})); rs=run(c,'s.json',threads=6); by={x['node']:x['stress'] for x in rs[-1]['nodes']}; out={}
    for (side,part,a,d),(i,geo) in want.items():
        g=by[i]; M=[[g[0],g[3],g[5]],[g[3],g[1],g[4]],[g[5],g[4],g[2]]]
        if part=='cyl': (nx,ns),s=geo; th=s/R; ln=(nx,-ns*math.sin(th),ns*math.cos(th)); tr=(-ns,-nx*math.sin(th),nx*math.cos(th))
        else: f=geo[0]; ln=(0,1,0); tr=(-math.sin(f),0,math.cos(f))
        pj=lambda u:sum(u[x]*M[x][y]*u[y] for x in range(3) for y in range(3)); out['p',side,part,a,d]=(pj(tr),pj(ln))
    s=rs[-2]; print('solid',n0,'nodes',m.n,'elements reaction',[round(v,2) for v in s['reaction_total']],'applied',[round(v,2) for v in s['applied_total']],s['warnings'])
    return out
def meas():
    """the report's Table A.1 as the PDF's text layer gives it, cleaned by the strains: stresses recomputed from the three gauge strains"""
    import re; tab={}; lines=open('../src/ornl4553.txt').read().split('\n'); i=[k for k,l in enumerate(lines) if l.startswith('A.l Internal')][-1]; j=[k for k,l in enumerate(lines) if l.startswith('A.2 Out-of-Plane Moment')][-1]
    raw=[]
    for l in lines[i:j]:
        q=re.match(r'^\W?([I1WODQ0])-?-?\W*([0-9O]{1,3})-?\W?([CN])-?\s*([A-LO0])\W*\s+(-?\d+) (-?\d+) (-?\d+) (-?\d+) (-?\d+) ',l+' ')
        if q:
            s,a,p,k=q.groups()[:4]; g=[int(x) for x in q.groups()[4:]]; s='I' if s in 'I1W' else 'O'; a=int(a.replace('O','0')); k='D' if k in '0O' else k
            raw.append(l)
            E,nu=30.,.3; e1,e2,e3=g[:3]; eL=e1; eT=(2*(e2+e3)-e1)/3 # Y rosette: 1 along the line, 2 and 3 at 120 degrees
            f=E/(1-nu*nu); tr,lo=f*(eT+nu*eL),f*(eL+nu*eT)
            tab[s,{'C':'cyl','N':'noz'}[p],a,k]=(tr,lo,g[3],g[4])
    return tab,raw
if __name__=="__main__":
    tab,raw=meas(); print(len(tab),'rosettes'); 
    bad=[(k,[round(x) for x in v]) for k,v in tab.items() if abs(v[0]-v[2])>150 or abs(v[1]-v[3])>150]; print('text disagrees with strains:',len(bad),bad[:8])
    S=go(); sh,m,_=solve(['p'])
    L=dict(zip('ABCDEFGH',GD[1:])); json.dump([[list(k),v] for k,v in S.items()],open('solid_out.json','w'))
    for a in (0,30,60,90):
        opp={0:180,30:150,60:120,90:270}[a]; own={0:0,30:330,60:300,90:90}[a]
        for part in('cyl','noz'):
            for side in 'OI':
                print('--',a,part,side,' measured(two sides) trans | shell | solid ||| long')
                for k,d in L.items():
                    ms=[tab.get((side,part,q,k)) for q in (own,opp)]; f=lambda i:'/'.join('%6d'%x[i] if x else '     -' for x in ms)
                    print('  %5.3f %s | %6d | %6d ||| %s | %6d | %6d'%(d,f(0),sh['p',side,part,a,d][0],S['p',side,part,a,d][0],f(1),sh['p',side,part,a,d][1],S['p',side,part,a,d][1]))
