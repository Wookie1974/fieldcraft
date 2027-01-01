"""A pin pushed by a force on today's version: as it is (refused), held by a soft spring, and moved a hair first and then let go."""
from job import *
def one(label,pre=None,F=(SER,),n=24,**k):
    j=lug(n,**k)
    if pre: pre(j)
    N=push(j,F,False,30); t=time.time(); r=j.solve([("solve.nonlinear",{"step":q}) for q in N]+[("solve.probe",{"step":N[-1],"nodes":edge(j)})])
    print(label,'|',r[:260] if isinstance(r,str) else 'solves: pressure %.0f, beside %.1f'%(r[len(N)-1]['contacts'][0]['max_pressure']['value'],read(j,r[0],r[-1])[0]),'%.0f s'%(time.time()-t),flush=True)
def spring(K):
    def f(j):
        q=[c for c in j.c if c[0]=='model.set.create' and c[1]['name']=='core'][0][1]['nodes']
        j.c.append(("model.spring.create",{"name":"soft","type":"spring","stiffness":K/len(q),"first":{"set":"core"},"direction":{"dof":1}}))
    return f
def first(label,u,drop=True,F=SER,n=24,plastic=False,d0=40.,geo=False,mu=0.,inc=.1,**k):
    """the pin is first moved by u, then let go and pushed by the force"""
    j=lug(n,d0=d0,plastic=plastic,mu=mu,**k); j.step('A',j.bc+[j.hold('touch',(u,None,None),'core')],nonlinear_geometry=geo,max_iterations=30)
    j.c.append(("model.load.create",{"name":"F","type":"force","target":{"set":"core"},"vector":[F*250,0,0]})); j.step('B',j.bc,['F'],after='A',nonlinear_geometry=geo,max_iterations=30,initial_increment=inc,max_increments=400)
    t=time.time(); r=j.solve([("solve.nonlinear",{"step":q}) for q in 'AB']+[("solve.probe",{"step":"B","nodes":edge(j)}),("results.reactions",{"step":"B","sets":["weld"]})])
    print(label,'|',r[:330] if isinstance(r,str) else 'solves: pressure %.0f, beside %.1f, reaction %.1f'%(r[1]['contacts'][0]['max_pressure']['value'],read(j,r[1],r[2])[0],-4*r[3]['sets'][0]['force'][0]/1e3),'%.0f s'%(time.time()-t),flush=True)
if __name__=='__main__':
    one('as it is')
    for K in (1e2,1e3,1e4): one('soft spring, %g N/mm in all'%K,spring(K))
    for u in (.001,.01,.05): first('moved by %g mm first'%u,u)
    first('hole 36.5, 191 kN, yielding',.01,F=ED,plastic=True,d0=36.5,n=60)
    first('hole 40, 191 kN, yielding',.01,F=ED,plastic=True,n=60)
    first('the same, large displacements',.01,F=ED,plastic=True,geo=True,n=36)
    first('hole 40, friction 0.15',.01,mu=.15,n=36)
    first('the same, yielding: needs PR 2140',.01,mu=.15,n=36,plastic=True)
