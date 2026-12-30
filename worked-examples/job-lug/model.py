"""Plates with a hole on a pin, in linear hexahedra with incompatible modes. A quarter: y >= 0 and z >= 0 are kept. mm, t, s, N, MPa.
x is the direction of the pull. Every plate has its hole round the origin; `way` is +1 when its free end points to +x, -1 when it points to -x."""
import sys,os,math; HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE+'/..')
from fc import run,Mesh
def seg(a,b,n,q=1.):
    """n steps from a to b, the last one q times the first"""
    r=q**(1/(n-1)) if n>1 else 1.; w=[r**i for i in range(n)]; s=sum(w); o=[a]
    for v in w: o.append(o[-1]+(b-a)*v/s)
    o[-1]=b; return o
class Joint:
    def __init__(s): s.m=Mesh(tol=1e-4); s.c=[]; s.part={}; s.off={}; s.sets=[]; s.con=[]
    def _hex(s,part,P,U,V,W):
        o=1000.*(len(s.off)+1) if part not in s.off else s.off[part]; s.off[part]=o
        H=s.m.hexes(lambda u,v,w:(lambda q:(q[0],q[1],q[2]+o))(P(u,v,w)),U,V,W,part,False); s.part.setdefault(part,[]).extend(H); return H
    def plate(s,part,way,z0,z1,d0,half,end,back,corner=0.,round_=False,n=(10,36),nz=2,nb=8):
        """half: half the width; end: from the hole's centre to the free end; back: to the other end; corner: size of the cut corner, or round_"""
        R=d0/2; pts=[(end,0.)]
        if round_: pts=None
        else: pts+=[(end,half-corner),(end-corner,half)] if corner else [(end,half)]
        def rho(a):                                                            # the outline along the ray at angle a from the free end
            c,q=math.cos(a),math.sin(a); L=[]
            if round_:
                if a<=math.pi/2: return end if abs(end-half)<1e-9 else 1/math.hypot(c/end,q/half)
            elif c>1e-12: L.append(end/c)
            if corner and c+q>1e-12: L.append((end+half-corner)/(c+q))
            if q>1e-12: L.append(half/q)
            if c<-1e-12: L.append(-half/c)
            return min(L)
        br=sorted({0.,math.pi/2,math.pi*3/4,math.pi}|({math.atan2(half-corner,end),math.atan2(half,end-corner)} if corner else set() if round_ else {math.atan2(half,end)}))
        A=[0.]
        for a,b in zip(br,br[1:]): A+=seg(a,b,max(1,round(n[1]*(b-a)/math.pi)))[1:]
        U=seg(0.,1.,n[0],6.); Z=[z0+(z1-z0)*i/nz for i in range(nz+1)]
        def P(u,a,w): r=R+(rho(a)-R)*u; return (way*r*math.cos(a),r*math.sin(a),w)
        o=(lambda P:P) if way>0 else (lambda P:lambda u,a,w:P(u,math.pi-a,w)); V=A if way>0 else [math.pi-a for a in reversed(A)]
        H=s._hex(part,(lambda u,v,w:P(u,v,w)) if way>0 else (lambda u,v,w:P(u,math.pi-v,w)),U,V,Z)
        s.hole=getattr(s,'hole',{}); s.hole[part]=[{"element":e,"face":6} for (i,j,k),e in H if i==0]
        Y=[rho(a)*math.sin(a) for a in A if a>=math.pi*3/4-1e-9][::-1]          # nodes of the ring's straight back edge
        X=seg(half,back,nb,2.); G=(lambda u,v,w:(-way*u,v,w)); 
        if way>0: X=[-x for x in reversed(X)]; G=lambda u,v,w:(u,v,w)
        s._hex(part,G,X,Y,Z)
    def pin(s,d,z1,shift,Z,n=(5,36),part='pin'):
        """a round bar from z = 0; shift moves it along x; Z its lines along the axis; a square core and a ring"""
        r=d/2; q=.5*r; A=seg(0.,math.pi,n[1]); k=n[1]//4
        def edge(a): c,t=math.cos(a),math.sin(a); f=q/max(abs(c),abs(t)); return f*c,f*t
        def P(u,a,w): e=edge(a); return (shift+e[0]+(r*math.cos(a)-e[0])*u,e[1]+(r*math.sin(a)-e[1])*u,w)
        H=s._hex(part,P,seg(0.,1.,n[0],.4),A,Z); s.skin=[({"element":e,"face":4},i_,j,kk) for (i_,j,kk),e in H if i_==n[0]-1]
        tn=lambda i,N:q*math.tan(math.pi/4*(2*i/N-1))                           # the core's nodes match the ring's
        s._hex(part,lambda u,v,w:(shift+u,v,w),[tn(i,2*k) for i in range(2*k+1)],[q*math.tan(math.pi/4*i/k) for i in range(k+1)],Z)
    def finish(s):
        z=s.m.xyz; back={}; 
        for p,o in s.off.items(): back[p]=o
        s.owner=[max((o,p) for p,o in s.off.items() if q[2]>=o-1.)[1] for q in z]; s.m.xyz=[(q[0],q[1],q[2]-s.off[p]) for q,p in zip(z,s.owner)]
        s.f='/tmp/lug_%d.inp'%os.getpid(); s.m.write(s.f); s.c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":s.f})]+s.c; return s
    def nodes(s,name,f,part=None): q=[i+1 for i,x in enumerate(s.m.xyz) if (part is None or s.owner[i]==part) and f(*x)]; assert q,name; s.c.append(("model.set.create",{"name":name,"nodes":q})); return q
    def faces(s,name,F): assert F,name; s.c.append(("model.set.create",{"name":name,"faces":F}))
    def steel(s,name,E,curve=None): s.c.append(("model.material.create",{"name":name,"elastic":{"type":"isotropic","young":E,"poisson":.3},**({"plastic":{"type":"table","points":[{"stress":a,"strain":b} for b,a in curve]}} if curve else {})}))
    def section(s,part,mat): s.c.append(("model.section.create",{"name":part,"set":part,"material":mat,"kind":{"type":"solid"},"formulation":{"incompatible_modes":True}}))
    def hold(s,name,v,set_=None): s.c.append(("model.boundary_condition.create",{"name":name,"type":"displacement","target":{"set":set_ or name},"values":list(v)+[None]*3})); return name
    def contact(s,name,main,secondary,mu=0.): s.c.append(("interaction.contact.pair",{"name":name,"main":main,"secondary":secondary,**({"friction":{"static":mu}} if mu else {})}))
    def step(s,name,bc,loads=(),after=None,**k): s.c.append(("model.step.create",{"name":name,"procedure":{"type":"nonlinear_static",**({"continues_from":after} if after else {}),**k},"boundary_conditions":bc,"loads":list(loads)}))
    def solve(s,more,timeout=3000):
        try: return run(s.c+list(more),timeout=timeout)[len(s.c):]
        except SystemExit as e: t=str(e); i=t.find('error:'); return ' '.join(t[i:].split())[:420]
        finally: os.path.exists(s.f) and os.remove(s.f)
def volume(s):
    """of each part, from its hexahedra; a check on the mesh"""
    out={}
    for (k,p),els in s.m.el.items():
        for l,n in els:
            X=[s.m.xyz[i-1] for i in n]; v=0
            for a,b,c,d in ((0,1,2,6),(0,2,3,6),(0,3,7,6),(0,7,4,6),(0,4,5,6),(0,5,1,6)):
                q=[[X[j][i]-X[a][i] for i in range(3)] for j in (b,c,d)]; w=(q[0][0]*(q[1][1]*q[2][2]-q[1][2]*q[2][1])-q[0][1]*(q[1][0]*q[2][2]-q[1][2]*q[2][0])+q[0][2]*(q[1][0]*q[2][1]-q[1][1]*q[2][0]))/6; v+=w
                if w<=0: out['bad '+p]=out.get('bad '+p,0)+1
            out[p]=out.get(p,0)+v
    return {k:round(v,1) for k,v in out.items()}
