"""An open steel tank, a cylinder on a base plate, in flat shells: full of water, or empty in the wind. mm, t, s, N, MPa. The wind blows from +x; the angle runs from there."""
import sys,os,math; HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE+'/..')
from fc import run,Mesh
R,H,T=5000.,8000.,6.; E,NU,FY=210e3,.3,235.; RHOW,G=1e-9,9810.                      # radius, height, wall; S235; water
RING=(150.,8.)                                                                      # flat ring at the top, outwards: width, thickness
Q=1.0e-3; IN=-.6                                                                    # wind pressure at the top of the tank 1.0 kN/m2; pressure inside an open tank, as a share of it
def cp(a,d=2*R/H): return -.54+.16*d+(.28+.04*d)*math.cos(a)+(1.04-.2*d)*math.cos(2*a)+(.36-.05*d)*math.cos(3*a)-(.14-.05*d)*math.cos(4*a)   # EN 1993-4-1, Annex C, one tank alone
def greiner(a): return -.55+.25*math.cos(a)+math.cos(2*a)+.45*math.cos(3*a)-.15*math.cos(4*a)                                      # Greiner's proposal for tanks, as printed by Tsavdaridis et al., eq. 3
class Tank:
    def __init__(s,n=180,m=36,ring=False,t=T,kind='S4',base=60.,grade=8.):
        """n elements round, m up, the lowest ones `base` high and growing"""
        M=s.m=Mesh(); s.t=t; s.n=n; z=[0.]; h=base
        while H-z[-1]>1.6*h: z.append(z[-1]+h); h=min(h*1.25,H/m*1.35)
        z.append(H); s.z=z; P=lambda a,q,r=R:(r*math.cos(a),r*math.sin(a),q); an=lambda i:2*math.pi*i/n
        s.col=[]
        for i in range(n): s.col.append([M.quad([P(an(i),z[k]),P(an(i+1),z[k]),P(an(i+1),z[k+1]),P(an(i),z[k+1])],'wall') for k in range(len(z)-1)])   # normals outwards: face 1 outside
        if ring:
            for i in range(n):
                for k in range(2): a0,a1=R+RING[0]*k/2,R+RING[0]*(k+1)/2; M.quad([P(an(i),H,a0),P(an(i+1),H,a0),P(an(i+1),H,a1),P(an(i),H,a1)],'ring')
        s.f='/tmp/tank_%d.inp'%os.getpid(); M.write(s.f); s.loads=[]
        near=lambda a,b:abs(a-b)<1e-6
        c=s.c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":s.f}),("model.set.create",{"name":"foot","nodes":[i+1 for i,q in enumerate(M.xyz) if near(q[2],0)]}),("model.set.create",{"name":"rim","nodes":[i+1 for i,q in enumerate(M.xyz) if near(q[2],H)]}),
            ("model.material.create",{"name":"S235","density":7.85e-9,"elastic":{"type":"isotropic","young":E,"poisson":NU}}),("model.section.create",{"name":"wall","set":"wall","material":"S235","kind":{"type":"shell","thickness":t}}),
            ("model.boundary_condition.create",{"name":"foot","type":"fixed","target":{"set":"foot"}})]
        if ring: c.append(("model.section.create",{"name":"ring","set":"ring","material":"S235","kind":{"type":"shell","thickness":RING[1]}}))
    def pressure(s,name,els,p,inside=False):
        """p pushes on the outer face (or on the inner one)"""
        s.c+=[("model.set.create",{"name":name,"faces":[{"element":e,"face":2 if inside else 1} for e in els]}),("model.load.create",{"name":name,"type":"pressure","set":name,"magnitude":p})]; s.loads.append(name)
    def water(s):
        s.c+=[("model.set.create",{"name":"wet","faces":[{"element":e,"face":2} for c in s.col for e in c]}),("model.load.create",{"name":"water","type":"hydrostatic_pressure","set":"wet","density":RHOW,"level":H,"gravity":G,"up":[0,0,1]})]; s.loads.append('water')
    def wind(s,q=Q,inner=IN,cp=cp):
        for i,c in enumerate(s.col[:s.n//2]): s.pressure('w%d'%i,c+s.col[s.n-1-i],q*(cp(2*math.pi*(i+.5)/s.n)-inner))
    def uniform(s,p): s.pressure('all',[e for c in s.col for e in c],p)
    def step(s,name,proc): s.c.append(("model.step.create",{"name":name,"procedure":proc,"boundary_conditions":["foot"],"loads":s.loads}))
    def solve(s,more):
        try: r=run(s.c+list(more))
        finally: os.remove(s.f)
        return r[len(s.c):]
if __name__=='__main__':
    import json
    print('wind coefficient in front %.3f, at the side %.3f, behind %.3f'%(cp(0),cp(math.pi/2),cp(math.pi)))
    a=Tank(); a.water(); a.step('Full',{"type":"static"}); r=a.solve([("solve.static",{"step":"Full"}),("results.reactions",{"step":"Full","sets":["foot"]})]); print(len(a.m.xyz)); [print(json.dumps(x)[:900]) for x in r]
    a=Tank(); a.uniform(1e-3); a.step('B',{"type":"buckle","modes":4}); r=a.solve([("solve.buckle",{"step":"B"})]); print(json.dumps(r)[:1500])
