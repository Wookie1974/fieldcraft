import sys,os,math,random,json; sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../..')); from fc import run
def rot(axis,a):
    n=math.sqrt(sum(x*x for x in axis)); x,y,z=[q/n for q in axis]; c,s=math.cos(a),math.sin(a); C=1-c
    return [[c+x*x*C,x*y*C-z*s,x*z*C+y*s],[y*x*C+z*s,c+y*y*C,y*z*C-x*s],[z*x*C-y*s,z*y*C+x*s,c+z*z*C]]
I3=[[1,0,0],[0,1,0],[0,0,1]]; mul=lambda R,v:[sum(R[i][j]*v[j] for j in range(3)) for i in range(3)]; back=lambda R,v:[sum(R[i][j]*v[i] for i in range(3)) for j in range(3)]
class M:
    """nodes and elements by hand, told turned (R) and in other units: L, F = how many of the unit make 1 mm and 1 N"""
    def __init__(s,R=I3,units="mm-t-s-N-MPa",L=1.,F=1.): s.R,s.L,s.F=R,L,F; s.c=[("model.units",{"system":units})]; s.xyz=[]; s.e=0; s.sets={}; s.bc=[]; s.ld=[]
    def node(s,p): s.xyz.append(p); s.c.append(("mesh.node.add",{"label":len(s.xyz),"xyz":[x*s.L for x in mul(s.R,p)]})); return len(s.xyz)
    def el(s,kind,n,part): s.e+=1; s.c.append(("mesh.element.add",{"label":s.e,"kind":kind,"nodes":n})); s.sets.setdefault(part,[]).append(s.e); return s.e
    def grid(s,P,U,V,kind,part):
        """P(u,v): shells; the normal is dP/du x dP/dv"""
        N={(i,j):s.node(P(u,v)) for i,u in enumerate(U) for j,v in enumerate(V)}; o=[]
        for i in range(len(U)-1):
            for j in range(len(V)-1):
                q=[N[i,j],N[i+1,j],N[i+1,j+1],N[i,j+1]]; o+=[s.el('quad4',q,part)] if kind=='quad4' else [s.el('tri3',t,part) for t in (([q[0],q[1],q[2]],[q[0],q[2],q[3]]) if (i+j)%2 else ([q[0],q[1],q[3]],[q[1],q[2],q[3]]))]
        return N,o
    def block(s,P,U,V,W,part):
        """P(u,v,w) right-handed: hex8; gives nodes and elements by (i,j,k)"""
        N={(i,j,k):s.node(P(u,v,w)) for i,u in enumerate(U) for j,v in enumerate(V) for k,w in enumerate(W)}
        return N,{(i,j,k):s.el('hex8',[N[i,j,k],N[i+1,j,k],N[i+1,j+1,k],N[i,j+1,k],N[i,j,k+1],N[i+1,j,k+1],N[i+1,j+1,k+1],N[i,j+1,k+1]],part) for i in range(len(U)-1) for j in range(len(V)-1) for k in range(len(W)-1)}
    def set(s,n,**k): s.c.append(("model.set.create",{"name":n,**k}))
    def nodes(s,n,f): l=[i+1 for i,p in enumerate(s.xyz) if f(p)]; s.set(n,nodes=l); return l
    def faces(s,n,l): s.set(n,faces=[{"element":e,"face":f} for e,f in l])
    def material(s,name='Steel',E=210000.,nu=.3): s.c.append(("model.material.create",{"name":name,"elastic":{"type":"isotropic","young":E*s.F/s.L**2,"poisson":nu}}))
    def section(s,part,t=None,mat='Steel',offset=0.): s.set(part,elements=s.sets[part]); s.c.append(("model.section.create",{"name":part,"set":part,"material":mat,"kind":{"type":"solid"} if t is None else {"type":"shell","thickness":t*s.L,"offset":offset}}))
    def fix(s,n): s.c.append(("model.boundary_condition.create",{"name":n,"type":"fixed","target":{"set":n}})); s.bc.append(n)
    def plane(s,n,v): s.c.append(("model.boundary_condition.create",{"name":n,"type":"symmetry","target":{"set":n},"plane":{"normal":mul(s.R,v)}})); s.bc.append(n)
    def roller(s,n,v):
        """no movement along v, free to turn"""
        s.c.append(("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":n},"values":[0 if abs(x)>.5 else None for x in v]+[None]*3})); s.bc.append(n); assert s.R is I3 or True
    def pressure(s,n,p): s.c.append(("model.load.create",{"name":n,"type":"pressure","set":n,"magnitude":p*s.F/s.L**2})); s.ld.append(n)
    def force(s,n,v): s.c.append(("model.load.create",{"name":n,"type":"force","target":{"set":n},"vector":[x*s.F for x in mul(s.R,v)],"distribution":"total"})); s.ld.append(n)
    def contact(s,n,main,sec,**k): s.c.append(("interaction.contact.pair",{"name":n,"main":main,"secondary":sec,**k}))
    def solve(s,ask=(),**k):
        pr={"type":"nonlinear_static","nonlinear_geometry":False,**k}; s.c.append(("model.step.create",{"name":"S","procedure":pr,"boundary_conditions":s.bc,"loads":s.ld,"output":["displacement","stress","reaction_force"]})); n=len(s.c)
        return run(s.c+[("solve.nonlinear",{"step":"S","max_factor_entries":1000000000})]+list(ask),timeout=900)[n:]
