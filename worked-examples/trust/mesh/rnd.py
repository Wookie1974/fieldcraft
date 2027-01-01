"""The same question for parts put together at random, all with a formula. python3 rnd.py 600 [first number]"""
import sys,json,random,math; import bank as b; from fc import run; from concurrent.futures import ProcessPoolExecutor as T
def ring(r):
    a=r.uniform(20,80); B=a*r.uniform(1.2,4); p=100.; kind=r.choice(['quad4','tri3','quad8','tri6']); n=r.choice([1,1,2,2,3,4,6,8]); sr,st=-p,p*(a*a+B*B)/(B*B-a*a); H=(B-a)/n*max(1,round(n*.4)); q=kind in('quad8','tri6')
    c,at,lab,X=b.nodes2(lambda u,v:(a+(B-a)*u,H*v),n,max(1,round(n*.4)),kind); ne=sum(x[0]=='mesh.element.add' for x in c); ns=lambda n_,f:("model.set.create",{"name":n_,"nodes":at(f)})
    conn=[x[1]['nodes'] for x in c if x[0]=='mesh.element.add']; inn=set(at(lambda u,v:u==0)); ed=[]
    for i,N in enumerate(conn):
        m=3 if kind[0]=='t' else 4
        for k in range(m):
            if N[k] in inn and N[(k+1)%m] in inn: ed.append({"element":i+1,"edge":k+1})
    c=[b.U]+c+[ns('z',lambda u,v:v in(0,1)),b.mat(),b.sec({"type":"axisymmetric"}),b.disp('z',[None,0]),("model.set.create",{"name":"in","edges":ed}),("model.load.create",{"name":"F","type":"pressure","set":"in","magnitude":p}),*b.end(['z'],['F'])]; return 'thick tube',kind,n,c,b.vm([sr,.3*(sr+st),st,0,0,0])
def tank(r):
    R=r.uniform(300,3000); t=R/r.uniform(40,250); nu=.3; be=(3*(1-nu*nu)/R/R/t/t)**.25; h=r.uniform(.1,2.5)/be; L=6/be; p=.1; kind=r.choice(['quad4','tri3']); nz=max(3,round(L/h)); an=h/R*1.0; P=lambda u,v:(R*math.cos(an*u),R*math.sin(an*u),L*v); c,at,lab,X=b.nodes2(P,1,nz,kind); ns=lambda n_,f:("model.set.create",{"name":n_,"nodes":at(f)}); ne=sum(x[0]=='mesh.element.add' for x in c)
    c=[b.U]+c+[ns('foot',lambda u,v:v==0),ns('a',lambda u,v:u==0),ns('b',lambda u,v:u==1),b.mat(),b.sec({"type":"shell","thickness":t}),("model.set.create",{"name":"in","faces":[{"element":i+1,"face":1} for i in range(ne)]}),b.disp('foot',[0]*6),("model.boundary_condition.create",{"name":"a","type":"symmetry","target":{"set":"a"},"plane":{"normal":[0,1,0]}}),("model.boundary_condition.create",{"name":"b","type":"symmetry","target":{"set":"b"},"plane":{"normal":[-math.sin(an),math.cos(an),0]}}),("model.load.create",{"name":"F","type":"pressure","set":"in","magnitude":p}),*b.end(['foot','a','b'],['F'])]
    D=2e5*t**3/12/(1-nu*nu); M=2*be*be*D*p*R*R/2e5/t; return 'tank foot',kind,round(h*be,2),c,6*M/t/t*math.sqrt(1-nu+nu*nu)
def hole(r):
    a=r.uniform(4,25); by=a*r.uniform(2,10); bx=by*2.5; kind=r.choice(['quad4','tri3','quad8','tri6','quad4s','tri3s']); shell=kind[-1]=='s'; k=kind.rstrip('s') if shell else kind; n=r.choice([2,4,6,8,12,16]); x=1-a/by; K=(2+.284*x-.6*x*x+1.32*x**3)/x; S=60.; g=r.uniform(1.,3.)
    def P(u,v): u=1-u; t=u*math.pi/2; o=(bx,by*2*u) if u<=.5 else (bx*(2-2*u),by); w=(math.exp(g*v)-1)/(math.exp(g)-1); return (a*math.cos(t)*(1-w)+w*o[0],a*math.sin(t)*(1-w)+w*o[1])
    c,at,lab,X=b.nodes2(P,n,max(2,round(n*r.uniform(1,2))),k); q=k in('quad8','tri6'); ends=sorted([l for l in lab.values() if abs(X[l-1][0]-bx)<1e-6],key=lambda l:X[l-1][1]); ns=lambda n_,f:("model.set.create",{"name":n_,"nodes":at(f)}); W={}; t=2.
    for i in range(0,len(ends)-1,2 if q else 1):
        e=ends[i:i+3] if q else ends[i:i+2]; L=X[e[-1]-1][1]-X[e[0]-1][1]
        for l,w in zip(e,(1/6,2/3,1/6) if q else (.5,.5)): W[l]=W.get(l,0)+w*L
    c=[b.U]+c+[ns('y0',lambda u,v:u==1),ns('x0',lambda u,v:u==0),b.mat(),b.sec({"type":"shell","thickness":t} if shell else {"type":"plane_stress","thickness":t})]; ld=[]
    for l,w in W.items(): c+=[("model.set.create",{"name":"e%d"%l,"nodes":[l]}),("model.load.create",{"name":"e%d"%l,"type":"force","target":{"set":"e%d"%l},"vector":[w*S*t,0,0]})]; ld.append("e%d"%l)
    if shell: c+=[b.disp('y0',[None,0,None,0,None,0]),b.disp('x0',[0,None,None,None,0,0]),("model.set.create",{"name":"one","nodes":[lab[2*n,0]]}),b.disp('one',[None,None,0])]; bc=['y0','x0','one']
    else: c+=[b.disp('y0',[None,0]),b.disp('x0',[0,None])]; bc=['y0','x0']
    return 'hole',kind,n,c+b.end(bc,ld),K*S
