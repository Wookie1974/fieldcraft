"""The fit alone, without friction: hub as long as the shaft (exact: Lame) and hub on a longer shaft (peaks at its ends)."""
from axi import *
from hand import corner
def press(d,D,L,over,dl,h,relief=0.):
    m=fit(d,D,L,over,dl,h=h,relief=relief); m.nodes('axis','shaft',lambda x,y:x<1e-9); b=m.nodes('b','hub',lambda x,y:abs(x-d/2)<1e-9); ys=min((abs(m.x[l][1]-L/2),m.x[l][1]) for l in b)[1]
    m.nodes('p1','shaft',lambda x,y:abs(y-ys)<1e-9 and x<1e-9); m.nodes('p2','hub',lambda x,y:abs(y-ys)<1e-9 and x>D/2-1e-6); m.hold('ax','axis',(0,)); m.hold('h1','p1',(None,0)); m.hold('h2','p2',(None,0))
    m.c.append(("model.step.create",{"name":"Fit","procedure":{"type":"nonlinear_static","nonlinear_geometry":False,"initial_increment":1.},"boundary_conditions":["ax","h1","h2"],"loads":["shrink"]}))
    r=run(m.c+[("solve.nonlinear",{"step":"Fit"}),("solve.probe",{"step":"Fit","set":"b"})]); return r[-2],sorted((m.x[q['node']][1],q['contact'][0]['pressure'],q['stress'][2],q['von_mises']) for q in r[-1]['nodes'])
if __name__=='__main__':
    d,D,L,dl=60.,110.,60.,.05; p0,h0,v0=lame(d,D,dl,210000.); print('exact: pressure %.2f, hoop %.2f, von Mises %.2f'%(p0,h0,v0))
    for name,over in (('shaft as long as the hub',(0,0)),('shaft 60 longer on both sides',(60,60))):
        last=None
        for h in (2.,1.,.5,.25,.125):
            r,P=press(d,D,L,over,dl,h); mid=min(P,key=lambda q:abs(q[0]-L/2)); mean=r['contacts'][0]['normal_force']/(math.pi*d*L); top=P[-1][1]
            print('%s, elements %.3f at the ends: pressure mid %.2f, mean %.2f, at the end %.1f%s; hoop at the bore mid %.1f, von Mises mid %.1f, largest in the model %.1f'%(name,h,mid[1],mean,top,' (x %.3f)'%(top/last) if last else '',mid[2],mid[3],r['max_von_mises']['value'])); last=top
    for rel in (1.,2.):
        for h in (.5,.25,.125): r,P=press(d,D,L,(60,60),dl,h,rel); print('shaft %.0f mm thinner outside the hub, elements %.3f: pressure mid %.2f, at the end %.1f, largest von Mises %.1f'%(2*rel,h,min(P,key=lambda q:abs(q[0]-L/2))[1],P[-1][1],r['max_von_mises']['value']))
    print('by theory each halving multiplies the end pressure by %.3f'%2**-corner())
    r,P=press(d,D,L,(60,60),dl,.125); print('pressure over the exact one at distance from the end:',' '.join('%.1f mm %.2f;'%(y,p/p0) for y,p,*_ in P if y<31))
