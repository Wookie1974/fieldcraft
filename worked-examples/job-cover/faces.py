"""stresses away from the bolts, on both faces; and the same plate in bricks with large movements"""
from door import *
def elements(c):
    p='/tmp/_cover_e%d.inp'%os.getpid(); run(c+[("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":[],"loads":[]}),("deck.write",{"format":"abaqus","path":p,"units":"mm-t-s-N-MPa"})]); E_={}; on=False
    for l in open(p):
        if l.startswith('*'): on=l.upper().startswith('*ELEMENT') and 'OUTPUT' not in l.upper(); cur=[]; continue
        if on:
            v=[int(x) for x in l.replace(',',' ').split()]; cur+=v
            if not l.rstrip().endswith(','): E_[cur[0]]=cur[1:]; cur=[]
    os.remove(p); return E_
vm=lambda s:math.sqrt(.5*((s[0]-s[1])**2+(s[1]-s[2])**2+(s[2]-s[0])**2)+3*(s[3]**2+s[4]**2+s[5]**2))
def away(n,el,probe,sheets,r=25.):
    "largest von Mises stress further than r from every bolt: on the sheet, in the ribs, per face; and along which place"
    o={}
    for e in probe['elements']:
        nd=el[e['element']]; zz=max(n[k][2] for k in nd); w='rib' if e['element'] in sheets['t3'] else 'sheet' if zz<1.01 else 'fold'
        for f in ('bottom','top'):
            for k,s in zip(nd,e[f]):
                p=n[k]
                if all(math.hypot(p[0]-x,p[1]-y)>r for x,y in BOLTS) or p[2]>5: v=vm(s); key=(w,f); o[key]=max(o.get(key,(0,)),(round(v,1),tuple(round(a) for a in p),[round(a) for a in s[:3]]))
    return o
if __name__=='__main__':
    k,s=sys.argv[1],float(sys.argv[2]); c=model(k,s); n,_=nodes(c); el=elements(c); th=run(c)
    sets={}; 
    p='/tmp/_s.inp'
    c,ld=job(c,n,['mid:F1:face:10&F1:face:5']); q=c[:-2]
    L=sorted(el); parts=[L[i:i+9000] for i in range(0,len(L),9000)]                # the command takes at most 10,000 at a time
    for l in ld: q+=[("solve.probe",{"step":l,"elements":p}) for p in parts]
    import re as _r
    r=run(q,threads=8); t3={e for e,nd in el.items() if max(n[a][2] for a in nd)>1.01 and all(abs(n[a][0])<499.5 for a in nd) and len({round(n[a][1],2) for a in nd})==1 and abs(n[nd[0]][1])<798}
    R=r[-len(ld)*len(parts):]
    for i,l in enumerate(ld):
        pr={'elements':sum([x['elements'] for x in R[i*len(parts):(i+1)*len(parts)]],[])}
        for key,v in sorted(away(n,el,pr,{'t3':t3}).items()): print(l,key,v)
