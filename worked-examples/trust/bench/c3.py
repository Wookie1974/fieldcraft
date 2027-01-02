from b import *
# ---------- NL1: unit square in plane strain, stretched along x, then y, and back; von Mises stress after each of 8 steps ----------
PATH=[(.25,0),(.5,0),(.5,.25),(.5,.5),(.25,.5),(0,.5),(0,.25),(0,0)]; T0=[5,5,5,5,5,5,3.917,5]; TH=[5,5.862,5.482,6.362,6.640,7.322,4.230,5.673]
def NL1(k,H,inc):
    c=[units()]; d3=k in P3
    if d3: c.append(("mesh.block",{"body":"B","kind":el(k)[0],"corners":[[x,y,z] for z in (0,1) for x,y in ((0,0),(1,0),(1,1),(0,1))],"divisions":[2,2,2],"faces":{"3":"y0","4":"x1","5":"y1","6":"x0","1":"z0","2":"z1"}})); w="face"; A=[("B",None,None)]
    else: c.append(("mesh.block",{"body":"B","kind":el(k)[0],"corners":[[0,0,0],[1,0,0],[1,1,0],[0,1,0]],"divisions":[2,2],"edges":[{"corners":[1,2],"name":"y0"},{"corners":[2,3],"name":"x1"},{"corners":[3,4],"name":"y1"},{"corners":[4,1],"name":"x0"}]})); w="edge"; A=[("B","face","area")]
    c+=sets(all=A,**{s:[("B",w,s)] for s in ['x0','x1','y0','y1']+(['z0','z1'] if d3 else [])})+[mat(250e9,.25,plastic={"type":"bilinear","yield_stress":5e6,"hardening_modulus":H}),sec({"type":"solid"} if d3 else {"type":"plane_strain"},el(k)[1]),sym('x0','x'),sym('y0','y')]+([sym('z0','z'),sym('z1','z')] if d3 else []); hold=['x0','y0']+(['z0','z1'] if d3 else [])
    for i,(ex,ey) in enumerate(PATH):
        c+=[("model.boundary_condition.create",{"name":"ux%d"%i,"type":"displacement","target":{"set":"x1"},"values":[ex*1e-4,None,None,None,None,None]}),("model.boundary_condition.create",{"name":"uy%d"%i,"type":"displacement","target":{"set":"y1"},"values":[None,ey*1e-4,None,None,None,None]}),
            ("model.step.create",{"name":"S%d"%i,"procedure":{"type":"nonlinear_static","nonlinear_geometry":False,"initial_increment":1/inc,"max_increment":1/inc,**({"continues_from":"S%d"%(i-1)} if i else {})},"boundary_conditions":hold+["ux%d"%i,"uy%d"%i],"loads":[]})]
    for i in range(8): c+=[("solve.nonlinear",{"step":"S%d"%i}),("solve.probe",{"step":"S%d"%i,"set":"all"})]
    r=run(c)[-16:]; return [x['max_von_mises']['value']/1e6 for x in r[1::2]]
def NL1x(H,n=4000):
    "the same by our own small steps: radial return, von Mises, straight hardening"
    G,K=100e9,250e9/1.5; s=[0.]*4; ep=0.; o=[]; p=(0.,0.)
    for q in PATH:
        for _ in range(n):
            d=[(q[0]-p[0])/n*1e-4,(q[1]-p[1])/n*1e-4,0.]; m=sum(d)/3; s=[s[i]+2*G*(d[i]-m) for i in range(3)]; e=math.sqrt(1.5*sum(x*x for x in s)); y=5e6+H*ep
            if e>y: g=(e-y)/(3*G+H); ep+=g; s=[x*(1-3*G*g/e) for x in s]
        o.append(math.sqrt(1.5*sum(x*x for x in s))/1e6); p=q
    return o
