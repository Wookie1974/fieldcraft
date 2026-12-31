"""The shelf under a half-sine shock of 30 g for 11 ms. shock.py [damping]: as a fraction of critical, in the two modes that matter"""
from shelf import *
A,TAU,T=30.,.011,.044
def rayleigh(z,f1,f2): w1,w2=2*math.pi*f1,2*math.pi*f2; return {"alpha":2*z*w1*w2/(w1+w2),"beta":2*z/(w1+w2)}
def implicit(t,damp,dt=1e-4,frames=True,**k):
    """force at the clamp and stress in the top element beside the gauge over the time, for 1 g put on at once, then superposed to the half-sine. A frame keeps one mean stress per element, so the stress is only used as a ratio to
    the still load's in the same element"""
    m,c,f=shelf(t,**k); N=round(T/dt); r=run(c+[("model.step.create",{"name":"S","procedure":{"type":"implicit_dynamic","end_time":T,"increment":dt*(1+1e-9),"history_interval":dt,"output_interval":dt if frames else T,"history_nodes":"tip","damping":damp},"output":["displacement","stress"],"boundary_conditions":BC,"loads":["push"]}),
        ("solve.implicit_dynamic",{"step":"S"}),("solve.history",{"step":"S"})]+([("solve.probe",{"step":"S","set":"gauge","elements":[m.top],"frame":i}) for i in range(N+1)] if frames else []))
    os.remove(f); n=N+1 if frames else 0; h=r[len(r)-n-1]; F=[q[2] for q in h['constraint_force']]; s=[q['elements'][0]['stress'][0] for q in r[len(r)-n:]] if n else None
    return superpose(F,dt,TAU),superpose(s,dt,TAU) if n else None,r[len(r)-n-2]
def by_modes(q,z,n=2,total=None):
    """force at the clamp from the first n modes, each an exact mass on a spring; the rest of the mass follows at once"""
    N=4000; out=[0.]*(N+1); used=0.
    for w in q['modes'][:n]:
        me=w['effective_mass'][2]; used+=me; W=2*math.pi*w['frequency']
        for i,(t,u) in enumerate(pulse(W,z,G,TAU,T,N)): out[i]-=me*W*W*u
    if total: out=[o+(total-used)*G*(math.sin(math.pi*T*i/N/TAU) if T*i/N<TAU else 0.) for i,o in enumerate(out)]
    return out
if __name__=='__main__':
    z=float(sys.argv[1]) if len(sys.argv)>1 else 0.
    for t in (5.,8.):
        m,r=modes(t,20); q=[x for x in r if isinstance(x,dict) and isinstance(x.get('modes'),list) and x['modes']][0]; st=r[-3]['nodes'][0]['stress'][0]; P=r[-3]['elements'][0]; sm=sum(q[0] for q in P['stress'][:8])/8; mass=q['total_mass'] if 'total_mass' in q else None; f1,f2=q['modes'][0]['frequency'],q['modes'][1]['frequency']; Fs=mass*G
        F,s,rep=implicit(t,rayleigh(z,f1,f2)); b=by_modes(q,z,2,mass)
        print('shelf %.0f mm, %.1f and %.1f Hz, damping %.0f %%. Half the model weighs %.3f kg'%(t,f1,f2,z*100,mass*1000)); [print('  says:',w) for w in rep['warnings']]
        print('  30 g as a still load: %.0f N at the clamp, %.0f MPa at the gauge'%(2*A*Fs,A*st))
        print('  shock, FieldCraft: %.0f N (%.3f times), %.0f MPa (%.3f times)'%(2*A*max(map(abs,F)),max(map(abs,F))/Fs,A*st*max(map(abs,s))/abs(sm),max(map(abs,s))/abs(sm)))
        print('  force from the two modes, each exact: %.0f N (%.3f times). One mass on a spring at %.1f Hz: %.3f times'%(2*A*max(map(abs,b)),max(map(abs,b))/Fs,f1,factor(f1,TAU,z)))
