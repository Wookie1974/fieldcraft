"""Tests 21, 21H, 21T: plate 10 x 10 x 1 m on four simply supported edges, in shells and solids, beside the exact Mindlin series"""
from b import *
import cmath
E_,NU,RHO,T_,A_=200e9,.3,8000.,1.,10.; AL,BE=5.772,6.929e-5
def mindlin(m,n,a=A_,t=T_):
    "both branches of mode m,n: [(omega, W, Psi)], mass-normalised on the whole plate; rotations = -Psi grad"
    G=E_/2/(1+NU); D=E_*t**3/12/(1-NU**2); k2=(m*m+n*n)*(pi/a)**2; s=5/6*G*t; K=(s*k2,-s*k2,D*k2*k2+s*k2); M=(RHO*t,RHO*t**3/12*k2)
    A=M[0]*M[1]; B=-(K[0]*M[1]+K[2]*M[0]); C=K[0]*K[2]-K[1]**2; r=math.sqrt(B*B-4*A*C); o=[]
    for w2 in (2*C/(-B+r),(-B+r)/2/A):
        W=1.; P=(K[0]-w2*M[0])/-K[1]; g=math.sqrt((M[0]*W*W+M[1]*P*P)*a*a/4); o.append((math.sqrt(w2),W/g,P/g))
    return o