# ---------- R0031/2: steel tube 23..25 wound with fibre 25..27, 200 MPa inside, and with 130 degrees more ----------
def tube2(k,n,dT=0.,L=100.):
    "axisymmetric, half of the length"
    kind,f=el(k); c=[units("mm-t-s-N-MPa")]
    for b,r0,r1 in (("In",23,25),("Out",25,27)): c.append(("mesh.block",{"body":b,"kind":kind,"corners":[[r0,0,0],[r1,0,0],[r1,L,0],[r0,L,0]],"divisions":[n,12*n],"bias":[1,1],"edges":[{"corners":[1,2],"name":"mid"},{"corners":[1,4],"name":"bore"}],"vertices":{"1":"a","2":"b"}}))
    # axes 1, 2, 3 of the constants are r, z, hoop here
    E1,E2,nu12,nu23,G12,G23=130e3,5e3,.25,0.,10e3,5e3; nuth=nu12*E2/E1
    c+=sets(In=[("In","face","area")],Out=[("Out","face","area")],all=[("In","face","area"),("Out","face","area")],mid=[("In","edge","mid"),("Out","edge","mid")],bore=[("In","edge","bore")],a=[("In","vertex","a")],b=[("In","vertex","b")],d=[("Out","vertex","b")])
    c+=[mat(2.1e5,.3,n='Steel',thermal={"expansion":2e-5,"reference_temperature":0.}),("model.material.create",{"name":"Fibre","elastic":{"type":"engineering_constants","young":[E2,E2,E1],"poisson":[nu23,nuth,nuth],"shear":[G23,G12,G12]},"thermal":{"expansion":[2e-5,2e-5,3e-6],"reference_temperature":0.}}),sec({"type":"axisymmetric"},f,'In','Steel'),sec({"type":"axisymmetric"},f,'Out','Fibre'),sym('mid','y'),("model.load.create",{"name":"p","type":"pressure","set":"bore","magnitude":200.}),("model.load.create",{"name":"T","type":"temperature","target":{"set":"all"},"value":dT})]
    t=2 if kind[:3]=='tri' else 1; eo=t*n*12*n
    r=run(c+[step({"type":"static"},['mid'],['p']+(['T'] if dT else [])),("solve.static",{"step":"S"}),("solve.probe",{"step":"S","elements":list(range(1,2*eo+1))}),("solve.probe",{"step":"S","set":"all"})]); el_=r[-2]['elements']
    # mean over the elements of one layer that share the node at (r, 0): the lowest row
    nd={}                                                       # a free face: the mean over the elements; where the layers meet: each layer's own
    R=r[-1]; hoop=lambda e,i: el_[e]['stress'][i][2]
    if t==1: return [hoop(0,0),hoop(n-1,1),hoop(eo,0),hoop(eo+n-1,1)]
    at=run(c+[step({"type":"static"},['mid'],['p']+(['T'] if dT else [])),("solve.static",{"step":"S"}),("solve.probe",{"step":"S","set":"a"}),("solve.probe",{"step":"S","set":"d"})]); return [at[-2]['nodes'][0]['stress'][2],float('nan'),float('nan'),at[-1]['nodes'][0]['stress'][2]]
def tube2x(dT=0.,N=4000):
    "exact far from the ends: plane sections stay plane, no force along; finite differences in r, N points"
    E1,E2,nu12=130e3,5e3,.25
    def C(iso):
        S=[[0]*3 for _ in range(3)]
        if iso: E,nu=2.1e5,.3; S=[[1/E if i==j else -nu/E for j in range(3)] for i in range(3)]
        else: S=[[1/E2,0,-nu12/E1],[0,1/E2,-nu12/E1],[-nu12/E1,-nu12/E1,1/E1]]
        a,b,c=S[0];d,e,f=S[1];g,h,i=S[2]; D=a*(e*i-f*h)-b*(d*i-f*g)+c*(d*h-e*g); return [[(e*i-f*h)/D,(c*h-b*i)/D,(b*f-c*e)/D],[(f*g-d*i)/D,(a*i-c*g)/D,(c*d-a*f)/D],[(d*h-e*g)/D,(b*g-a*h)/D,(a*e-b*d)/D]]
    Ci,Co=C(1),C(0); al=([2e-5]*3,[2e-5,2e-5,3e-6]); hs=4./N
    def shoot(u0,ez):                # y=(u, sr): du/dr=(sr-C01 ez-C02 u/r+th)/C00 ; dsr/dr=(st-sr)/r
        u,sr=u0,-200.; Fz=0.; keep={}
        def rhs(r,u,sr,o):
            c=Co if o else Ci; a=al[o]; th=[sum(c[i][j]*a[j] for j in range(3))*dT for i in range(3)]; er=(sr-c[0][1]*ez-c[0][2]*u/r+th[0])/c[0][0]; st=c[2][0]*er+c[2][1]*ez+c[2][2]*u/r-th[2]; sz=c[1][0]*er+c[1][1]*ez+c[1][2]*u/r-th[1]; return er,(st-sr)/r,sz,st
        for o in (0,1):
            M=N//2; h=2./M; r=23.+2*o; keep[o,0]=rhs(r,u,sr,o)[3]
            for _ in range(M):
                k1=rhs(r,u,sr,o); k2=rhs(r+h/2,u+h/2*k1[0],sr+h/2*k1[1],o); k3=rhs(r+h/2,u+h/2*k2[0],sr+h/2*k2[1],o); k4=rhs(r+h,u+h*k3[0],sr+h*k3[1],o)
                Fz+=h/6*(k1[2]*r+4*k2[2]*(r+h/2)+k4[2]*(r+h)); u+=h/6*(k1[0]+2*k2[0]+2*k3[0]+k4[0]); sr+=h/6*(k1[1]+2*k2[1]+2*k3[1]+k4[1]); r+=h
            keep[o,1]=rhs(r,u,sr,o)[3]
        return sr,Fz,[keep[0,0],keep[0,1],keep[1,0],keep[1,1]]
    b=shoot(0,0); x=shoot(1e-2,0); y=shoot(0,1e-3); a11,a12,a21,a22=(x[0]-b[0])/1e-2,(y[0]-b[0])/1e-3,(x[1]-b[1])/1e-2,(y[1]-b[1])/1e-3; D=a11*a22-a12*a21; u=(-b[0]*a22+b[1]*a12)/D; e=(-a11*b[1]+a21*b[0])/D; return shoot(u,e)[2]