def beam(r):
    k=r.choice(['tet4','tet10','hex8','hex8im','hex20','wedge6']); H=r.uniform(5,20); L=H*r.uniform(5,15); W=H*r.uniform(.5,2); nz=r.choice([1,2,2,3,4,6]); nx=max(3,round(L/H*nz*r.uniform(.4,1.5))); form=b.IM if k=='hex8im' else None; kk=k[:4] if form else k
    C=[[0,0,0],[L,0,0],[L,W,0],[0,W,0],[0,0,H],[L,0,H],[L,W,H],[0,W,H]]; s=lambda n,f=None:("model.set.create",{"name":n,"geometry":[{"body":"B",**({"face":f} if f else {})}]})
    c=[b.U,("mesh.block",{"body":"B","kind":kk,"corners":C,"divisions":[nx,max(1,round(W/H*nz)),nz],"faces":{"6":"root","4":"tip"}}),s('all'),s('root','root'),s('tip','tip'),b.mat(0.),b.sec({"type":"solid"},form),b.disp('root',[0,0,0]),("model.load.create",{"name":"F","type":"traction","set":"tip","vector":[0,0,1.]}),*b.end(['root'],['F'])]; return 'bar bent',k,nz,c,6*L/H
def plate(r):
    a=r.uniform(50,500); t=a/r.uniform(60,200); kind=r.choice(['quad4','tri3']); n=r.choice([2,3,4,6,8,12,16,24]); p=.01; c,at,lab,X=b.nodes2(lambda u,v:(a/2*u,a/2*v),n,n,kind); ne=sum(x[0]=='mesh.element.add' for x in c); ns=lambda n_,f:("model.set.create",{"name":n_,"nodes":at(f)})
    c=[b.U]+c+[ns('x0',lambda u,v:u==0),ns('y0',lambda u,v:v==0),ns('rim',lambda u,v:u==1 or v==1),b.mat(),b.sec({"type":"shell","thickness":t}),("model.set.create",{"name":"in","faces":[{"element":i+1,"face":1} for i in range(ne)]}),b.disp('rim',[0]*6),b.disp('x0',[0,None,None,None,0,0]),b.disp('y0',[None,0,None,0,None,0]),("model.load.create",{"name":"F","type":"pressure","set":"in","magnitude":p}),*b.end(['rim','x0','y0'],['F'])]; return 'clamped plate',kind,n,c,.3078*p*a*a/t/t*math.sqrt(.79)
def one(seed):
    r=random.Random(seed); f=[ring,tank,hole,beam,plate][seed%5]
    try: fam,kind,n,c,t=f(r); q=run(c)[-1]; return dict(seed=seed,fam=fam,kind=kind,n=n,true=t,m=q['mesh_at_peak'],err=q['mesh_at_peak']['largest']/t-1,warn=[x for x in q['warnings'] if 'largest stress' in x])
    except BaseException as x: return dict(seed=seed,error=str(x)[:200])
if __name__=='__main__':
    N=int(sys.argv[1]); 
    with T(6) as ex: R=list(ex.map(one,range(int(sys.argv[2]) if sys.argv[2:] else 0,N)))
    E=[x for x in R if 'error' in x]; print(len(R),'errors',len(E),E[:2]); R=[x for x in R if 'error' not in x]
    for nm,S in [('all',R)]+[(f,[x for x in R if x['fam']==f]) for f in sorted({x['fam'] for x in R})]+[('second order',[x for x in R if x['kind'] in('quad8','tri6','tet10','hex20')])]:
        print('==',nm,len(S))
        for lo,hi in ((0,.05),(.05,.1),(.1,.2),(.2,9)):
            X=[x for x in S if lo<=abs(x['err'])<hi]; print('   off %3.0f to %3.0f %%: %3d | warns %3d, quiet %3d'%(100*lo,min(100,100*hi),len(X),sum(bool(x['warn']) for x in X),sum(not x['warn'] for x in X)))
    print('quiet though more than 10 % off:',[(x['fam'],x['kind'],x['n'],'%+.0f%%'%(100*x['err']),round(x['m']['may_rise'],3)) for x in R if abs(x['err'])>.1 and not x['warn']])
    print('does not settle:',[(x['fam'],x['kind'],x['n']) for x in R if not x['m']['settles']][:9])
