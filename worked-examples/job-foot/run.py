"""All cases of the report; `run.py 1` coarse, `run.py 2` fine (about half an hour)."""
from job import *; from hand import elastic
import time
def go(nm,q,**k):
    t=time.time(); f=Foot(q,**k); x0=-115.; line=lambda z:("results.path",{"step":"S","field":"stress_xx","points":[[x0,1,z],[x0,B/2-1,z]],"samples":61})
    sets=[("results.reactions",{"step":"S","sets":["ground"]}),line(k.get('tp',T)-.01),line(.01),("solve.probe",{"step":"S","set":"head"})]; f.solve(sets); f.tell(nm); r=f.r; a=[sum(v for v in p['values'] if v is not None)/len([v for v in p['values'] if v is not None]) for p in r[3:5]]
    g=r[2]['sets'][0]; T_=sum(f.T); hand=T_*(XB+x0)/(B*k.get('tp',T)**2/6); up=max(p[2] for p in ((0,0,z['displacement'][2]) for z in r[1]['nodes'])); pr=max((v for v in r[3]['values'] if v is not None),key=abs)
    print('   balance: N and the anchors %.2f kN, ground %.2f kN; plate 15 mm outside the post: stress along x, mean over the width, top %.0f bottom %.0f, by hand %.0f; highest over the width %.0f; opens by %.3f mm; %.0f s'%((f.N+T_)/1e3,2*g['force'][2]/1e3,a[0],a[1],hand,pr,up,time.time()-t),flush=True); return f
if __name__=='__main__':
    q=int(sys.argv[1]) if sys.argv[1:] else 1
    go('bridge full',q); go('bridge empty',q,N=50e3)
    if q==1 or 'more' in sys.argv: go('glued',1,glued=True); go('bridge empty, 25 mm plate',1,N=50e3,tp=25.); go('bridge empty, 50 mm plate',1,N=50e3,tp=50.); go('bridge empty, springs on both sides',1,N=50e3,anchors='all')
