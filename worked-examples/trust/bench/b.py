"""published benchmarks on FieldCraft: every case takes the element kind and a number for the mesh"""
import sys,os,math; sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../..')); import fc
pi=math.pi
def run(c,t=900): return fc.run(c,timeout=t)
def units(s="m-kg-s-N-Pa",**k): return ("model.units",{"system":s,**k})
def sets(**k): return [("model.set.create",{"name":n,"geometry":[dict(zip(("body",w),(b,v)) if w else {"body":b}) for b,w,v in l]}) for n,l in k.items()]
def mat(E=None,nu=None,rho=None,n='M',**k): return ("model.material.create",{"name":n,**({"elastic":{"type":"isotropic","young":E,"poisson":nu}} if E else {}),**({"density":rho} if rho else {}),**k})
def sec(kind,f=None,s='all',m='M',n=None): return ("model.section.create",{"name":n or s,"set":s,"material":m,"kind":kind,**({"formulation":f} if f else {})})
def sym(n,pl,s=None): return ("model.boundary_condition.create",{"name":n,"type":"symmetry","target":{"set":s or n},"plane":pl})
def step(p,bc,ld,n='S'): return ("model.step.create",{"name":n,"procedure":p,"boundary_conditions":bc,"loads":ld})
IM={"incompatible_modes":True}; RED={"integration":"reduced"}
F={'hex8 IM':('hex8',IM),'hex20 R':('hex20',RED),'quad4 IM':('quad4',IM),'quad8 R':('quad8',RED)}
def el(k): return F.get(k,(k,None))
P2=('tri3','quad4','quad4 IM','tri6','quad8','quad8 R'); P3=('tet4','hex8','hex8 IM','wedge6','tet10','hex20','hex20 R')
def shell_grid(P,nu,nv,kind):
    c=[];N={}
    for i in range(nu+1):
        for j in range(nv+1): N[i,j]=len(N)+1; c.append(("mesh.node.add",{"label":N[i,j],"xyz":P(i/nu,j/nv)}))
    e=0
    for i in range(nu):
        for j in range(nv):
            q=[N[i,j],N[i+1,j],N[i+1,j+1],N[i,j+1]]; T=[q] if kind=='quad4' else ([q[:3],[q[0],q[2],q[3]]] if (i+j)%2 else [[q[0],q[1],q[3]],q[1:]])
            for t in T: e+=1; c.append(("mesh.element.add",{"label":e,"kind":kind,"nodes":t}))
    return c,N,list(range(1,e+1))
