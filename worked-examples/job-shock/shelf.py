"""A steel shelf 130 x 100 mm, clamped along x = 0, that carries a device of 6 kg; half of it (y >= 0). The shock comes from below: seen from the shelf, everything is pushed down by mass times acceleration. mm, t, s, N, MPa."""
from sdof import *
from fc import Mesh
G=9806.65
def shelf(t,quadratic=True,nz=2,h=5.,mass=.006,steel=355.):
    m=Mesh(1e-4); X=[i*130/round(130/h) for i in range(round(130/h)+1)]; near=lambda v:min(X,key=lambda x:abs(x-v)); x0,x1=near(40.),near(100.); ny=round(50/h); yb=round(30/h)*50/ny
    S=m.hexes(lambda u,v,w:(u,v,w),X,[50*i/ny for i in range(ny+1)],[t*i/nz for i in range(nz+1)],'shelf',quadratic); m.top=[e for (i,j,k),e in S if j==0 and k==nz-1 and X[i]<15+1e-6<=X[i+1]+2e-6 and X[i]>=10-1e-6][0]
    V=(x1-x0)*yb*80; m.hexes(lambda u,v,w:(u,v,w),[x for x in X if x0<=x<=x1],[50*i/ny for i in range(ny+1) if 50*i/ny<=yb+1e-9],[t+80*i/8 for i in range(9)],'device',quadratic)
    f='/tmp/shelf_%d.inp'%os.getpid(); m.write(f); c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":f})]; form={} if quadratic else {"formulation":{"incompatible_modes":True}}
    for n,E,nu,rho in (('shelf',210000.,.3,7.85e-9),('device',210000.,.3,mass/2/V)): c+=[("model.material.create",{"name":n,"elastic":{"type":"isotropic","young":E,"poisson":nu},"density":rho}),("model.section.create",{"name":n,"set":n,"material":n,"kind":{"type":"solid"},**form})]
    pick=lambda t_:[i+1 for i,x in enumerate(m.xyz) if t_(*x)]
    for n,q in (('root',pick(lambda x,y,z:x<1e-6)),('mid',pick(lambda x,y,z:y<1e-6)),('tip',pick(lambda x,y,z:x>130-1e-6 and y<1e-6 and z<1e-6)),('gauge',pick(lambda x,y,z:abs(x-15)<1e-6 and y<1e-6 and z>t-1e-6 and z<t+1e-6)),('top',pick(lambda x,y,z:abs((x0+x1)/2-x)<h/3 and y<1e-6 and abs(z-t-40)<1e-6))): assert q,n; c.append(("model.set.create",{"name":n,"nodes":q}))
    c+=[("model.boundary_condition.create",{"name":"clamp","type":"fixed","target":{"set":"root"}}),("model.boundary_condition.create",{"name":"sym","type":"displacement","target":{"set":"mid"},"values":[None,0,None,None,None,None]}),("model.load.create",{"name":"push","type":"gravity","acceleration":[0,0,-G]})]
    return m,c,f
BC=["clamp","sym"]
def modes(t,n=6,**k):
    m,c,f=shelf(t,**k); r=run(c+[("model.step.create",{"name":"M","procedure":{"type":"frequency","modes":n},"boundary_conditions":BC,"loads":[]}),("solve.frequency",{"step":"M"}),("model.step.create",{"name":"G","procedure":{"type":"static"},"boundary_conditions":BC,"loads":["push"]}),("solve.static",{"step":"G"}),("solve.probe",{"step":"G","set":"gauge","elements":[m.top]}),("solve.probe",{"step":"G","set":"tip"}),("results.reactions",{"step":"G","sets":["root"]})])
    return m,r
if __name__=='__main__':
    for t in (5.,8.):
        m,r=modes(t); q=[x for x in r if isinstance(x,dict) and isinstance(x.get("modes"),list) and x["modes"]][0]
        print('shelf %.0f mm, %d nodes'%(t,len(m.xyz))); 
        for w in q['modes'][:6]: print('  %.1f Hz'%w['frequency'],{k:v for k,v in w.items() if 'mass' in k or 'partic' in k})
        s=r[-3]['nodes'][0]; print('  1 g, static: stress along the shelf, 15 mm from the clamp %.3f MPa; tip %.5f mm; force at the clamp (half) %.2f N, moment %s'%(s['stress'][0],r[-2]['nodes'][0]['displacement'][2],r[-1]['sets'][0]['force'][2],r[-1]['sets'][0]['moment']))
