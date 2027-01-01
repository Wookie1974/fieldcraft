"""The critical moment of an I beam from FieldCraft's buckling step, in shells, beside the formula: end supports that hold the section upright and let it bend and warp (a fork), moment at one end or both. Plates only, no root fillets, so the formula gets the same section."""
import sys,os; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))+'/..'); from fc import run,Mesh
from member import *
def beam(h,b,tw,tf,L,psi,nf=8,nw=10,nl=40):
    H=h-tf; m=Mesh(); Z=[L*i/nl for i in range(nl+1)]
    for s in (-1,1): m.grid([[(x*b/nf-b/2,s*H/2,z) for z in Z] for x in range(nf+1)],'top' if s>0 else 'bottom')
    m.grid([[(0.,-H/2+H*y/nw,z) for z in Z] for y in range(nw+1)],'web'); f='/tmp/tip_%d.inp'%os.getpid(); m.write(f)
    q=I(h,b,tw,tf); w=lambda y,x:0
    c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":f}),("model.material.create",{"name":"M","elastic":{"type":"isotropic","young":E,"poisson":E/2/G-1}})]
    c+=[("model.section.create",{"name":p,"set":p,"material":"M","kind":{"type":"shell","thickness":t}}) for p,t in (('top',tf),('bottom',tf),('web',tw))]
    N=lambda f: [i+1 for i,p in enumerate(m.xyz) if f(*p)]
    near=lambda a,b: abs(a-b)<1e-3
    # the fork: web and flanges cannot move sideways at the ends; the middle of the web carries the weight; one point holds the beam lengthwise
    sets={'side':N(lambda x,y,z:(near(z,0) or near(z,L)) and near(x,0)),'up':N(lambda x,y,z:(near(z,0) or near(z,L)) and near(x,0)),'long':N(lambda x,y,z:near(z,L/2) and near(x,0) and near(y,0))}
    c+=[("model.set.create",{"name":n,"nodes":v}) for n,v in sets.items()]
    c+=[("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":n},"values":v+[None]*3}) for n,v in (('side',[0,None,None]),('up',[None,0,None]),('long',[None,None,0]))]
    # the moment as forces along the beam that grow with the height, as bending does
    bc=['side','up','long']; loads=[]
    Ie=2*(b*tf*(H/2)**2)+tw*H**3/12
    for end,M in ((0.,1e6),(L,-psi*1e6)):
        if not M: continue
        F={}
        for p,t,line in [('top',tf,[(x*b/nf-b/2,H/2) for x in range(nf+1)]),('bottom',tf,[(x*b/nf-b/2,-H/2) for x in range(nf+1)]),('web',tw,[(0.,-H/2+H*y/nw) for y in range(nw+1)])]:
            for (x0,y0),(x1,y1) in zip(line,line[1:]):
                l=math.hypot(x1-x0,y1-y0)*t; s0,s1=M*y0/Ie,M*y1/Ie
                for (x,y),v in (((x0,y0),l*(2*s0+s1)/6),((x1,y1),l*(s0+2*s1)/6)): i=m.node((x,y,end)); F[i]=F.get(i,0)+v
        for i,v in F.items():
            if abs(v)>1e-9: n='f%d'%i; c+=[("model.set.create",{"name":n,"nodes":[i]}),("model.load.create",{"name":n,"type":"force","target":{"set":n},"vector":[0,0,v]})]; loads.append(n)
    c+=[("model.step.create",{"name":"B","procedure":{"type":"buckle","modes":2},"boundary_conditions":bc,"loads":loads}),("solve.buckle",{"step":"B"})]
    r=run(c)[-1]; os.remove(f); return r,q
if __name__=='__main__':
    for L,psi in ((3800,0.),(5275,0.),(3800,1.),(3800,.5),(8000,1.)):
        for k in (1,2):   # elements 50 and 25 mm long, 8 and 16 across a flange
            r,q=beam(500,200,10.2,16,L,psi,8*k,10*k,round(L/50)*k); q.It=2*200*16**3/3+(484*10.2**3)/3; f=[x['load_factor'] for x in r['modes']][0]*1e6; h=Mcr(q,L,C1(psi))
            print('IPE 500 in plates, %g mm, smaller end moment %.2f of the larger: FieldCraft %.0f kNm, formula %.0f (%+.1f %%)'%(L,psi,abs(f)/1e6,h/1e6,100*(abs(f)/h-1)),flush=True)
