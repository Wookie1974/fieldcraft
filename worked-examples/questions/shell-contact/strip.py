"""a strip lies on a rigid block under pressure p and is lifted at one end by F: it leaves the block over a = 2F/(pb); the end rises p a^4/(24 EI)"""
from flat import *
def strip(n=40,m=27,kind='quad4',nw=2,main='block',R=I3,units="mm-t-s-N-MPa",L=1.,F=1.,Lx=100.,b=5.,t=1.,p=.02,a=40.,up=True,nonconf=True,E=210000.,inc=None,opt={},ck={}):
    s=M(R,units,L,F); H=5.; z=H+t/2
    N,_=s.grid(lambda u,v:[u,v,z] if up else [v*Lx/b if 0 else u,b-v,z],lin(0,Lx,n),lin(0,b,nw),kind,'Strip')
    B,El=s.block(lambda u,v,w:[u,v,w],lin(0,Lx,m),lin(0,b,1),lin(0,H,1),'Block')
    s.material(nu=0.,E=E); s.section('Strip',t); s.section('Block')
    nb=len(N); s.set('block',nodes=sorted(B.values())); s.fix('block')
    s.set('far',nodes=[N[n,j] for j in range(nw+1)]); s.plane('far',[1,0,0]); s.set('side',nodes=[N[i,0] for i in range(n+1)]); s.plane('side',[0,1,0])
    s.set('tip',nodes=[N[0,j] for j in range(nw+1)])
    under,over=(2,1) if up else (1,2)
    s.faces('under',[(e,under) for e in s.sets['Strip']]); s.faces('press',[(e,over) for e in s.sets['Strip']]); s.faces('top',[(El[i,0,0],2) for i in range(m)])
    s.pressure('press',p); s.force('tip',[0,0,p*b*a/2]); s.contact('c',*(('top','under') if main=='block' else ("under","top")),**ck)
    k={} if inc is None else {"initial_increment":inc,"max_increment":inc}
    k={**k,**opt}; r=s.solve([("solve.probe",{"step":"S","nodes":[N[i,0] for i in range(n+1)]}),("results.reactions",{"step":"S","sets":["block"]}),("solve.probe",{"step":"S","nodes":sorted(B.values())})],**k)
    w=[back(R,x['displacement'])[2]/L for x in r[1]['nodes']]; I=b*t**3/12; ex=p*b*a**4/(24*E*I); xs=lin(0,Lx,n)
    lift=max(x for x,y in zip(xs,w) if y>ex*1e-5); W=lambda x:p*b*(a-x)**3*(a+x)*0 if x>a else None
    mid=w[min(range(n+1),key=lambda i:abs(xs[i]-a/2))]
    return ex,w[0],lift,r
def W(x,a,p,b,E,I):
    """exact lift at x from the end: EI w'' = F x - p b x^2/2, w = w' = 0 at a"""
    F=p*b*a/2; g=lambda x:F*x**3/6-p*b*x**4/24; d=lambda x:F*x**2/2-p*b*x**3/6; return (g(x)-g(a)-d(a)*(x-a))/(E*I)
def show(**k):
    try: ex,w,l,r=strip(**k)
    except SystemExit as e: return 'ERR '+str(e)[:300].replace('\n',' ')
    return 'tip %.5f exact %.5f (%.2f %%), leaves the block over %.1f (exact 40), iterations %d, normal force %.4f (exact %.4f) %s'%(w,ex,100*w/ex,l,r[0]['iterations'],r[0]['contacts'][0]['normal_force']*(1/k.get('F',1)),.02*5*(100-20),[x for x in r[0]['warnings'] if 'linear' not in x])
if __name__=='__main__':
    OPT=json.loads(sys.argv[1]) if sys.argv[1:] else {}
    T=rot([1,2,3],1.1); S=dict(L=.001,units='m-kg-s-N-Pa'); u=dict(main='under')
    for k in [dict(n=20),dict(n=40),dict(n=80,m=53),dict(n=160,m=107),dict(n=40,**u),dict(n=80,m=53,**u),dict(kind='tri3'),dict(kind='tri3',n=80,m=53),dict(R=T),dict(R=T,kind='tri3',**u),S,dict(n=40,m=40),dict(up=False)]:
        print({a:b if a!='R' else 'turned' for a,b in k.items()},show(opt=OPT,**k),flush=True)
