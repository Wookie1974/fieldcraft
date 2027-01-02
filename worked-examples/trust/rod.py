"""A rod that only pulls, with what today's FieldCraft has: a spring to the ground holds a small nut, and the nut only touches the plate. Exact cases."""
import sys,os; sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'..')); from fc import run
import math
STIFF=2.1e8                                 # the plate and the nut hardly bend
class Plate:
    """a square plate a x a x t resting on nothing; rods [(x,y,k)]; z up; the rods pull it down when it rises"""
    def __init__(s,a=200.,t=20.,n=4,rods=(),E=STIFF,nut=20.,h=10.):
        s.c=[("model.units",{"system":"mm-t-s-N-MPa"}),("mesh.block",{"body":"Plate","kind":"hex8","corners":[[x,y,z] for z in (0,t) for x,y in ((-a/2,-a/2),(a/2,-a/2),(a/2,a/2),(-a/2,a/2))],"divisions":[n,n,1],"faces":{"1":"low","2":"top"}})]; s.rods=rods; s.a,s.t=a,t
        for i,(x,y,k) in enumerate(rods): q=nut/2; s.c+=[("mesh.block",{"body":"Nut%d"%i,"kind":"hex8","corners":[[x+u,y+v,z] for z in (t,t+h) for u,v in ((-q,-q),(q,-q),(q,q),(-q,q))],"divisions":[1,1,1],"faces":{"1":"low","2":"top"},"merge":0})]
        B=["Plate"]+["Nut%d"%i for i in range(len(rods))]
        s.c+=[("model.set.create",{"name":"all","geometry":[{"body":b} for b in B]}),("model.set.create",{"name":"ptop","geometry":[{"body":"Plate","face":"top"}]}),("model.set.create",{"name":"plow","geometry":[{"body":"Plate","face":"low"}]}),("model.set.create",{"name":"plate","geometry":[{"body":"Plate"}]}),
              ("model.material.create",{"name":"M","elastic":{"type":"isotropic","young":E,"poisson":0.}}),("model.section.create",{"name":"s","set":"all","material":"M","kind":{"type":"solid"}})]; s.bc=[]; s.ld=[]
        for i,(x,y,k) in enumerate(rods):
            r="R%d"%i; s.c+=[("model.set.create",{"name":"n%d"%i,"geometry":[{"body":"Nut%d"%i}]}),("model.set.create",{"name":"nl%d"%i,"geometry":[{"body":"Nut%d"%i,"face":"low"}]}),("model.reference_point.create",{"name":r,"xyz":[x,y,t+h]}),("model.coupling.create",{"name":r,"reference_point":r,"set":"n%d"%i,"kind":"kinematic"}),
                ("model.boundary_condition.create",{"name":r,"type":"displacement","target":{"reference_point":r},"values":[0,0,None,0,0,0]}),("model.spring.create",{"name":"rod%d"%i,"type":"spring","stiffness":k,"first":{"reference_point":r},"direction":{"dof":3}}),("interaction.contact.pair",{"name":"c%d"%i,"main":"ptop","secondary":"nl%d"%i})]; s.bc.append(r)
    def point(s,x=0.,y=0.): s.c+=[("model.reference_point.create",{"name":"P","xyz":[x,y,s.t/2]}),("model.coupling.create",{"name":"P","reference_point":"P","set":"plate","kind":"kinematic"})]
def step(p,F,M=0.,**k):
    p.c+=[("model.load.create",{"name":"F","type":"force","target":{"reference_point":"P"},"vector":[0,0,F]})]+([("model.load.create",{"name":"M","type":"moment","target":{"reference_point":"P"},"vector":[0,M,0]})] if M else []); n=len(p.c)
    st={"name":"S","procedure":{"type":"nonlinear_static","nonlinear_geometry":False,"max_iterations":60,"initial_increment":.25,"max_increment":.25,**k},"boundary_conditions":p.bc,"loads":["F"]+(["M"] if M else [])}
    r=run(p.c+[("model.step.create",st),("solve.nonlinear",{"step":"S"})],timeout=100)[n+1]; d={x['name']:x['displacement'] for x in r['reference_points']}; return d,[-a[2]*d["R%d"%i][2] for i,a in enumerate(p.rods)],r
def guided(p,free): p.c.append(("model.boundary_condition.create",{"name":"P","type":"displacement","target":{"reference_point":"P"},"values":free})); p.bc.append("P")
def one(F,k=1000.,k0=10.,**o):
    p=Plate(n=2,rods=[(0.,0.,k)]); p.point(); guided(p,[0,0,None,0,0,0]); p.c.append(("model.spring.create",{"name":"soft","type":"spring","stiffness":k0,"first":{"reference_point":"P"},"direction":{"dof":3}})); d,T,r=step(p,F,**o); return d["P"][2],-T[0],r
def four(F,M,k=1000.,k0=200.,b=80.):
    R=[(sx*b,sy*b,k) for sx in (-1,1) for sy in (-1,1)]; p=Plate(n=5,rods=R,nut=2.); p.point(); guided(p,[0,0,None,0,None,0]); p.c+=[("model.spring.create",{"name":"sz","type":"spring","stiffness":4*k0,"first":{"reference_point":"P"},"direction":{"dof":3}}),("model.spring.create",{"name":"st","type":"spring","stiffness":4*k0*b*b,"first":{"reference_point":"P"},"direction":{"dof":5}})]
    d,T,r=step(p,F,M); return d["P"],[-t for t in T],r
def four_exact(F,M,k=1000.,k0=200.,b=80.):
    N=[(F/2+M/(2*b))/2,(F/2-M/(2*b))/2]; u=[n/(k0+k) if n>0 else n/k0 for n in N]; return (u[0]+u[1])/2,(u[0]-u[1])/(2*b),[max(0.,k*x) for x in u]
if __name__=='__main__':
    for F in (500.,-5.):
        u,T,r=one(F); e=F/1010 if F>0 else F/10; print('one rod, F %g: moves %.6f, exact %.6f; rod %.4f, exact %.4f; %d iterations'%(F,u,e,T,max(0,1000*e),r['iterations']),r['warnings'])
    for F,M in ((1000.,0.),(1000.,20000.),(1e-3,60000.),(-500.,60000.)):
        d,T,r=four(F,M); ez,et,eT=four_exact(F,M); print('four rods, F %g M %g: up %.6f exact %.6f; turns %.4e exact %.4e; rods %s exact %s; %d iterations'%(F,M,d[2],ez,d[4],et,['%.2f'%t for t in T],['%.2f'%t for t in eT],r['iterations']))
    for path,end in (([[0,0],[.25,1],[.75,-1],[1,1]],1),([[0,0],[.5,1],[1,-.01]],-.01)):
        u,T,r=one(500.,load_path=path); F=500*end; e=F/1010 if F>0 else F/10; print('there and back %s: moves %.6f, exact %.6f; rod %.4f exact %.4f'%(path,u,e,T,max(0,1000*e)))
