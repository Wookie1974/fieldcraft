"""The same glued blocks along the axes and turned: everything must turn with them. Uneven load."""
import plane,sys,math
from plane import run
def go(kind,a,b,ang,swap,turn,load=(2.,1.,-5.)):
    keep={}
    def r(c):
        t=math.radians(turn); R=lambda v:[v[0]*math.cos(t)-v[1]*math.sin(t),v[0]*math.sin(t)+v[1]*math.cos(t),v[2]]
        c=[(k,{**p,"type":"traction","vector":R(load)}) if k=='model.load.create' else (k,p) for k,p in c]; [p.pop('magnitude',0) for k,p in c if k=='model.load.create']
        c=c+[('solve.probe',{'step':'S','set':'all'})]; q=plane_run(c); keep['q']=[[u[0]*math.cos(t)+u[1]*math.sin(t),u[1]*math.cos(t)-u[0]*math.sin(t),u[2]] for u in (n['displacement'] for n in sorted(q[-1]['nodes'],key=lambda n:n['node']))]; return q[:-1]
    global plane_run; plane.run=r
    v=plane.go(kind,a,b,ang,'symmetry',swap,turn); return v if isinstance(v,str) else keep['q']
plane_run=run
if __name__=='__main__':
    for kind in sys.argv[1:] or ('hex8','hex20','tet4','tet10'):
        for a,b in ((1,2),(2,1),(3,2),(2,3),(4,3)):
            for s in (0,1):
                o=[go(kind,a,b,90,s,t) for t in (0.,20.,45.,70.)]; m=max(abs(x) for u in o[0] for x in u); print(kind,a,b,s,['refused' if isinstance(p,str) else '%.1e'%(max(abs(x-y) for u,v in zip(o[0],p) for x,y in zip(u,v))/m) for p in o])
