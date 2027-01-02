"""plate resting on a block (exact), strip lifting off (exact)"""
from base import *
import itertools
def lin(a,b,n): return [a+(b-a)*i/n for i in range(n+1)]
def plate(kind='quad4',n=5,m=4,main='block',R=I3,units="mm-t-s-N-MPa",L=1.,F=1.,offset=0.,up=True,p=10.,H=10.,A=40.,t=2.,slack=0.):
    s=M(R,units,L,F); zm=H+t/2+offset*t*(1 if up else -1)+slack     # offset in thicknesses along the normal
    # the plate's normal is +z (up) or -z
    if up: N,_=s.grid(lambda u,v:[u,v,zm],lin(0,A,n),lin(0,A,n),kind,'Plate')
    else: N,_=s.grid(lambda u,v:[v,u,zm],lin(0,A,n),lin(0,A,n),kind,'Plate')
    B,E=s.block(lambda u,v,w:[u,v,w],lin(0,A,m),lin(0,A,m),lin(0,H,2),'Block')
    s.material(nu=.3); s.section('Plate',t,offset=offset*1.); s.section('Block')
    s.nodes('x0',lambda q:q[0]==0); s.nodes('y0',lambda q:q[1]==0); s.nodes('z0',lambda q:q[2]==0)
    s.plane('x0',[1,0,0]); s.plane('y0',[0,1,0]); s.plane('z0',[0,0,1])
    under,over=(2,1) if up else (1,2)
    s.faces('under',[(e,under) for e in s.sets['Plate']]); s.faces('press',[(e,over) for e in s.sets['Plate']]); s.faces('top',[(E[i,j,1],2) for i in range(m) for j in range(m)])
    s.pressure('press',p); s.contact('c',*(('top','under') if main=='block' else ('under','top')))
    a=s.solve([("results.reactions",{"step":"S","sets":["z0"]}),("solve.probe",{"step":"S","nodes":sorted(N.values())}),("solve.probe",{"step":"S","nodes":sorted(B.values())})])
    return a
if __name__=='__main__':
    a=plate(); print(json.dumps(a,default=str)[:3000])
