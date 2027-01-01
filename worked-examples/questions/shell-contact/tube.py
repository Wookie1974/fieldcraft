"""half a tube in half a rigid rounded cradle, against our own ring"""
from flat import *; from ring import ring; import math
SPRING=.01; RR,t,b,E=50.,2.,10.,210000.
def tube(n=48,m=15,kind='quad4',main='block',R=I3,units="mm-t-s-N-MPa",L=1.,F=1.,P=0.,q=0.,beta=60.,c=0.,opt={"max_iterations":100},ck={},inward=False,rigid=True,drop=0.,nw=1):
    s=M(R,units,L,F); pi=math.pi; rc=RR+t/2+c; at=lambda r,a,z0=0.:lambda v:[r*math.sin(a),v,z0-r*math.cos(a)]
    if not inward: N,_=s.grid(lambda u,v:at(RR,u,-drop)(v),lin(0,pi,n),lin(0,b,nw),kind,'Tube'); 
    else: N,_=s.grid(lambda u,v:at(RR,u,-drop)(b-v),lin(0,pi,n),lin(0,b,nw),kind,'Tube')
    # d/du = +phi (x at the bottom), d/dv = y: x cross y = +z at the bottom = inward
    B,El=s.block(lambda u,v,w:at(rc+w,u,c)(v),lin(0,math.radians(beta),m),lin(0,b,1)[::-1],lin(0,10.,1),'Cradle')
    s.material(nu=0.); s.section('Tube',t); s.section('Cradle'); ins,out=(1,2) if not inward else (2,1)
    if rigid: s.set('base',nodes=sorted(B.values()))
    else: s.set('base',nodes=[v for (i,j,k),v in B.items() if k==1]); s.set('bx',nodes=[v for (i,j,k),v in B.items() if i==0]); s.plane('bx',[1,0,0])
    s.fix('base'); s.set('mid',nodes=[N[i,j] for i in (0,n) for j in range(nw+1)]); s.plane('mid',[1,0,0]); s.set('side',nodes=[N[i,0] for i in range(n+1)]); s.plane('side',[0,1,0]); s.set('top',nodes=[N[n,j] for j in range(nw+1)])
    s.faces('outside',[(e,out) for e in s.sets['Tube']]); s.faces('seat',[(El[i,0,0],1) for i in range(m)])
    if P: s.force('top',[0,0,-P/2])
    if q: s.c.append(("model.load.create",{"name":"w","type":"traction","set":"outside","vector":[x*q*F/L**2 for x in mul(R,[0,0,-1])]})); s.ld.append("w")
    s.contact('c',*(('seat','outside') if main=='block' else ('outside','seat')),**ck)
    s.c.append(("model.spring.create",{"name":"k","type":"spring","stiffness":SPRING*F/L,"first":{"set":"top"},"direction":{"vector":mul(R,[0,0,1])}}))      # holds the tube before it has touched
    r=s.solve([("solve.probe",{"step":"S","nodes":[N[i,0] for i in range(n+1)]}),("solve.probe",{"step":"S","nodes":sorted(B.values())})],**opt)
    u=[[y/L for y in back(R,x['displacement'])] for x in r[1]['nodes']]; return -u[n][2],-u[0][2],u,r
def show(**k):
    a,w,d,M_,lam,top=ring(RR,t,b,E,P=k.get('P',0),q=k.get('q',0),c=k.get('c',0),beta=k.get('beta',60.))
    try: tp,bo,u,r=tube(**k)
    except SystemExit as e: return 'ERR '+str(e)[120:380].replace('\n',' ')
    L,F=k.get('L',1.),k.get('F',1.); n=k.get('n',48); wb=[x for x in r[0]['warnings'] if 'linear' not in x]
    pr=[(x['node'],y['pressure']*L*L/F) for g in (1,2) for x in r[g]['nodes'] for y in (x.get('contact') or []) if y['status']=='closed']
    sm=r[1]['nodes'][n].get('von_mises',0)*L*L/F; th=abs(M_[-1])*6/b/t**2
    side=[u[n//2][0]/w[len(w)//2]] 
    return '%.4f ring %.4f (%.1f %%), side %.1f %%, stress top %.2f ring %.2f, closed %d, up %.3f, its %d pen %.1e %s'%(tp,top,100*tp/top,100*side[0],sm,th,len(pr),2*back(k.get('R',I3),r[0]['contacts'][0]['force'])[2]/F,r[0]['iterations'],r[0]['contacts'][0]['penetration']/L,[x[:60] for x in wb])
if __name__=='__main__':
    DROP=float(sys.argv[1]) if sys.argv[1:] else 0.
    for ld in (dict(P=20.),dict(q=.02),dict(P=20.,c=.3),dict(q=.02,c=.3)):
        for k in (dict(),dict(main='tube'),dict(n=90,m=30),dict(n=90,m=37),dict(n=180,m=71),dict(n=360,m=130)): print(ld,k,show(**ld,**k,drop=DROP),flush=True)
