"""The cover in 20-node bricks: FC=... PART=cover.step python3 bricks.py 20 [large]"""
from door import *
import time
vm=lambda s:math.sqrt(.5*((s[0]-s[1])**2+(s[1]-s[2])**2+(s[2]-s[0])**2)+3*(s[3]**2+s[4]**2+s[5]**2))
def worst(n,pr,r=25.):
    o={}
    for q in pr['nodes']:
        p=n[q['node']]; w='fold' if max(abs(p[0])-497.9,abs(p[1])-797.9)>0 else 'sheet' if p[2]<2.001 else 'rib'
        if min(math.hypot(p[0]-x,p[1]-y) for x,y in BOLTS)>r or p[2]>5: v=q['von_mises']; o[w]=max(o.get(w,(0,)),(round(v,1),tuple(round(a) for a in p),[round(a) for a in q['stress'][:3]]))
    return o
def every(step,n): L=sorted(n); return [("solve.probe",{"step":step,"nodes":L[i:i+9000]}) for i in range(0,len(L),9000)]     # at most 10,000 nodes at a time
def join(l): return {'nodes':sum([x['nodes'] for x in l],[])}
def linear(s):
    c=solid(s); n,_=nodes(c); c,ld=job(c,n); m=len(every('x',n)); k=len(ld)*m; r=run(c+[x for l in ld for x in every(l,n)],threads=8); show('%g, %d nodes'%(s,len(n)),r[:-k],ld)
    for i,l in enumerate(ld): print('  ',l,worst(n,join(r[len(r)-k+i*m:len(r)-k+(i+1)*m])))
def large(s,which='panel',path=None,f=1.):
    "the same with large movements"
    c=solid(s); n,_=nodes(c); c,ld=job(c,n); i=next(j for j,x in enumerate(c) if x[0]=='model.step.create'); c=c[:i]
    c+=[("model.step.create",{"name":"L","procedure":{"type":"nonlinear_static","nonlinear_geometry":True,"initial_increment":.1,"max_increment":.25,"max_iterations":30,"line_search":True},"boundary_conditions":['bolts'],"loads":[which]}),("solve.nonlinear",{"step":"L"}),("results.reactions",{"step":"L","sets":['bolts']+['b%d'%j for j in range(6)]})]; m=len(every('L',n)); c+=every('L',n)
    r=run(c,threads=8,timeout=3000); a=r[-2-m]; print('%g large %s: moves %.3f mm at %s; increments %d; bolts %s %s'%(s,which,a['max_displacement']['value'],[round(x) for x in n[a['max_displacement']['node']]],len(a['increments']),[[round(v) for v in x['force']] for x in r[-1-m]['sets'][1:]],a['warnings'][:2])); print('  ',worst(n,join(r[-m:])))
if __name__=='__main__':
    T=time.time(); s=float(sys.argv[1]); linear(s) if 'large' not in sys.argv else [large(s,w) for w in sys.argv[3:]]; print('%.0f s'%(time.time()-T))
