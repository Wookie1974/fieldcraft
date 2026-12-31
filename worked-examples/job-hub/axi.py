"""A hub shrunk on a round shaft, as a slice through the axis (axisymmetric; x is the radius, y runs along the axis). mm, t, s, N, MPa.
The interference is a temperature: the hub's material shrinks round the axis only (its expansion along the axis is zero), so no false force along the shaft comes with it."""
import sys,os,math; HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE+'/..')
from fc import run
def grade(a,b,h,q=1.25,big=1e9):
    """points from a to b: steps h at both ends, growing by q towards the middle, at most big"""
    s=[h]; L=(b-a)/2
    while sum(s)<L: s.append(min(s[-1]*q,big))
    k=L/sum(s); x=[a]
    for v in s+s[::-1]: x.append(x[-1]+v*k)
    x[-1]=b; return x
def one(a,b,h,q=1.25,big=1e9):
    """the same with the fine end at b only"""
    s=[h]
    while sum(s)<b-a: s.append(min(s[-1]*q,big))
    k=(b-a)/sum(s); x=[b]
    for v in s: x.append(x[-1]-v*k)
    x[-1]=a; return x[::-1]
class Axi:
    def __init__(s): s.c=[("model.units",{"system":"mm-t-s-N-MPa"})]; s.n=s.e=0; s.x={}; s.parts={}
    def part(s,name,R,Y,keep=lambda x,y:True):
        """linear quadrilaterals (contact in a slice takes no others yet) over the radii R and the heights Y"""
        N={}
        def nd(i,j):
            if (i,j) not in N: s.n+=1; N[i,j]=s.n; s.x[s.n]=(R[i],Y[j]); s.c.append(("mesh.node.add",{"label":s.n,"xyz":[*s.x[s.n],0.]}))
            return N[i,j]
        E={}
        for j in range(len(Y)-1):
            for i in range(len(R)-1):
                if not keep((R[i]+R[i+1])/2,(Y[j]+Y[j+1])/2): continue
                s.e+=1; E[i,j]=s.e
                s.c.append(("mesh.element.add",{"label":s.e,"kind":"quad4","nodes":[nd(i,j),nd(i+1,j),nd(i+1,j+1),nd(i,j+1)]}))
        s.parts[name]=(N,E,R,Y); s.c.append(("model.set.create",{"name":name,"elements":list(E.values())})); return s
    def nodes(s,name,part,f):
        N=s.parts[part][0]; q=[l for l in N.values() if f(*s.x[l])]; assert q,name; s.c.append(("model.set.create",{"name":name,"nodes":q})); return q
    def skin(s,name,part,where):
        """element edges: 'out', 'in' (radius), 'top', 'bottom'; `where` picks by height"""
        N,E,R,Y=s.parts[part]; side,f=where; k={'bottom':1,'out':2,'top':3,'in':4}[side]
        ok=lambda i,j:{'bottom':j==0,'top':j==len(Y)-2,'in':i==0,'out':i==len(R)-2}[side] and f((Y[j]+Y[j+1])/2)
        q=[{"element":e,"edge":k} for (i,j),e in E.items() if ok(i,j)]; assert q,name; s.c.append(("model.set.create",{"name":name,"edges":q}))
    def material(s,name,E,nu,shrink=0.):
        s.c.append(("model.material.create",{"name":name,"elastic":{"type":"isotropic","young":E,"poisson":nu},"thermal":{"expansion":[shrink,0.,shrink],"reference_temperature":0.}}))
    def section(s,part,mat): s.c.append(("model.section.create",{"name":part,"set":part,"material":mat,"kind":{"type":"axisymmetric"}}))
    def hold(s,name,setname,v): s.c.append(("model.boundary_condition.create",{"name":name,"type":"displacement","target":{"set":setname},"values":list(v)+[None]*(6-len(v))}))
def lame(d,D,delta,E,L=None):
    """solid shaft d in a hub D, both steel, delta the interference on the diameter: pressure, hoop stress and von Mises stress at the bore, both ends free"""
    p=E*delta*(D*D-d*d)/(2*d*D*D); h=p*(D*D+d*d)/(D*D-d*d); return p,h,math.sqrt(h*h+h*p+p*p)
def fit(d,D,L,over,delta,E=210000.,nu=.3,h=1.,mu=0.,relief=0.):
    """hub of length L, 0 <= y <= L; the shaft sticks out by over = (below, above), thinner there by relief on the radius"""
    m=Axi(); Y=grade(0.,L,h,big=6*h if h<1 else 3.); lo,hi=over
    Ys=(one(-lo,0.,h)[:-1] if lo else [])+Y+([L-v for v in reversed(one(-hi,0.,h))][1:] if hi else [])
    R=one(0.,d/2-relief,h,1.4)+(grade(d/2-relief,d/2,h)[1:] if relief else []); m.part('shaft',R,Ys,lambda x,y:x<d/2-relief or 0<y<L); m.part('hub',[d/2+D/2-v for v in reversed(one(d/2,D/2,h,1.4))],Y)
    m.skin('shaft_skin','shaft',('out',lambda y:not relief or 0<y<L)); m.skin('bore','hub',('in',lambda y:True))
    m.material('shaft_steel',E,nu); m.material('hub_steel',E,nu,1e-5); m.section('shaft','shaft_steel'); m.section('hub','hub_steel')
    m.c.append(("model.load.create",{"name":"shrink","type":"temperature","target":{"set":"hub"},"value":-(delta/d)/1e-5}))
    m.c.append(("interaction.contact.pair",{"name":"fit","main":"shaft_skin","secondary":"bore",**({"friction":{"static":mu}} if mu else {})}))
    return m
