"""How the time step matters, and the pulse put on directly in an explicit step (linear hexahedra with one point, four through the thickness)."""
from shock import *
import time
def explicit(t,T=.02,nz=4):
    m,c,f=shelf(t,quadratic=False,nz=nz); c=[(a,b) if a!="model.load.create" else (a,{**b,"amplitude":"shock"}) for a,b in c]; i=next(i for i,(a,b) in enumerate(c) if a=="model.load.create")
    c=[(a,({**b,"formulation":{"integration":"reduced"}} if a=="model.section.create" else b)) for a,b in c]
    c.insert(i,("model.amplitude.create",{"name":"shock","type":"tabular","points":[{"time":TAU*i/200,"value":math.sin(math.pi*i/200)} for i in range(201)]}))
    r=run(c+[("model.step.create",{"name":"X","procedure":{"type":"explicit_dynamic","end_time":T,"history_interval":T/2000,"output_interval":T,"history_nodes":"tip","max_increments":5000000},"boundary_conditions":BC,"loads":["push"]}),("solve.explicit",{"step":"X","threads":6}),("solve.history",{"step":"X"})]); os.remove(f); return r[-2],r[-1]
if __name__=='__main__':
    for t in (5.,8.):
        m,r=modes(t,4); q=[x for x in r if isinstance(x,dict) and isinstance(x.get('modes'),list) and x['modes']][0]; Fs=q['total_mass']*G; b=by_modes(q,0.,2,q['total_mass']); f1=q['modes'][0]['frequency']
        for dt in (1e-3,5e-4,2e-4,1e-4,5e-5):
            F,_,rep=implicit(t,rayleigh(0.,f1,500.),dt,False); print('shelf %.0f mm, step %.2f ms (%.0f in a swing of the first mode, %.0f of the second): force %.3f times (the two exact modes %.3f)'%(t,dt*1e3,1/f1/dt,1/q['modes'][1]['frequency']/dt,max(map(abs,F))/Fs,max(map(abs,b))/Fs),flush=True)
        a=time.time(); s,h=explicit(t); F=[q_[2] for q_ in h['constraint_force']]; print('shelf %.0f mm, explicit with the pulse itself: %d increments, %.0f s, force %.3f times; energy balance %.2f %% %s'%(t,s['increments'],time.time()-a,max(map(abs,F))/Fs,s['energy_balance']*100,s['warnings']),flush=True)
