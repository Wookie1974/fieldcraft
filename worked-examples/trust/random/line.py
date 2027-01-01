"""The stress along a line that starts on a face, the point rounded to 3 to 9 digits as one types it: in bent blocks of every kind of solid element. It lies a hair beside the face, and must be found all the same."""
import sys,random; import world as w, kinds; from world import Units,I3
def judge(seed):
    kind=['hex8','hex20','wedge6','tet4','tet10','pyramid5','pyramid13'][seed%7]; U=Units(); B=kinds.block(seed,I3,U,1,kind=kind,curved=True); X,c,r=B['X'],list(B['c']),random.Random(seed); d=r.choice([3,5,6,7,8,9])
    c+=[("model.step.create",{"name":"S","procedure":{"type":"frequency","modes":1}}),("solve.frequency",{"step":"S"})]; f,N,C=r.choice(B['EL']); t=r.choice(kinds.F[f]); a=[round(sum(X[N[i]-1][k] for i in t)/len(t),d) for k in range(3)]; m=[sum(X[q-1][k] for q in N[:len(C)])/len(C) for k in range(3)]
    i=dict(seed=seed,kind=kind,digits=d); q=w.run(c+[("results.path",{"step":"S","field":"displacement_z","points":[a,m],"samples":5})])
    if isinstance(q,str): return ('refused without reason' if 'unresolved' in q else 'refused'),i,q
    return ('ok' if None not in q[-1]['values'][1:] else 'LOOK'),i,str(q[-1]['values'])
if __name__=='__main__': from flat import main; main(judge)
