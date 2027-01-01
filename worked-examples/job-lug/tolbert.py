"""Tolbert and Hackett, AISC Engineering Journal, 2nd quarter 1974: lug 2.94 in wide, 0.1 thick, hole 1 in, 0.896 in to the end, 1,000 lb; largest shear stress on a half circle of radius 3/4 in round the hole's middle (photoelastic coating). Inches and lb are turned into mm and N."""
from job import *
I=25.4; KSI=6.894757
M={.5:(5,3,6,23.2,6,3.5,6),.625:(6.7,5.3,13.6,16.6,12.5,3.6,6.3),.75:(5,2.6,11.5,15,12,3.2,6),.875:(5.5,2.2,5.7,13.5,6.2,2,4.7),1.:(4.7,4.3,2.3,6.5,2.2,4.5,5.3)}   # read from Figure 2 at 0, 30 ... 180 degrees
def go(dp,n=48,F=1000*4.448222,mu=0.,d0=1.,plastic=None,nz=1):
    t=.1*I/2; d=dp*I; dh=d0*I; j=Joint(); dr=(dh-d)/2; a=dr+.5*dr*(math.pi/n)**2; j.plate('lug',1,0.,t,dh,1.47*I,.896*I,4*I,n=(n//3,n),nz=nz); hole=j.hole['lug']; j.pin(d,None,a,[t*i/nz for i in range(nz+1)],n=(max(6,n//6),n)); j.finish()
    j.nodes('y0',lambda x,y,z:abs(y)<1e-5); j.nodes('z0',lambda x,y,z:abs(z)<1e-5); j.nodes('weld',lambda x,y,z:x<-4*I+1e-4,'lug'); j.nodes('core',lambda x,y,z:max(abs(x-a),abs(y))<d/4+1e-4,'pin'); j.faces('hole',hole); j.faces('skin',[f for f,i,q,k in j.skin]); j.steel('S',200e3,plastic); j.steel('P',200e3); j.section('lug','S'); j.section('pin','P'); j.contact('c','hole','skin',mu)
    bc=[j.hold('y0',(None,0,None)),j.hold('z0',(None,None,0)),j.hold('weld',(0,None,None))]
    j.step('A',bc+[j.hold('touch',(.0005,None,None),'core')],nonlinear_geometry=False,max_iterations=60); j.c.append(("model.load.create",{"name":"F","type":"force","target":{"set":"core"},"vector":[F/4,0,0]})); j.step('B',bc,['F'],after='A',nonlinear_geometry=False,max_iterations=60,initial_increment=.2)
    # the photoelastic angle: 90 is under the pin, 0 and 180 beside the hole
    at=[[.75*I*math.cos(math.radians(g)),.75*I*math.sin(math.radians(g)),t] for g in (0,30,60,90)]
    r=j.solve([("solve.nonlinear",{"step":q}) for q in 'AB']+[("results.path",{"step":"B","field":f,"points":[p,[p[0]*1.001,p[1]*1.001+1e-3,p[2]]],"samples":2}) for p in at for f in ("stress_xx","stress_yy","stress_xy")])
    if isinstance(r,str): print(dp,'stops',r[:300]); return
    v=[x['values'][0] for x in r[2:]]; out=[]
    for i in range(4): x,y,s=v[3*i:3*i+3]; m,q=(x+y)/2,math.hypot((x-y)/2,s); out.append(max(q,abs(m+q)/2,abs(m-q)/2) if 0 else q)
    print('pin %.3f: '%dp,' '.join('%d deg %.1f (measured %s)'%(90-g,q/KSI,{0:'%.1f'%M[dp][3],30:'%.1f %.1f'%(M[dp][2],M[dp][4]),60:'%.1f %.1f'%(M[dp][1],M[dp][5]),90:'%.1f %.1f'%(M[dp][0],M[dp][6])}[g]) for g,q in zip((0,30,60,90),out)),'contact %.0f MPa'%r[1]['contacts'][0]['max_pressure']['value'],flush=True)
if __name__=='__main__':
    for dp in M: go(dp)
