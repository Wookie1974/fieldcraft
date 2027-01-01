"""Pipe elbows of 90 degrees with straight pipes, in shells (quad4) or solids (hex20): how soft they are, how much they are stressed, with moments in their plane, out of it, and pressure. N, mm, MPa."""
import sys,os,math; HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE+'/..'); from fc import run
E_,NU=203000.,.3
SIZES=dict(ME1=(131.14,9.906,381.),                                          # mean radius, wall, bend radius: the 10 inch elbow of the strain gauge tests, ORNL/TM-8845
    thin24=((609.6-9.53)/2,9.53,914.4),short12=((323.9-9.53)/2,9.53,304.8),heavy4=((114.3-8.56)/2,8.56,152.4),thick2=((60.3-8.74)/2,8.74,76.2))
class Net:
    def __init__(s,size,kind='shell',na=48,ne=36,nt=2,L=5.,endless=False,straight=False,stub=None):
        """na elements round the pipe, ne along the bend, nt through the wall (solids). Straight pipes of L diameters at both ends, their elements growing to about a quarter of the diameter. endless: the bend alone, its two ends stay plane but may go oval."""
        s.r,s.t,s.R=size; s.kind=kind; r,t,R=size; s.endless=endless; h0=R*math.pi/2/ne; S=[]; q=1 if kind=='shell' else 2
        s.Ls=0. if endless else L*2*r; lim=2*r/4 if kind!='shell' else 1.6*2*math.pi*r/na
        if not endless:
            x,d=0.,h0; P=[0.]
            while x<s.Ls-1e-6: d=min(d*1.25,lim,s.Ls-x) if s.Ls-x>1.5*min(d*1.25,lim) else s.Ls-x; x+=d; P.append(x)
        else: P=[0.]
        A=[-p for p in reversed(P)]; st=[('p',v) for v in A[:-1]]+[('b',i/ne) for i in range(ne+1)]+[('q',v) for v in P[1:]]; s.nA,s.nE=len(A)-1,len(A)-1+ne; s.straight=straight
        full=[]
        for i,u in enumerate(st):
            full.append(u)
            if q==2 and i<len(st)-1:
                v=st[i+1]; full.append((u[0],(u[1]+v[1])/2) if u[0]==v[0] else ('p',u[1]/2) if u[0]=='p' else ('q',v[1]/2))
        s.st=full; s.q=q; s.na,s.ne,s.nt=na,ne,nt; s.id={}; s.xyz={}; s.c=[]; K=[t/2*0] if kind=='shell' else [-t/2+t*k/(2*nt) for k in range(2*nt+1)]
        def nd(i,j,k):
            i%=na*q
            if (i,j,k) not in s.id: l=len(s.id)+1; s.id[i,j,k]=l; p=s.place(j,2*math.pi*i/na/q,r+K[k]); s.xyz[l]=p; s.c.append(("mesh.node.add",{"label":l,"xyz":list(p)}))
            return s.id[i,j,k]
        s.el={}; n=0
        for j in range(len(st)-1):
            for i in range(na):
                if kind=='shell': n+=1; s.el[n]=(i,j,0); s.c.append(("mesh.element.add",{"label":n,"kind":"quad4","nodes":[nd(i,j,0),nd(i+1,j,0),nd(i+1,j+1,0),nd(i,j+1,0)]})); continue
                for k in range(nt):
                    a,b,g=2*i,2*j,2*k; n+=1; s.el[n]=(i,j,k); c=[(0,0,0),(2,0,0),(2,2,0),(0,2,0),(0,0,2),(2,0,2),(2,2,2),(0,2,2)]; m=[(1,0,0),(2,1,0),(1,2,0),(0,1,0),(1,0,2),(2,1,2),(1,2,2),(0,1,2),(0,0,1),(2,0,1),(2,2,1),(0,2,1)]; s.c.append(("mesh.element.add",{"label":n,"kind":"hex20","nodes":[nd(a+x,b+y,g+z) for x,y,z in c+m]}))
        s.last=(len(st)-1)*q; s.I=math.pi*((r+t/2)**4-(r-t/2)**4)/4; s.Z=s.I/(r+t/2); s.Zm=math.pi*r*r*t
    def frame(s,j):
        """centre, direction towards the centre of the bend, direction along"""
        k,v=s.st[j]; R=s.R
        if s.straight: x={'p':v,'b':v*R*math.pi/2,'q':v+R*math.pi/2}[k]; return (x,0.,0.),(0.,1.,0.),(1.,0.,0.)
        if k=='p': return (v,0.,0.),(0.,1.,0.),(1.,0.,0.)
        if k=='q': return (R,R+v,0.),(-1.,0.,0.),(0.,1.,0.)
        a=v*math.pi/2; return (R*math.sin(a),R-R*math.cos(a),0.),(-math.sin(a),math.cos(a),0.),(math.cos(a),math.sin(a),0.)
    def place(s,j,th,rho): c,n,_=s.frame(j); return (c[0]+rho*math.cos(th)*n[0],c[1]+rho*math.cos(th)*n[1],rho*math.sin(th))
    def ring(s,j): return [l for (i,J,k),l in s.id.items() if J==j]
    def model(s,steps,pressure=0.):
        """steps: name -> dict(M=(mx,my,mz)) at the free end, P=pressure"""
        sh=s.kind=='shell'; c=[("model.units",{"system":"mm-t-s-N-MPa"}),*s.c,("model.material.create",{"name":"Steel","elastic":{"type":"isotropic","young":E_,"poisson":NU}}),("model.set.create",{"name":"all","elements":list(s.el)}),("model.section.create",{"name":"all","set":"all","material":"Steel","kind":{"type":"shell","thickness":s.t} if sh else {"type":"solid"}})]
        ends=[('A',0),('B',s.last)]; cb=s.frame(s.last)[0]; c+=[("model.set.create",{"name":'ring'+n,"nodes":s.ring(j)}) for n,j in ends]
        c.append(("model.reference_point.create",{"name":"B","xyz":list(cb)}))
        if s.endless:
            # the first end: a plane of symmetry; the other: a plane that turns as one
            c+=[("model.boundary_condition.create",{"name":"A","type":"displacement","target":{"set":"ringA"},"values":[0,None,None]+([None,0,0] if sh else [None]*3)}),("model.set.create",{"name":"one","nodes":[s.id[k] for k in s.id if k[1]==0 and k[0] in (0,s.na*s.q//2)]}),("model.boundary_condition.create",{"name":"z","type":"displacement","target":{"set":"one"},"values":[None,None,0,None,None,None]}),("model.set.create",{"name":"y1","nodes":[s.id[s.na*s.q//4,0,0]]}),("model.boundary_condition.create",{"name":"y","type":"displacement","target":{"set":"y1"},"values":[None,0,None,None,None,None]}),
                ("model.coupling.create",{"name":"B","reference_point":"B","set":"ringB","kind":"kinematic","dofs":[2,4,6] if sh else [2]}),("model.boundary_condition.create",{"name":"B","type":"displacement","target":{"reference_point":"B"},"values":[0,None,0,0,0,None]})]; bc=["A","z","y","B"]
        else:
            c+=[("model.reference_point.create",{"name":"A","xyz":list(s.frame(0)[0])}),("model.boundary_condition.create",{"name":"A","type":"fixed","target":{"reference_point":"A"}})]+[("model.coupling.create",{"name":n,"reference_point":n,"set":'ring'+n,"kind":"kinematic","dofs":[1,2,3,4,5,6] if sh else [1,2,3]}) for n,_ in ends]; bc=["A"]
        s.bc=bc; s.b=len(s.id)
        for n,d in steps.items():
            l=[]
            if d.get('M'): l.append(n+'M'); c.append(("model.load.create",{"name":l[-1],"type":"moment","target":{"reference_point":"B"},"vector":list(d['M'])}))
            if d.get('P'):
                P_,C_=n+'P',n+'C'; l+=[P_,C_]; ri=s.r-s.t/2; dr=s.frame(s.last)[2]; F=d['P']*math.pi*ri*ri
                c+=[("model.set.create",{"name":n+"in","faces":[{"element":e,"face":1} for e,(i,j,k) in s.el.items() if k==0]}),("model.load.create",{"name":P_,"type":"pressure","set":n+"in","magnitude":-d['P']*ri/s.r if sh else d['P']}),("model.load.create",{"name":C_,"type":"force","target":{"reference_point":"B"},"vector":[F*x for x in dr]})]
            c.append(("model.step.create",{"name":n,"procedure":{"type":"static"},"boundary_conditions":bc,"loads":l}))
        return c
def stress(net,el,where=None):
    """largest stress intensity and largest round and along stresses in the bend, inside and outside, from the values at the nodes of each element averaged at each node"""
    sh=net.kind=='shell'; acc={}; conn={p['label']:p['nodes'] for n,p in net.c if n=='mesh.element.add'}; back={l:k for k,l in net.id.items()}
    for x in el:
        for f in (('top','bottom') if sh else ('stress',)):
            for n,v in zip(conn[x['element']],x[f]):
                a=acc.setdefault((n,f),[0,[0.]*6]); a[0]+=1; a[1]=[p+q for p,q in zip(a[1],v)]
    best={}
    for (n,f),(m,v) in acc.items():
        i,j,k=back[n]; s=[x/m for x in v]; side=('out' if f=='top' else 'in') if sh else 'in' if k==0 else 'out' if k==2*net.nt else None
        if side is None or (where is not None and j!=where): continue
        th=2*math.pi*i/net.na/net.q; c,nn,al=net.frame(j); h=(-math.sin(th)*nn[0],-math.sin(th)*nn[1],math.cos(th)); S=[[s[0],s[3],s[4]],[s[3],s[1],s[5]],[s[4],s[5],s[2]]]; g=lambda a,b:sum(a[p]*S[p][q]*b[q] for p in range(3) for q in range(3)); sh_,sa,tau=g(h,h),g(al,al),g(h,al); m_,d=(sh_+sa)/2,math.hypot((sh_-sa)/2,tau); p=(m_+d,m_-d,0.); T=max(p)-min(p)
        for nme,val in (('hoop',sh_),('along',sa),('intensity',T),('principal',max(p[:2],key=abs))):
            if abs(val)>abs(best.get((nme,side),(0,))[0]): best[nme,side]=(val,math.degrees(th)%360,net.st[j])
    return best
def soft(net,rot,M,what):
    """flexibility factor from the turn of the free end: what the bend turns more than a straight pipe, the ends of the pipes beside it included"""
    EI=E_*net.I; GJ=EI/(1+NU); b=net.R*math.pi/2; L=net.Ls
    if what=='in': return (rot*EI/M-2*L)/b
    return (rot/M-L/GJ-L/EI-b/2/GJ)/(b/2/EI)                                  # out of plane: the moment turns from torsion at the far end into bending
def turn(net,nodes,j):
    """how far the ring of nodes at j has turned about z and about x: a plane laid through its movements along the pipe, or its mean twist where the pipe itself runs along x"""
    c,n,al=net.frame(j); D={x['node']:x['displacement'] for x in nodes}; z=[]; x_=[]; L=net.ring(j); P=[net.xyz[l] for l in L]; U=[D[l][:3] for l in L]; dot=lambda a,b:sum(p*q for p,q in zip(a,b)); w=[dot(u,al) for u in U]; a=[dot([p-q for p,q in zip(X,c)],n) for X in P]; m=sum(w)/len(w); h=[X[2] for X in P]
    rz=-sum(x*(y-m) for x,y in zip(a,w))/sum(x*x for x in a)
    rx=sum(dot(u,(-q*n[0],-q*n[1],p))/(p*p+q*q) for u,p,q in zip(U,a,h))/len(U) if abs(al[0])>.5 else -sum(x*(y-m) for x,y in zip(h,w))/sum(x*x for x in h); return rz,rx
def out(net,*more): return ("solve.probe",{"step":more[0],"elements":[e for e,(i,j,k) in net.el.items() if net.nA<=j<net.nE]})
def rp(solve,name):
    x=[x for x in solve['reference_points'] if x['name']==name][0]; return x
def bend(size,kind,M=1e6,endless=False,**k):
    net=Net(SIZES[size],kind,endless=endless,**k); r,t,R=net.r,net.t,net.R; S={'In':dict(M=(0,0,M))} if endless else {'In':dict(M=(0,0,M)),'Out':dict(M=(M,0,0))}
    c=net.model(S); n=len(c); rings=[] if endless else net.ring(net.nA*net.q)+net.ring(net.nE*net.q); q=run(c+[x for s in S for x in (("solve.static",{"step":s}),out(net,s))]+([("solve.probe",{"step":s,"nodes":rings}) for s in S] if rings else []))[n:]; o={}
    for i,s in enumerate(S): a=rp(q[2*i],'B'); rot=a['displacement'][5 if s=='In' else 3]; o[s]=(soft(net,rot,M,'in' if s=='In' else 'out'),stress(net,q[2*i+1]['elements'])); o[s+' warn']=q[2*i]['warnings']
    if rings:                                                                  # the bend between its two welds: what remains when the pipes are left out
        (z0,x0),(z1,x1)=[turn(net,q[2*len(S)]['nodes'],j*net.q) for j in (net.nA,net.nE)]; d=(z1-z0)*E_*net.I/M/(R*math.pi/2); (z0,x0),(z1,x1)=[turn(net,q[2*len(S)+1]['nodes'],j*net.q) for j in (net.nA,net.nE)]; o['alone']=(d,(x1-x0)*E_*net.I/M/(R*math.pi/4)-1-NU)
    for i,s in enumerate(S): o[s+' mid']=stress(net,q[2*i+1]['elements'],net.nA*net.q+net.ne*net.q//2) if not endless else {}
    return net,o
def h_of(s): r,t,R=SIZES[s]; return t*R/r/r
if __name__=='__main__':
    net,o=bend(sys.argv[1],sys.argv[2],endless='endless' in sys.argv,**{k:int(v) for k,v in (a.split('=') for a in sys.argv[3:] if '=' in a)})
    show=lambda b:{' '.join(k):(round(v[0]*net.Zm/1e6,2),round(v[1])) for k,v in b.items() if k[0]!='principal'}
    if 'alone' in o: print('alone in %.3f (1/h %.3f) out %.3f (1/h %.3f)'%tuple(x for v in o['alone'] for x in (v,v*h_of(sys.argv[1]))))
    for s in ('In','Out'):
        if s in o: print(s,'middle',show(o[s+' mid']))
        if s in o: print(s,'k %.3f (1/h %.3f)'%(o[s][0],o[s][0]*h_of(sys.argv[1])),{' '.join(k):(round(v[0]*net.Zm/1e6,3),round(v[1]),v[2]) for k,v in o[s][1].items()},o[s+' warn'][:2])
