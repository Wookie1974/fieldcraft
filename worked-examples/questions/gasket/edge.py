"""Round model (no holes, quad8), many meshes: the pressure at the inner edge at P, two added steps against one run; the same bolt force."""
import sys,os; sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../job-flange')); import axi,law
R=axi.run
def go(P,n,mode):
    keep={}
    def run(c):
        c=list(c)
        if not GIN:
            for k,p in c:
                if k=='model.step.create': p['loads']=[x for x in p['loads'] if x!='pgin']
        for i,(k,p) in enumerate(c):
            if mode=='law':
                if k=='model.material.create' and p['name']=='Fibre': c[i]=(k,{**p,"elastic":{"type":"isotropic","young":500.,"poisson":0.},"gasket":{"normal":[0,1,0],**law.CURVES['straight']}})
                if k=='model.step.create': c[i]=(k,{**p,"procedure":{"type":"nonlinear_static","nonlinear_geometry":False,"initial_increment":.1,"max_increment":.1,"line_search":True,**({"continues_from":"Tight"} if p['name']=='Press' else {})}})
                if k=='solve.static': c[i]=('solve.nonlinear',p)
        c+=[("solve.probe",{"step":s,"at":[[axi.part.GI+.1*k,0,0] for k in range(216)]}) for s in ('Tight','Press')]
        r=R(c); keep['p']=[[-v['stress'][1] for v in x['nodes']] for x in r[-2:]]; keep['x']=[v['xyz'][0]-axi.part.GI for v in r[-1]['nodes']]; return r
    axi.run=run; import io,contextlib
    with contextlib.redirect_stdout(io.StringIO()): axi.go(hole=False,p=P,n=n,Eg=500. if mode=='soft' else 3000.)
    return keep['p']
GIN=1
print('distance from the inner edge 0, 0.2, 0.5, 1, 1.5, 2, 4 mm')
for P in (4.,):
    for n in (2,4,8):
        for gin in (1,0):
            GIN=gin; a=go(P,n,'soft'); b=go(P,n,'stiff'); l=go(P,n,'law'); s=[x+z-y for x,y,z in zip(a[0],*b)]; K=(0,2,5,10,15,20,40)
            print('P %g n %d pressure on the gasket edge %d: two steps %s | one run %s | open on %.1f mm'%(P,n,gin,' '.join('%.2f'%s[k] for k in K),' '.join('%.2f'%l[1][k] for k in K),sum(x<.01 for x in l[1])*.1),flush=True)
