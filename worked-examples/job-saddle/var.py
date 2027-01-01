"""The horn with other saddles: no pad, a rigid saddle, a finer net; outside face, over the web, full of water and its own weight."""
from job import *
def one(nm,h,**k):
    a=dict(head=HD,saddle=SAD,pad=PAD,nozzle=None,rw=RHOW*((R-T/2)/R)**2); a.update(k); b=Vessel(R,T,L,A,TH,B,h=h,**a); r=b.solve({'Full':['water','steel']})['Full']; t=b.table(r[2]); S,X=b.S,b.X; Q=2*r[1]['sets'][0]['force'][2]; out=[]
    for p in ([114.] if a['pad'] else [])+[120.]:
        j=min(range(len(S)),key=lambda k:abs(S[k]/R-math.radians(p))); d={}
        for q,(i,jj,v) in t.items():
            for n,x,f,c,e in v:
                if jj==j-1 and abs(f-S[j]/R)<1e-6 and abs(x-b.xs)<=B/2+1e-6: d.setdefault(round(x-b.xs,2),[]).append(c[0])
        x=sorted(d); y=[sum(d[z])/len(d[z]) for z in x]; out.append('at %.0f deg: mean over the width %.0f, over the web %.0f, at the edges %.0f %.0f'%(p,sum((y[a_]+y[a_+1])/2*(x[a_+1]-x[a_]) for a_ in range(len(x)-1))/(x[-1]-x[0]),y[min(range(len(x)),key=lambda m:abs(x[m]))],y[0],y[-1]))
    print('%-26s h %g, %d nodes, Q %.1f kN | '%(nm,h,len(b.m.xyz),Q/1e3),' | '.join(out),flush=True)
one('as built',10); one('as built, finer',5,hmax=55); one('no pad',10,pad=None); one('no pad, finer',5,pad=None); one('no pad, rigid saddle',10,pad=None,saddle='rigid'); one('no pad, loose rigid',10,pad=None,saddle='loose'); print('Zick: pad end',horn(163400,R,T,B,L,A,132.),'no pad',horn(163400,R,T,B,L,A,TH))
