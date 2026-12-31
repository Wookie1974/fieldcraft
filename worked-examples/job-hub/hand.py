"""What can be worked out without a mesh. mm, N, MPa."""
import math,cmath
from axi import lame
def solve(A,b):
    n=len(b); M=[r[:]+[v] for r,v in zip(A,b)]
    for i in range(n):
        p=max(range(i,n),key=lambda r:abs(M[r][i])); M[i],M[p]=M[p],M[i]
        for r in range(n):
            if r!=i: k=M[r][i]/M[i][i]; M[r]=[x-k*y for x,y in zip(M[r],M[i])]
    return [M[i][n]/M[i][i] for i in range(n)]
def corner(nu=.3):
    """How fast the pressure grows towards the end of a hub with a square edge on a long shaft of the same steel, without friction: p ~ r**(s - 1). So near the edge the round shaft is a half plane and the hub a
    quarter plane. In each, Airy's function is r**(s+1) (a cos(s+1)t + b sin(s+1)t + c cos(s-1)t + e sin(s-1)t) (M. L. Williams, J. Appl. Mech. 19, 1952). The free side carries nothing, the pressed side no shear;
    the two sides share one pressure and do not part. Movements by Muskhelishvili's formula. Our own solution from these conditions; it gives s - 1 = -0.226 for any Poisson's ratio."""
    k=3-4*nu
    def across(s,phi):
        S,D=s+1,s-1; f=lambda t:[math.cos(S*t),math.sin(S*t),math.cos(D*t),math.sin(D*t)]; g=lambda t:[-S*math.sin(S*t),S*math.cos(S*t),-D*math.sin(D*t),D*math.cos(D*t)]
        a,b,c,e=solve([g(0),f(phi),g(phi),[s*S*v for v in f(0)]],[0,0,0,-1.]); A,B=complex(c,-e),complex(a,-b)
        return (k*A-(s*A).conjugate()-(S*B).conjugate()).imag                  # across the joint, at r = 1, t = 0
    F=lambda s:across(s,math.pi/2)+across(s,math.pi); lo,hi=.6,.95; assert F(lo)*F(hi)<0
    for _ in range(60):
        m=(lo+hi)/2
        if F(lo)*F(m)<=0: hi=m
        else: lo=m
    return lo-1
def torque(p,d,L,mu): return mu*p*math.pi*d*L*d/2/1e6                           # kN m
if __name__=='__main__':
    print('pressure grows towards the edge as r ** %.4f'%corner())
    d,D,L,mu,E=60.,110.,60.,.14,210000.
    loss=.4*(6.3+4)/1000                                                      # mm on the diameter: DIN 7190-1:2017, 0.4 times both roughnesses Rz
    for name,lo,hi in (('H7/s6',53-30,72),('H7/t6',66-30,85),('H7/u6',87-30,106)):
        for w,x in (('loosest',lo/1000),('tightest',hi/1000)):
            p,h,v=lame(d,D,x-loss,E); print('%s %s: interference %.1f um, %.1f after smoothing; pressure %.1f, hoop %.1f, von Mises at the bore %.1f MPa; slips at %.2f kN m'%(name,w,x*1000,(x-loss)*1000,p,h,v,torque(p,d,L,mu)))
