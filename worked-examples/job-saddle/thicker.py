"""The middle of the wall beside the nozzle, for thicker nozzles and a thicker vessel wall round it (shells, 16 bar)."""
import job; from job import *
def one(tn,tw,hn=8):
    b=Vessel(R,T,L,A,TH,B,h=20,head=HD,saddle=SAD,pad=PAD,nozzle=dict(r=149.45+tn/2,t=tn,h=250.),rw=RHOW,hn=hn); els=[q for a in b.ring for q in a]; 
    if tw!=T:                                                   # a thicker plate round the nozzle, 1.1 nozzle diameters from its middle
        b.c+=[("model.set.create",{"name":"thick","elements":els}),("model.section.delete",{"name":"wall"}),("model.set.create",{"name":"rest","elements":[q for q,i,j in b.cyl if q in set(b.m.sets['wall'])]})]+[("model.section.create",{"name":n,"set":n,"material":"Steel","kind":{"type":"shell","thickness":t}}) for n,t in (('thick',tw),('rest',T))]
    p=b.pressure(P); r=b.solve({'Press':p},els+[q for a in b.tube for q in a])['Press'][2]; part={l:k for (_,k),e in b.m.el.items() for l,n in e}; conn={l:n for (_,k),e in b.m.el.items() for l,n in e}; N={}
    for q,e in r.items():
        for n,u,w in zip(conn[q],e['top'],e['bottom']): N.setdefault((n,part[q]),[]).append((u,w))
    v=lambda s:math.sqrt(.5*((s[0]-s[1])**2+(s[1]-s[2])**2+(s[2]-s[0])**2)+3*(s[3]**2+s[4]**2+s[5]**2)); mean=lambda z:[sum(c)/len(z) for c in zip(*z)]
    o={k:max((v([(a+c)/2 for a,c in zip(mean([x[0] for x in w]),mean([x[1] for x in w]))]),max(v(mean([x[0] for x in w])),v(mean([x[1] for x in w])))) for (n,kk),w in N.items() if kk==k) for k in('wall','tube')}; print('nozzle %g mm, wall round it %g mm: middle of the wall %.0f (vessel) %.0f (nozzle), highest in all %.0f'%(tn,tw,o['wall'][0],o['tube'][0],max(max(v(x[0]),v(x[1])) for w in N.values() for x in w)),flush=True)
for a in ((12.5,12),(20,12),(25,12),(12.5,20),(20,20)): one(*a)
