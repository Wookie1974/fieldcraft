"""Step 2: more than the working pressure, in a nonlinear step with yielding (no hardening, the safe side)."""
from model import *
GEO=True     # large displacements, as the step starts
K=FY/math.sqrt(3)
def front(p):
    """radius up to which a closed tube yields: p = k (1 - c2/b2 + 2 ln c/a), k = yield/sqrt 3 (Hill, The Mathematical Theory of Plasticity, 1950, ch. V; exact for a wall that does not change its volume)"""
    f=lambda c: K*(1-c*c/B/B+2*math.log(c/A))-p
    lo,hi=A,B
    if f(lo)>0: return A
    if f(hi)<0: return B
    for _ in range(80):
        m=(lo+hi)/2; lo,hi=(m,hi) if f(m)<0 else (lo,m)
    return lo
def wall_hoop(r,p):
    """hoop stress in the wall while it is loaded"""
    c=front(p); e=lambda r: K*(c*c/B/B)*(1+B*B/r/r)
    return e(r) if r>=c else K*(1+c*c/B/B)-2*K*math.log(c/r)
def residual(r,p):
    k=p*A*A/(B*B-A*A); return wall_hoop(r,p)-k*(1+B*B/r/r)
def solve(n,top,path=None,kind='quad8',steps=.05,extra=(),out=("stress","plastic_strain"),r=R,t=T,hard=None):
    proc={"type":"nonlinear_static","nonlinear_geometry":GEO,"initial_increment":steps,"max_increment":steps,"min_increment":1e-5,"max_increments":400,**({"load_path":path} if path else {})}
    c=base(mesh(n,kind,r,t),hard or [(0,FY)])+[("model.load.create",{"name":"p","type":"pressure","set":"inside","magnitude":top}),
       ("model.step.create",{"name":"Over","procedure":proc,"boundary_conditions":["axis","flange"],"loads":["p"],"output":["displacement","reaction_force",*out]}),("solve.nonlinear",{"step":"Over"}),*extra]
    return run(c)
if __name__=='__main__':
    print('by hand, wall: starts to yield at %.1f MPa, is plastic all through at %.1f MPa'%(K*(1-A*A/B/B),2*K*math.log(B/A)))
    at=[[x,180,0] for x in (50,52.5,55,57.5,60,65,70)]
    for p in (100,120,130):
        for n in (4,8):
            try: r=solve(n,p,[[0,0],[.5,1],[1,0]],extra=[("solve.probe",{"step":"Over","at":at})])
            except SystemExit as e: print(p,n,str(e)[:250]); continue
            s=r[-2]; N=r[-1]['nodes']
            print(p,n,'front %.1f'%front(p),'residual hoop FC',['%.1f: %.1f'%(x['distance'] if 'distance' in x else 0,x['stress'][2]) for x in N],'hand',['%.1f'%residual(a[0],p) for a in at],'plastic %s'%s.get('max_plastic_strain'),s['warnings'][:3])
