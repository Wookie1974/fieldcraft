"""A plate with a small hole, pulled: how much of the largest stress do n elements round the whole hole show? Elements about as long as they are wide. `round.py`, one minute."""
import sys,os,math; sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../..')); from fc import run,Mesh
A,W,T=5.,50.,.5
def solve(n,kind,turn=0.,grow=1.):
    """turn: 0 puts a corner of an element at the place of the largest stress, .5 the middle of a side; grow: length outwards against length round"""
    q=1+grow*2*math.pi/n; r=[A]
    while r[-1]*q<W*.55: r.append(r[-1]*q)
    k=len(r); r.append((r[-1]+W)/2 if k<3 or W/r[-1]>1.6 else W)
    if r[-1]<W: r.append(W)
    def P(u,v,w):
        a=2*math.pi*(u+turn/n); i=min(int(w),len(r)-2); R=r[i]+(r[i+1]-r[i])*(w-i); return (R*math.cos(a),R*math.sin(a),v*T)
    m=Mesh(); quad=kind=='hex20'; E=m.hexes(P,[i/n for i in range(n+1)],1,list(range(len(r))),'all',quadratic=quad); f='/tmp/round_%d.inp'%os.getpid(); m.write(f)
    N=lambda g:[i+1 for i,p in enumerate(m.xyz) if g(p)]; S=1.
    # the rim moves as the endless plate with a hole would move it (Kirsch, plane stress, nu 0.3, E 200000)
    nu,G=.3,2e5/2.6; kp=(3-nu)/(1+nu); c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":f}),("model.material.create",{"name":"M","elastic":{"type":"isotropic","young":2e5,"poisson":nu}}),("model.section.create",{"name":"s","set":"all","material":"M","kind":{"type":"solid"}}),("model.set.create",{"name":"z","nodes":N(lambda p:abs(p[2])<1e-6)}),("model.boundary_condition.create",{"name":"z","type":"displacement","target":{"set":"z"},"values":[None,None,0]+[None]*3})]; bc=['z']; seen={}
    for i in N(lambda p:abs(math.hypot(p[0],p[1])-W)<1e-4):
        x,y,z=m.xyz[i-1]; t=math.atan2(y,x); R=W; u=S*A/8/G*(R/A*(kp+1)*math.cos(t)+2*A/R*((1+kp)*math.cos(t)+math.cos(3*t))-2*A**3/R**3*math.cos(3*t)); v=S*A/8/G*(R/A*(kp-3)*math.sin(t)+2*A/R*((1-kp)*math.sin(t)+math.sin(3*t))-2*A**3/R**3*math.sin(3*t)); seen.setdefault((round(u,13),round(v,13)),[]).append(i)
    for j,((u,v),l) in enumerate(seen.items()): c+=[("model.set.create",{"name":"r%d"%j,"nodes":l}),("model.boundary_condition.create",{"name":"r%d"%j,"type":"displacement","target":{"set":"r%d"%j},"values":[u,v]+[None]*4})]; bc.append("r%d"%j)
    top=N(lambda p:math.hypot(p[0],p[1])<A+1e-4); c+=[("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":bc,"loads":[]}),("solve.static",{"step":"S"}),("solve.probe",{"step":"S","nodes":top})]; q=run(c)[-1]['nodes']; return max(x['stress'][0] for x in q)/S
if __name__=='__main__':
    for kind in ('hex20','hex8'):
        for n in ((6,8,10,12,16,24,32) if kind=='hex20' else (8,12,16,24,32,48,64,96)):
            c=0. if n%4==0 else .5; a=[solve(n,kind,turn,g) for turn in (c,.5-c) for g in (1.,2.)]          # c: a corner at the place of the largest stress
            print('%-5s %2d round the hole, percent of the exact stress: %.0f to %.0f (corner there %.0f, elements twice as long outwards %.0f; middle of a side there %.0f, %.0f)'%(kind,n,*[100*f(a)/3 for f in (min,max)],*[100*x/3 for x in a]),flush=True)
