"""Where pressure meets the pad's corner, and how far the nozzle's stress reaches into the wall."""
from job import *
def run_(h):
    b=build(h); p=b.pressure(P); r=b.solve({'All':['water','steel']+p}); t=b.table(r['All'][2]); S,X=b.S,b.X; j=min(range(len(S)),key=lambda k:abs(S[k]/R-math.radians(114))); w2=PAD[1]/2; d={}
    for q,(i,jj,v) in t.items():
        for n,x,f,a,c in v:
            if abs(f-S[j]/R)<1e-6 and x<=b.xs-w2+1e-6 and x>b.xs-w2-110: d.setdefault(round(b.xs-w2-x,2),[]).append(vmp(c))
    k=sorted(d); y=[sum(d[z])/len(d[z]) for z in k]; at=lambda s:next(y[m]+(y[m+1]-y[m])*(s-k[m])/(k[m+1]-k[m]) for m in range(len(k)-1) if k[m]<=s<=k[m+1])
    print('h %g: pad corner, inside face, along the line of its long edge: at the corner %.0f, 0.4 t away %.0f, 1.0 t away %.0f, straight on to the corner %.0f; 50 mm away %.0f'%(h,y[0],at(.4*T),at(T),at(.4*T)+(at(.4*T)-at(T))*.4/.6,at(50)),flush=True)
    lim=[]; conn={l:n for (k_,part),e in b.m.el.items() for l,n in e}; N={}
    for q in [q for a in b.ring for q in a]+[q for q,i,jj in b.cyl if b.X[i]<900]:
        e=r['All'][2][q]
        for n,u,l in zip(conn[q],e['top'],e['bottom']): N.setdefault(n,[]).append([(s+z)/2 for s,z in zip(u,l)])
    for n,v in N.items():
        m=[sum(z)/len(v) for z in zip(*v)]; tr=math.sqrt(.5*((m[0]-m[1])**2+(m[1]-m[2])**2+(m[2]-m[0])**2)+3*(m[3]**2+m[4]**2+m[5]**2)); x,y_,z_=b.m.xyz[n-1]
        if y_<1 and z_>0: lim.append((x-NZ['r'],tr))
    lim.sort(); print('   middle of the wall along the vessel from the nozzle:',' '.join('%.0f mm %.0f'%z for z in lim if z[0]<260))
for h in (10,5): run_(h)
