"""The hook pushed in until it snaps over: a rounded steel edge slides up the lead-in. snap.py [fine]"""
from clip import *
import time
def snap(mu,nl=True,N=40,mesh={},pen=.05,travel=None):
    s=Clip(**{'nz':1,'nx':16,'ny':3,'nh':(8,2),'narc':36,'r':3.,**mesh}); s.pen=pen; T=travel or s.lh+s.r*.3; s.contact(mu,T)
    try: r=run(s.c+[("model.step.create",{"name":"S","procedure":{"type":"nonlinear_static","nonlinear_geometry":nl,"initial_increment":1/N,"max_increment":1/N,"max_increments":2000,"min_increment":1e-4,"max_iterations":40},"boundary_conditions":s.bc,"loads":[]}),("solve.nonlinear",{"step":"S"}),("solve.history",{"step":"S","sets":["grip","crest"]})])[len(s.c):]
    except SystemExit as e: t=' '.join(str(e).split()); i=t.find('error:'); return t[i:].split(' and a smaller one')[0]
    finally: os.path.exists(s.f) and os.remove(s.f)
    h=r[2]; g,k=h['sets'][0],h['sets'][1]; key='force' if 'force' in g else 'reaction'; return [(a*T,-2*f[0],-2*f[1],-u[1]) for a,f,u in zip(h['load_factor'],g[key],k['displacement'])],r[1]['warnings']
if __name__=='__main__':
    fine={'nx':24,'ny':4,'nh':(8,2)} if 'fine' in sys.argv else {}; P,e,th=guide(); print('by hand at %.1f mm: %.1f N back; the hook\'s end has turned %.1f degrees'%(U,P,math.degrees(th)))
    for mu in (0.,.3,.6):
        t=time.time(); o=snap(mu,mesh=fine)
        if isinstance(o,str): print('friction %.1f: %s'%(mu,o)); continue
        q,w=o; m=max(q,key=lambda v:v[1]); b=max(v[2] for v in q); print('friction %.1f: largest push %.1f N at %.2f mm (%.1f N back then, ratio %.2f, lead-in works as if at %.0f degrees); largest force back %.1f N; %.0f s; by the guide %.1f N %s'%(mu,m[1],m[0],m[2],m[1]/m[2],math.degrees(math.atan(m[1]/m[2])-math.atan(mu)),b,time.time()-t,push(P,mu),w or '')); print('   ',' '.join('%.2f: %.0f/%.0f;'%v[:3] for v in q[::max(1,len(q)//12)]))
