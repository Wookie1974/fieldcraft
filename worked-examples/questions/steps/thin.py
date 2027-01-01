"""Shells and beams: a plate with two beams under it on its own nodes, a post of beams, a spring and a stiff point, with loads, supports and temperatures that change from step to step. Linear steps do not know each other, so (1) every step must be the sum of its loads taken one at a time, with the movement of its supports as one of them, (2) solved in any order they give the same. And nonlinear steps must refuse such parts with a clear reason."""
import sys,os,random,math,json,tempfile; sys.path[:0]=[os.path.join(os.path.dirname(os.path.abspath(__file__)),'../..')]; from fc import run,Mesh
def make(seed):
    R=random.Random(seed); pick=R.choice; m=Mesh(); nx,ny=R.randint(3,8),R.randint(3,7); L,W=200.,120.; tri=R.random()<.3
    P=lambda i,j:(L*i/nx,W*j/ny+(6*math.sin(3*i/nx) if 0<j<ny else 0),0.)
    for i in range(nx):
        for j in range(ny):
            q=[P(i,j),P(i+1,j),P(i+1,j+1),P(i,j+1)]
            if tri: m.quad(q[:3],'plate'); m.quad([q[0],q[2],q[3]],'plate')
            else: m.quad(q,'plate')
    for j in (0,ny): [m.add('B31',[m.node(P(i,j)),m.node(P(i+1,j))],'rib') for i in range(nx)]
    c0=P(nx,ny); [m.add('B31',[m.node((c0[0],c0[1],-20.*k)),m.node((c0[0],c0[1],-20.*k-20))],'post') for k in range(4)]
    f=os.path.join(tempfile.gettempdir(),'thin%d.inp'%seed); m.write(f); c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":f}),("model.material.create",{"name":"S","elastic":{"type":"isotropic","young":210000.,"poisson":.3},"density":7.85e-9,"thermal":{"expansion":1.2e-5,"reference_temperature":20}})]
    off=pick([0,0,.5,-.3]); sec={'plate':{"type":"shell","thickness":4.,**({"offset":off} if off else {})},'rib':{"type":"beam","profile":pick([{"type":"rectangle","width":5,"height":20},{"type":"i","height":30,"width":20,"web":3,"flange":4},{"type":"box","width":20,"height":20,"thickness":2}]),"orientation":[0,1,0]},'post':{"type":"beam","profile":pick([{"type":"circle","radius":6},{"type":"pipe","radius":8,"thickness":2}]),"orientation":[1,0,0]}}
    for p in m.sets: c+=[("model.set.create",{"name":"e_"+p,"elements":m.sets[p]}),("model.section.create",{"name":p,"set":"e_"+p,"material":"S","kind":sec[p]})]
    S=lambda n,t: c.append(("model.set.create",{"name":n,"nodes":[i+1 for i,p in enumerate(m.xyz) if t(p)]}))
    S('left',lambda p:abs(p[0])<1e-6); S('foot',lambda p:p[2]<-79); S('right',lambda p:abs(p[0]-L)<1e-6 and p[2]==0); S('all',lambda p:True); S('mid',lambda p:p[2]==0 and abs(p[0]-L/2)<L/nx and abs(p[1]-W/2)<W/ny)
    c.append(("model.set.create",{"name":"top","faces":[{"element":e,"face":1} for e in m.sets['plate']]}))
    B={}; LD=[]
    def bc(n,s,v,tg=None): B[n]=v; c.append(("model.boundary_condition.create",{"name":n,"type":"displacement","target":tg or {"set":s},"values":v}))
    bc('clamp','left',[0]*6); bc('hinge','left',[0,0,0,None,None,None]); bc('lift','left',[0,0,.4,0,.002,0]); bc('foot0','foot',[0]*6); bc('foot1','foot',[.1,-.2,.3,0,0,.01])
    point=R.random()<.6
    if point:
        c+=[("model.reference_point.create",{"name":"Q","xyz":[L+20,W/3,15]}),("model.coupling.create",{"name":"q","reference_point":"Q","set":"right",**pick([{"kind":"kinematic"},{"kind":"distributing","dofs":[1,2,3]}])})]
        bc('hold',None,[None,0,None,0,None,None],{"reference_point":"Q"}); bc('move',None,[None,.3,-.2,None,.004,None],{"reference_point":"Q"})
    def ld(n,t,**k): LD.append(n); c.append(("model.load.create",{"name":n,"type":t,**k}))
    ld('press','pressure',set='top',magnitude=.05); ld('pull','force',target={"set":"right"},vector=[500,-100,60]); ld('twist','moment',target={"set":"foot"},vector=[2000,900,-4000]); ld('grav','gravity',acceleration=[300,0,-9810]); ld('warm','temperature',target={"set":"all"},value=80.) if R.random()<.3 else None; ld('shear','traction',set='top',vector=[.03,.02,0])
    if point: ld('qf','force',target={"reference_point":"Q"},vector=[100,200,-300]); ld('qm','moment',target={"reference_point":"Q"},vector=[3000,-5000,2000])
    k=pick([2,3]); st=[]
    for _ in range(k):
        b=[pick(['clamp','hinge','lift'])]+([pick(['foot0','foot1'])] if R.random()<.5 else [])+([pick(['hold','move'])] if point and R.random()<.5 else []); st.append((b,[x for x in LD if R.random()<.45] or ['press']))
    return m,c,B,st,dict(seed=seed,mesh=(nx,ny,'tri3' if tri else 'quad4'),offset=off,point=point,steps=st)