# ---------- MacNeal-Harder rectangular plates: 2 x 2 and 2 x 10, thickness 0.0001 ----------
def plate(k,n,b,clamped,point,t=1e-4):
    "a quarter; n elements along the short half"
    nb=n if b==2 else n*2; P=lambda u,v:[u*1.,v*b/2.,0]; g,N,e=shell_grid(P,n,nb,el(k)[0]); E,nu=1.7472e7,.3; ax=lambda f:sorted(v for q,v in N.items() if f(*q))
    c=[units("in-lbf-s-psi")]+g+[("model.set.create",{"name":"all","elements":e}),("model.set.create",{"name":"x0","nodes":ax(lambda i,j:i==0)}),("model.set.create",{"name":"y0","nodes":ax(lambda i,j:j==0)}),("model.set.create",{"name":"xe","nodes":ax(lambda i,j:i==n)}),("model.set.create",{"name":"ye","nodes":ax(lambda i,j:j==nb)}),("model.set.create",{"name":"mid","nodes":[N[0,0]]}),("model.set.create",{"name":"every","nodes":sorted(N.values())}),mat(E,nu),sec({"type":"shell","thickness":t},el(k)[1]),sym('x0','x'),sym('y0','y'),
       ("model.boundary_condition.create",{"name":"flat","type":"displacement","target":{"set":"every"},"values":[0,0,None,None,None,0]}),("model.boundary_condition.create",{"name":"xe","type":"displacement","target":{"set":"xe"},"values":[None,None,0,0,0 if clamped else None,None]}),("model.boundary_condition.create",{"name":"ye","type":"displacement","target":{"set":"ye"},"values":[None,None,0,0 if clamped else None,0,None]})]
    c+=[("model.load.create",{"name":"L","type":"force","target":{"set":"mid"},"vector":[0,0,-4e-4/4]})] if point else [("model.set.create",{"name":"f","faces":[{"element":x,"face":1} for x in e]}),("model.load.create",{"name":"L","type":"pressure","set":"f","magnitude":1e-4})]
    r=run(c+[step({"type":"static"},['x0','y0','flat','xe','ye'],['L']),("solve.static",{"step":"S"}),("solve.probe",{"step":"S","nodes":[N[0,0]]})]); return -r[-1]['nodes'][0]['displacement'][2]
MH={(2,0,0):4.062,(2,0,1):11.60,(10,0,0):12.97,(10,0,1):16.96,(2,1,0):1.26,(2,1,1):5.60,(10,1,0):2.56,(10,1,1):7.23}
s=lambda l:' '.join('%.3f'%x for x in l)
if __name__=='__main__':
    w=sys.argv[1:]
    if 'NL1' in w:
        for H,T in ((0.,T0),(62.5e9,TH)):
            print('NL1 H %g target'%H,s(T),'| own small steps',s(NL1x(H)))
            for k in ('tri3','quad4','quad8','tet4','hex8','tet10','hex20'):
                for inc in (1,10,50): print('   %-6s %2d increments a step'%(k,inc),s(NL1(k,H,inc)),flush=True)
    if 'R2' in w:
        print('R0031/2 target 1565 1430 875 759 | 1381 1260 1096 936; exact',s(tube2x()),'|',s(tube2x(130.)))
        for k in P2:
            for n in (1,2,4): print('   %-9s %d through a layer'%(k,n),s(tube2(k,n)),'|',s(tube2(k,n,130.)),flush=True)
    if 'MH' in w:
        for q,T in MH.items():
            for k in ('tri3','quad4'): print('MH plate b %d %s %s %-6s'%(q[0],'clamped' if q[1] else 'supported','point' if q[2] else 'even',k),[round(plate(k,n,*q)/T,4) for n in (2,4,8,16)],'of',T,flush=True)
