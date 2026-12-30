"""An angle bracket of 6061-T6 with a 4 kg box, for transport on a truck. mm, t, s, N, MPa.
x away from the wall, y along the bracket, z up; the wall is x = 0. The angle is swept in one strip: down the wall leg, round the bend, out along the shelf."""
import sys,os,math; HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE+'/..')
from fc import run,Mesh
W,HB,LS,R=160.,120.,150.,10.; RHO,E,NU=2.70e-9,68300.,.33; G=9810.       # width, height of the wall leg, length of the shelf (both from the outer faces), inner radius
MB,CG=4e-3,70.; BOX=(120.,100.,100.)                                     # the box: mass, its centre above the shelf's top, size x, y, z
BOLT_Y,BOLT_Z=(30.,130.),(40.,100.); FOOT_X,FOOT_Y=(40.,130.),(30.,130.); PAD=6.   # bolts in the wall leg, height above the shelf's underside; feet of the box; half the side of the square pad under a washer
MIL=[[5,.015],[40,.015],[500,.00015]]                                    # MIL-STD-810H, Table 514.8C-I, vertical, g2/Hz
def cuts(L,marks,h):
    p=sorted({0.,L}|{round(m+s*PAD,6) for m in marks for s in (-1,1)}); o=[p[0]]
    for a,b in zip(p,p[1:]): n=max(1,round((b-a)/h)); o+=[a+(b-a)*(i+1)/n for i in range(n)]
    return o
class Bracket:
    def __init__(s,t=5.,h=8.,nt=2,cg=CG,mass=MB,inertia=True,boltz=BOLT_Z):
        s.t=t; m=s.m=Mesh(); a=R+t; L1=HB-a; arc=R*math.pi/2; L2=LS-a; s.bend=(L1,L1+arc)
        def P(u,v,w):                                                      # u along the strip, v = y, w from the outer face (0) to the inner (t)
            if u<=L1: return (w,v,HB-u)
            if u>=L1+arc: return (a+u-L1-arc,v,w)
            q=(u-L1)/R; r=a-w; return (a-r*math.cos(q),v,a-r*math.sin(q))
        U=cuts(L1,[HB-z for z in boltz],h)[:-1]; nb=max(4,round(arc/h*2)); U+=[L1+arc*i/nb for i in range(nb)]; U+=[L1+arc+x for x in cuts(L2,[x-a for x in FOOT_X],h)]
        s.H=m.hexes(P,U,cuts(W,BOLT_Y,h),[t*i/nt for i in range(nt+1)],'bracket')
        near=lambda c,q:abs(c-q)<PAD+1e-6; e6=1e-6
        s.bolts=[i+1 for i,(x,y,z) in enumerate(m.xyz) if x<t+e6 and z>a-e6 and any(near(z,c) for c in boltz) and any(near(y,c) for c in BOLT_Y)]
        s.feet=[i+1 for i,(x,y,z) in enumerate(m.xyz) if abs(z-t)<e6 and x>a-e6 and any(near(x,c) for c in FOOT_X) and any(near(y,c) for c in BOLT_Y)]
        c=s.c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":s.file()}),("model.set.create",{"name":"bolts","nodes":s.bolts}),("model.set.create",{"name":"feet","nodes":s.feet}),
          ("model.material.create",{"name":"Al6061","density":RHO,"elastic":{"type":"isotropic","young":E,"poisson":NU}}),("model.section.create",{"name":"s","set":"bracket","material":"Al6061","kind":{"type":"solid"}}),
          ("model.reference_point.create",{"name":"box","xyz":[sum(FOOT_X)/2,W/2,t+cg],"label":900001}),("model.coupling.create",{"name":"k","reference_point":"box","set":"feet","kind":"distributing"}),
          ("model.boundary_condition.create",{"name":"bolted","type":"displacement","target":{"set":"bolts"},"values":[0,0,0,None,None,None]})]
        bx,by,bz=BOX; I=[mass*(by*by+bz*bz)/12,mass*(bx*bx+bz*bz)/12,mass*(bx*bx+by*by)/12,0,0,0]
        if mass: c.append(("model.mass.create",{"name":"box","target":{"reference_point":"box"},"mass":mass,**({"inertia":I} if inertia else {})}))
    def file(s): s.f='/tmp/truck_%d.inp'%os.getpid(); s.m.write(s.f); return s.f
    def step(s,name,proc,loads=()): s.c.append(("model.step.create",{"name":name,"procedure":proc,"boundary_conditions":["bolted"],"loads":list(loads)}))
    def gravity(s,name,v): s.c.append(("model.load.create",{"name":name,"type":"gravity","acceleration":v}))
    def solve(s,more):
        try: r=run(s.c+list(more))
        finally: os.remove(s.f)
        return r[len(s.c):]
if __name__=='__main__':
    b=Bracket(); b.gravity('g',[0,0,-G]); b.step('Weight',{"type":"static"},['g']); b.step('Modes',{"type":"frequency","modes":12})
    r=b.solve([("solve.static",{"step":"Weight"}),("solve.frequency",{"step":"Modes"}),("solve.psd",{"step":"Modes","direction":[0,0,1],"damping":.03,"psd":[[f,'%g G²/Hz'%g] for f,g in MIL],"nodes":[b.feet[0]]})]); import json
    print(len(b.m.xyz),'nodes',b.m.n,'elements'); [print(json.dumps(x,ensure_ascii=False)[:3500],'\n') for x in r]