def judge(seed):
    m,c,B,st,info=make(seed); steps=[]; ask=[]; R=random.Random(seed+1)
    zero={}
    for b in B:                                                       # the same support, not moved
        n='z_'+b; a=[x for x in c if x[0]=='model.boundary_condition.create' and x[1]['name']==b][0][1]; zero[b]=n; c.append(("model.boundary_condition.create",{**a,"name":n,"values":[None if v is None else 0 for v in a['values']]}))
    add=lambda n,b,l: steps.append(("model.step.create",{"name":n,"procedure":{"type":"static"},"boundary_conditions":b,"loads":l}))
    for i,(b,l) in enumerate(st):
        add('S%d'%i,b,l); add('S%d_u'%i,b,[])
        for x in l: add('S%d_%s'%(i,x),[zero[y] for y in b],[x])
    order=[s[1]['name'] for s in steps]; R.shuffle(order); tail=[]
    for n in order: tail+=[("solve.static",{"step":n}),("solve.probe",{"step":n,"set":"all"})]
    try: q=run(c+steps+tail)[-len(tail):]
    except SystemExit as e: return 'refused',info,' '.join(str(e).split('error: ')[-1].split())[:260]
    U={n:[v for x in q[2*i+1]['nodes'] for v in list(x['displacement'])+list(x.get('rotation') or [])] for i,n in enumerate(order)}; worst=0
    for i,(b,l) in enumerate(st):
        s=[sum(x) for x in zip(U['S%d_u'%i],*[U['S%d_%s'%(i,x)] for x in l])]; worst=max(worst,max(abs(a-b) for a,b in zip(s,U['S%d'%i]))/max(1e-30,*map(abs,U['S%d'%i])))
    n=[("model.step.create",{"name":"N%d"%i,"procedure":{"type":"nonlinear_static","nonlinear_geometry":False,**({"continues_from":"N%d"%(i-1)} if i else {})},"boundary_conditions":b,"loads":l}) for i,(b,l) in enumerate(st)]
    try: run(c+n+[("solve.nonlinear",{"step":n[-1][1]['name']})]); w='NONLINEAR STEP SOLVED'
    except SystemExit as e: w=' '.join(str(e).split('error: ')[-1].split())[:200]
    return ('ok' if worst<1e-8 and 'shells and beams' in w else 'LOOK'),info,'%.1e | %s'%(worst,w)
if __name__=='__main__':
    from concurrent.futures import ThreadPoolExecutor as T; cnt={}
    with T(5) as ex:
        for v,i,t in ex.map(judge,range(int(sys.argv[1]),int(sys.argv[2]))):
            cnt[v]=cnt.get(v,0)+1
            if v!='ok' or '-v' in sys.argv: print(v,i,'\n    ',t,flush=True)
    print(cnt)
