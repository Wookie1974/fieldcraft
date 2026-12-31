"""A snap-fit hook of polycarbonate, after calculation example I of the maker's guide: 19 mm long, 9.5 wide, 3.28 thick at the root and half of that at the end, undercut 2.4, lead-in 30 degrees. Half of the width (z >= 0). mm, N, MPa.
x runs along the hook from its root, y is the way it bends back: the counterpart, a rounded steel edge, comes from the right and presses it down."""
import sys,os,math; HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE+'/..')
from fc import run,Mesh
L,B,H,U,ALPHA,ES,MU=19.,9.5,3.28,2.4,30.,1815.,.6
class Clip:
    def __init__(s,nx=24,ny=4,nz=3,hook=True,nh=(12,4),edge=True,r=1.,narc=24,gap=.05,wall=0.):
        m=s.m=Mesh(1e-4); s.gap=gap; Z=[B/2*i/nz for i in range(nz+1)]; low=lambda x:-H*(1-min(x,L)/2/L); s.lh=(U+gap)/math.tan(math.radians(ALPHA))*.86; s.skin=[]
        X=[L*i/nx for i in range(nx+1)]; cut=max(1,nx//5) if hook else 0
        for part,xs in (('clip',X[:nx+1-cut]),('hook',X[nx-cut:])):
            if len(xs)>1: m.hexes(lambda u,v,w:(u,low(u)*(1-v),w),xs,[i/ny for i in range(ny+1)],Z,part,False)
        if hook:
            XH=[L+s.lh*i/nh[0] for i in range(nh[0]+1)]; top=lambda x:(U+gap)-(x-L)*math.tan(math.radians(ALPHA))
            m.hexes(lambda u,v,w:(u,-H/2*(1-v),w),XH,[i/ny for i in range(ny+1)],Z,'hook',False)
            K=m.hexes(lambda u,v,w:(u,top(u)*v,w),XH,[i/nh[1] for i in range(nh[1]+1)],Z,'hook',False); s.skin=[{"element":e,"face":5} for (i,j,k),e in K if j==nh[1]-1]
        s.ring=[]; s.r=r
        if edge:                                                              # half a ring, its round side to the left and down; set just clear of the lead-in
            a=math.radians(ALPHA); yc=gap+r; s.xc=L+(U+gap-yc)/math.tan(a)+r/math.sin(a)+.002; O=1000.
            Q=m.hexes(lambda u,t,w:(s.xc+u*math.cos(t),yc+u*math.sin(t),w+O),[r/2,.75*r,r],[math.radians(150+150*i/narc) for i in range(narc+1)],Z,'edge',False); s.ring=[{"element":e,"face":4} for (i,j,k),e in Q if i==1]
        s.own=[z>500 for x,y,z in m.xyz]; m.xyz=[(x,y,z-(1000. if o else 0.)) for (x,y,z),o in zip(m.xyz,s.own)]
        s.f='/tmp/clip_%d.inp'%os.getpid(); m.write(s.f); s.c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":s.f})]; s.bc=[]
        for n,E,nu in (('clip',ES,.38),)+((('hook',ES,.38),) if hook else ())+((('edge',210000.,.3),) if edge else ()):
            s.c+=[("model.material.create",{"name":n,"elastic":{"type":"isotropic","young":E,"poisson":nu}}),("model.section.create",{"name":n,"set":n,"material":n,"kind":{"type":"solid"},"formulation":{"incompatible_modes":n=="clip"}})]   # the hook and the edge do not bend
        s.nodes('root',lambda x,y,z,o:not o and x<1e-6); s.nodes('sym',lambda x,y,z,o:z<1e-6); s.nodes('crest',lambda x,y,z,o:not o and abs(x-L)<1e-6 and abs(y)<1e-6); s.nodes('gauge',lambda x,y,z,o:not o and abs(y)<1e-6 and z<1e-6 and x<L+1e-6)
        s.hold('root',[0,0,0]); s.hold('sym',[None,None,0])
    def nodes(s,name,t):
        q=[i+1 for i,(p,o) in enumerate(zip(s.m.xyz,s.own)) if t(*p,o)]; assert q,name; s.c.append(("model.set.create",{"name":name,"nodes":q})); return q
    def hold(s,name,v,on=None): s.c.append(("model.boundary_condition.create",{"name":name,"type":"displacement","target":{"set":on or name},"values":list(v)+[None]*(6-len(v))})); s.bc.append(name)
    main="round"; pen=1.
    def contact(s,mu,travel):
        s.c+=[("model.set.create",{"name":"lead_in","faces":s.skin}),("model.set.create",{"name":"round","faces":s.ring}),("interaction.contact.pair",{"name":"slide","main":s.main,"secondary":"round" if s.main=="lead_in" else "lead_in","penalty_scale":s.pen,**({"friction":{"static":mu}} if mu else {})})]
        s.nodes('grip',lambda x,y,z,o:o and math.hypot(x-s.xc,y-s.gap-s.r)<s.r/2+1e-4); s.hold('grip',[-travel,0,None])
    def solve(s,extra):
        try: return run(s.c+extra)[len(s.c):]
        finally: os.path.exists(s.f) and os.remove(s.f)
def guide(E=ES,h=H,y=U,mu=MU,n=4000):
    """tapered beam, small movements: force, strain at the root, turn of the end; for a movement y of the end"""
    I=lambda x:B*(h*(1-x/2/L))**3/12; k=[(i+.5)*L/n for i in range(n)]; d=sum((L-x)**2/I(x) for x in k)*L/n/E; t=sum((L-x)/I(x) for x in k)*L/n/E; P=y/d; return P,6*P*L/(B*h*h)/E,P*t
def push(P,mu=MU,a=ALPHA): t=math.tan(math.radians(a)); return P*(mu+t)/(1-mu*t)
if __name__=='__main__':
    P,e,t=guide(); print('by hand: deflection force %.1f N, strain at the root %.2f %%, end turns %.1f degrees; push %.1f N by the guide; %.1f N with the lead-in turned by that'%(P,e*100,math.degrees(t),push(P),push(P,MU,ALPHA+math.degrees(t))))
    for nl in (False,True):
        for g in ((24,4,3),(48,8,5)):
            s=Clip(*g,hook=False,edge=False); s.nodes('end',lambda x,y,z,o:x>L-1e-6 and abs(y)<1e-6); s.hold('end',[None,-U,None])
            r=s.solve([("model.step.create",{"name":"S","procedure":{"type":"nonlinear_static","nonlinear_geometry":True,"initial_increment":.25} if nl else {"type":"static"},"boundary_conditions":s.bc,"loads":[]}),("solve.nonlinear" if nl else "solve.static",{"step":"S"}),("results.reactions",{"step":"S","sets":["end"]}),("solve.probe",{"step":"S","set":"gauge"})])
            q=[(s.m.xyz[n['node']-1][0],n['principal'][0]/ES*100) for n in r[-1]['nodes']]; print('%s step, mesh %s: force %.1f N; strain along the top, %% : %s'%('large movement' if nl else 'linear',g,-2*r[-2]['sets'][0]['force'][1],' '.join('%.1f mm %.2f;'%p for p in sorted(q) if p[0]<8)))