def centre(p=1e6,nm=41):
    "modes that a uniform pressure moves: omega, share of the deflection and of sigma_xx on the lower face in the middle"
    o=[]
    for m in range(1,nm,2):
        for n in range(1,nm,2):
            sg=(-1)**((m-1)//2+(n-1)//2)
            for w,W,P in mindlin(m,n): f=p*W*4*A_*A_/(pi*pi*m*n); sx=E_/(1-NU**2)*T_/2*P*((m*pi/A_)**2+NU*(n*pi/A_)**2); o.append((w,f*W*sg,f*sx*sg))
    return o
def exactH(hz):
    O=2*pi*hz; U=S=0
    for w,u,s in centre(): h=1/complex(w*w-O*O,(AL+BE*w*w)*O); U+=u*h; S+=s*h
    return abs(U),abs(S)
def exactT(t):
    U=S=0
    for w,u,s in centre(nm=21):
        z=(AL+BE*w*w)/2/w
        if z<1: wd=w*math.sqrt(1-z*z); h=1-math.exp(-z*w*t)*(math.cos(wd*t)+z*w/wd*math.sin(wd*t))
        else: q=w*math.sqrt(z*z-1); a,b=z*w-q,z*w+q; h=1-(b*math.exp(-a*t)-a*math.exp(-b*t))/(b-a)
        U+=u*h/w/w; S+=s*h/w/w
    return U,S
def plate(k,n,full=True,nz=2):
    """n elements along the modelled length"""
    L=A_ if full else A_/2; kind,f=el(k); c=[units()]
    if kind in('quad4','tri3'):
        g,N,e=shell_grid(lambda u,v:[L*u,L*v,0],n,n,kind); c+=g+[("model.set.create",{"name":"all","elements":e}),("model.set.create",{"name":"skin","faces":[{"element":x,"face":1} for x in e]}),("model.set.create",{"name":"every","nodes":sorted(N.values())})]
        S=lambda nm,t:c.append(("model.set.create",{"name":nm,"nodes":sorted(v for (i,j),v in N.items() if t(i,j))})); S('ex',lambda i,j:i==0 or (full and i==n)); S('ey',lambda i,j:j==0 or (full and j==n)); S('mid',lambda i,j:(i,j)==((n//2,n//2) if full else (n,n)))
        if not full: S('sx',lambda i,j:i==n); S('sy',lambda i,j:j==n)
        c+=[mat(E_,NU,RHO),sec({"type":"shell","thickness":T_},f)]; D=lambda nm,v:c.append(("model.boundary_condition.create",{"name":nm,"type":"displacement","target":{"set":nm},"values":v})); D('every',[0,0,None,None,None,0]); D('ex',[None,None,0,0,None,None]); D('ey',[None,None,0,None,0,None]); bc=['every','ex','ey']
        if not full: D('sx',[None,None,None,None,0,None]); D('sy',[None,None,None,0,None,None]); bc+=['sx','sy']
    return c,bc
def press(kind,p=1e6): return ("model.load.create",{"name":"q","type":"traction","set":"skin","vector":[0,0,p]})
def solid(kind0,n,nz=1,full=False):
    "quarter (or whole) plate in solids, the middle line of the edges held: the same simple support"
    kind,f=el(kind0); L=A_ if full else A_/2; c=[units(),("mesh.block",{"body":"P","kind":kind,"corners":[[x,y,z] for z in (-.5,.5) for x,y in ((0,0),(L,0),(L,L),(0,L))],"divisions":[n,n,2*nz],"faces":{"2":"top","3":"y0","4":"x1","5":"y1","6":"x0"}})]
    c+=sets(all=[("P",None,None)],skin=[("P","face","top")],x0=[("P","face","x0")],x1=[("P","face","x1")],y0=[("P","face","y0")],y1=[("P","face","y1")])+[mat(E_,NU,RHO),sec({"type":"solid"},f)]; return c,L,n,nz
def T21(k,n,m=8): c,bc=plate(k,n); return freq_(c,bc,m)
def freq_(c,bc,m): r=run(c+[step({"type":"frequency","modes":m},bc,[]),("solve.frequency",{"step":"S"})]); return [x['frequency'] for x in r[-1]['modes']]
DAMP={"alpha":AL,"beta":BE}
def T21H(k,n,lo=44.,hi=48.,pts=81):
    c,bc=plate(k,n,False); return c+[press(k),step({"type":"harmonic","start_hz":lo,"stop_hz":hi,"points":pts,"damping":DAMP},bc,["q"],"Sweep"),("solve.harmonic",{"step":"Sweep"})]
def T21T(k,n,dt=5e-5,end=.0125):
    c,bc=plate(k,n,False); return c+[press(k),step({"type":"implicit_dynamic","end_time":end,"increment":dt,"output_interval":dt*4,"history_interval":dt,"history_nodes":"mid","damping":DAMP},bc,["q"],"T"),("solve.implicit_dynamic",{"step":"T"}),("solve.history",{"step":"T"})]
if __name__=='__main__':
    w=sorted((mindlin(m,n)[0][0]/2/pi,m,n) for m in range(1,5) for n in range(1,5)); print('Test 21 target 45.897 109.41 x2 167.89 204.51 x2 256.50 x2; exact Mindlin',[round(x[0],3) for x in w[:8]])
    b=max((exactH(40+.01*i)[0],40+.01*i) for i in range(1200)); s=max((exactH(40+.01*i)[1],40+.01*i) for i in range(1200)); print('21H target 58.33 mm, 800.8 MPa, 45.90 Hz; exact',b[0]*1e3,b[1],s[0]/1e6)
    b=max((exactT(i*2e-5)[0],i*2e-5) for i in range(1,1000)); s=max((exactT(i*2e-5)[1],i*2e-5) for i in range(1,1000)); print('21T target 4.524 mm at 0.0108 s, 62.11 MPa; exact',b[0]*1e3,b[1],s[0]/1e6,s[1],'static',exactT(3.)[0]*1e3)
    for k in ('quad4','tri3'):
        for n in (8,16,32): print('21',k,n,[round(x,2) for x in T21(k,n)],flush=True)
        for n in (4,8,16): r=run(T21H(k,n)); print('21H',k,n,r[-1].get('peak'),flush=True)
        for n in (4,8,16): r=run(T21T(k,n)); h=r[-1]; u=[q[2] for q in (h['nodes'][0] if 'nodes' in h else h['history_nodes'][0])['displacement']]; m=max(u,key=abs); print('21T',k,n,m,h['time'][u.index(m)],{x:r[-2][x] for x in r[-2] if 'max' in x or 'peak' in x},flush=True)
