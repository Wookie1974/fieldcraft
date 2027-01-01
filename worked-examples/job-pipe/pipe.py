"""Shell elbows and beam pipes."""
import sys,os; H=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,H+'/..'); from fc import run
import math, hand
UMM=("model.units",{"system":"mm-t-s-N-MPa"}); UIN=("model.units",{"system":"in-lbf-s-psi"})
class Net:
    """nodes and elements by hand; quad4 rings along a line in the x-y plane"""
    def __init__(s): s.n=0; s.e=0; s.c=[]; s.sets={}; s.xyz={}
    def node(s,x,y,z): s.n+=1; s.xyz[s.n]=(x,y,z); s.c.append(("mesh.node.add",{"label":s.n,"xyz":[x,y,z]})); return s.n
    def el(s,kind,nodes,part): s.e+=1; s.c.append(("mesh.element.add",{"label":s.e,"kind":kind,"nodes":nodes})); s.sets.setdefault(part,[]).append(s.e); return s.e
    def tube(s,stations,r,na,part):
        """stations: (x,y,direction,part) at every element end and middle (2 n + 1 of them). First angle 0 points to the centre of the bend (left of the direction). Normals point out of the pipe."""
        R=[]
        for i,(x,y,t,_) in enumerate(stations):
            nx,ny=-math.sin(t),math.cos(t); ring=[]
            for j in range(2*na):
                a=math.pi*j/na
                ring.append(s.node(x+r*math.cos(a)*nx,y+r*math.cos(a)*ny,r*math.sin(a)))
            R.append(ring)
        for i in range(len(stations)-1):
            for j in range(2*na):
                k=(j+1)%(2*na); s.el('quad4',[R[i][j],R[i][k],R[i+1][k],R[i+1][j]],stations[i+1 if stations[i+1][3]==stations[i][3] or i%2==0 else i][3])
        return [[q for q in ring if q] for ring in (R[0],R[-1])],R
    def beams(s,pts,part,kind='beam2'):
        L=[p if isinstance(p,int) else s.node(*p) for p in pts]
        for a,b in zip(L,L[1:]): s.el('beam2',[a,b],part)
        return L
def bend(cx,cy,R,a0,n,part='elbow'):
    """stations round a bend from direction a0 to a0+90 deg, centre (cx,cy), n elements"""
    return [(cx+R*math.sin(a0+i/(2*n)*math.pi/2),cy-R*math.cos(a0+i/(2*n)*math.pi/2),a0+i/(2*n)*math.pi/2,part) for i in range(2*n+1)]
def straight(x,y,t,L,n,part,bias=1.):
    q=bias**(1/max(1,n-1)); w=[q**i for i in range(n)]; W=sum(w); o=[0.]
    for v in w: o+=[o[-1]+v*L/W/2,o[-1]+v*L/W]
    return [(x+u*math.cos(t),y+u*math.sin(t),t,part) for u in o]
def iso(name,E,nu,**k): return ("model.material.create",{"name":name,"elastic":{"type":"isotropic","young":E,"poisson":nu},**k})
def shell(part,t,mat='Steel'): return ("model.section.create",{"name":part,"set":part,"material":mat,"kind":{"type":"shell","thickness":t}})
def elsets(g): return [("model.set.create",{"name":k,"elements":v}) for k,v in g.sets.items()]
def ns(n,l): return ("model.set.create",{"name":n,"nodes":l})
def rigid(name,at,ring): return [("model.reference_point.create",{"name":name,"xyz":list(at)}),ns(name+'_ring',ring),("model.coupling.create",{"name":name,"reference_point":name,"set":name+'_ring',"kind":"kinematic","dofs":[1,2,3,4,5,6]})]
fix=lambda n,t:("model.boundary_condition.create",{"name":n,"type":"fixed","target":t})
def elbow(r,t,R,stub,tstub,E,nu,M,na=16,ne=12,ns_=8,units=UMM):
    """an elbow with a straight piece at each end, one end held, a moment M at the other that closes the bend; gives the reply, the net and the rings of the elbow"""
    g=Net(); st=straight(0,0,0,stub,ns_,'pipe',.1)[:-1]+bend(stub,R,R,0,ne)+[q for q in straight(stub+R,R,math.pi/2,stub,ns_,'pipe',10.)[1:]]
    (a,b),rings=g.tube(st,r,na,'x')
    c=[units,*g.c,*elsets(g),iso('Steel',E,nu),shell('pipe',tstub),shell('elbow',t),*rigid('A',(0,0,0),a),*rigid('B',(stub+R,R+stub,0),b),fix('fix',{"reference_point":"A"}),("model.load.create",{"name":"M","type":"moment","target":{"reference_point":"B"},"vector":[0,0,M]}),
       ("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":["fix"],"loads":["M"]}),("solve.static",{"step":"S"})]
    return g,c,rings,(2*ns_,2*ns_+2*ne)
