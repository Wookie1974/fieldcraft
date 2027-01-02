"""A rod that bends, twists, stretches and shears a little, under a dead force at its end: exact equations (Reissner, Simo), solved by shooting from the free end. PYTHONPATH=numpy"""
import numpy as np,math
sk=lambda a:np.array([[0,-a[2],a[1]],[a[2],0,-a[0]],[-a[1],a[0],0]])
def ex(a): t=np.linalg.norm(a); K=sk(a); return np.eye(3)+(math.sin(t)/t if t>1e-9 else 1)*K+((1-math.cos(t))/t/t if t>1e-9 else .5)*K@K
def lg(Q): t=math.acos(max(-1,min(1,(np.trace(Q)-1)/2))); v=np.array([Q[2,1]-Q[1,2],Q[0,2]-Q[2,0],Q[1,0]-Q[0,1]])/2; return v*(t/math.sin(t) if t>1e-9 else 1)
def solve(pieces,F,CF,CM,n=400,steps=10,first=None):
    """pieces from the clamp on: (length, curvature vector in the section's axes, turn Q before it); F the dead force; CF, CM stiffnesses along tangent, 2, 3. Returns the end's movement"""
    def run(w,F,load=True):
        "start at the clamp with the moment w there; what is left at the end"
        R=np.eye(3); r=np.zeros(3); m=w.copy(); r0=np.zeros(3); R0=np.eye(3)
        for L,k0,Q in pieces:
            R=R@Q; R0=R0@Q; h=L/n
            for _ in range(n):
                def rate(R,m): return R@(np.array([1.,0,0])+R.T@F/CF),k0+R.T@m/CM
                g1,k1=rate(R,m); Rm=R@ex(k1*h/2); mm=m-np.cross(g1,F)*h/2; g2,k2=rate(Rm,mm); r=r+g2*h; R=R@ex(k2*h); m=m-np.cross(g2,F)*h; r0=r0+R0@ex(k0*h/2)@np.array([1.,0,0])*h; R0=R0@ex(k0*h)
        return m,r-r0
    w=np.zeros(3)
    for s in range(1,steps+1):
        f=F*(s/steps if first is None else first*(1/first)**((s-1)/(steps-1)))      # even steps, or growing ones from the share `first`
        for _ in range(30):
            a,u=run(w,f); S=np.linalg.norm(w)+np.linalg.norm(f)*pieces[0][0]; J=np.array([(run(w+e,f)[0]-a)/(1e-6*S) for e in np.eye(3)*1e-6*S]).T; d=np.linalg.solve(J,-a); w=w+d
            if np.linalg.norm(d)<1e-9*S: break
    return u,w
def rect(E,nu,b,h):
    "section b along axis 2, h along axis 3"
    G=E/2/(1+nu); a,c=max(b,h),min(b,h); J=a*c**3/3*(1-192*c/math.pi**5/a*sum(math.tanh(k*math.pi*a/2/c)/k**5 for k in range(1,60,2))); return np.array([E*b*h,5/6*G*b*h,5/6*G*b*h]),np.array([G*J,E*b*h**3/12,E*h*b**3/12])
def bend(P,n=800):
    "quarter of a right angle, radius 100, 1 x 1, clamp at the origin along y... axes: 1 along the bar, 2 across in its plane, 3 up"
    CF,CM=rect(1e7,0.,1.,1.); return solve([(100*math.pi/4,np.array([0,0,1/100]),np.eye(3))],np.array([0,0,P]),CF,CM,n,10 if P<1000 else 60)
def zed(P,nu=.3,n=300):
    "Z of three pieces, 20 wide, 1.7 thick; x along, z up; the force up"
    CF,CM=rect(2.05e5,nu,20.,1.7); a=math.atan2(30,60); Q=ex(np.array([0,-a,0])); return solve([(60.,np.zeros(3),np.eye(3)),(math.hypot(60,30),np.zeros(3),Q),(60.,np.zeros(3),Q.T)],np.array([0,0,P]),CF,CM,n,80,.002)
if __name__=='__main__':
    for P in (300.,450.,600.,3000.): u,_=bend(P); print('bend %g: along the clamp %.3f, across %.3f, up %.3f'%(P,*u))
    print('bend 600, half the steps',bend(600.,400)[0])
    for P in (104.5,1263.,4000.): u,w=zed(P); print('zed %g: up %.3f, along %.3f, moment at the clamp %.0f'%(P,u[2],u[0],w[1]))
def zplane(P,n=2000,nu=0.,L=(60.,math.hypot(60,30),60.)):
    "the Z once more as a plane elastica (no stretching), from the free end: its angle is the one unknown, and the clamp's angle must be 0"
    EI=2.05e5*20*1.7**3/12/(1-nu*nu); A=math.atan2(30,60); K=[0,A,0]
    def back(b):
        a=b; M=x=z=0.
        for l,k in zip(L[::-1],K[::-1]):
            h=l/n
            for _ in range(n): am=a-M/EI*h/2; x+=math.cos(am+k)*h; z+=math.sin(am+k)*h; Mm=M+P*math.cos(am+k)*h/2; a-=Mm/EI*h; M+=P*math.cos(am+k)*h
        return a,M,x,z
    out=[]; g=[i*math.pi/2/400 for i in range(401)]; v=[back(b)[0] for b in g]
    for p,q,a,b in zip(g,g[1:],v,v[1:]):
        if a*b<0:
            for _ in range(60): m=(p+q)/2; (p,q)=(m,q) if back(m)[0]*back(p)[0]>0 else (p,m)
            r=back(p); out.append((round(r[3]-30,3),round(r[1]),round(math.degrees(p),2)))
    return out      # (up, moment at the clamp, angle of the end) of every equilibrium found
