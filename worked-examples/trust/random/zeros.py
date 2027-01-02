"""Inputs that take a curve, a unit or an offset, each against a hand value, in random units. A bar 40 x 10 x 10 mm."""
import sys,os,math,random; W=os.path.expanduser('~/fieldcraft-notes/we-tree/worked-examples'); sys.path[:0]=[W,W+'/trust/random']
import world as w; from world import Units,Mesh
SB=5.670374419e-11   # W/mm2K4 in t mm s: 5.67e-8 W/m2K4 = 5.67e-8 kg/s3K4 -> t/s3: 1e-3
def bar(U,kind,thermal=True,tdep=None,ref=20.,n=(4,1,1)):
    m=Mesh(1e-4); fac,nod,nd=w.solid(m,'b',lambda a,b,c:(40*a,10*b,10*c),n,kind)
    P={"name":"M","elastic":{"type":"isotropic","young":U(2e5,-1,1,-2),"poisson":0.},"density":U(8e-9,-3,1)}
    th={"conductivity":U(50.,1,1,-3,-1),"specific_heat":U(5e8,2,0,-2,-1),"expansion":U(1.2e-5,0,0,0,-1)}
    if ref is not None: th["reference_temperature"]=U.temp(ref)
    P["thermal"]=th
    if tdep: P["temperature_dependent"]=tdep
    import tempfile; f=tempfile.mktemp(suffix='.inp')
    m.xyz=[[x*U.L for x in p] for p in m.xyz]; m.write(f)
    return m,fac,nod,nd,f,P
def base(U,kind,**k):
    m,fac,nod,nd,f,P=bar(U,kind,**k)
    c=[("deck.read",{"format":"abaqus","units":U.name,"path":f}),U.cmd(),("model.material.create",P),("model.set.create",{"name":"e","elements":m.sets['b']}),("model.section.create",{"name":"s","set":"e","material":"M","kind":{"type":"solid"}})]
    S=lambda a,**kw: c.append(("model.set.create",{"name":a,**kw}))
    for ax,a in enumerate('xyz'):
        for s in (0,1): S('f'+a+str(s),faces=fac(ax,s)); S('n'+a+str(s),nodes=nod(ax,s))
    return m,c
def amp(r,T):
    """a random curve over a step of length T, with its integral and its value"""
    k=r.choice(['tabular','smooth_step','periodic','short','late'])
    if k in('tabular','short','late'):
        a,b={'tabular':(0,T),'short':(0,T*r.uniform(.3,.7)),'late':(T*r.uniform(.2,.5),T)}[k]; n=r.randint(2,5); t=sorted([a,b]+[r.uniform(a,b) for _ in range(n-2)]); v=[r.uniform(-.5,2) for _ in t]
        P=lambda U:{"type":"tabular","points":[{"time":U(x,0,0,1),"value":y} for x,y in zip(t,v)]}
        def f(x):
            if x<=t[0]: return v[0]
            for i in range(1,len(t)):
                if x<=t[i]: return v[i-1]+(v[i]-v[i-1])*(x-t[i-1])/(t[i]-t[i-1])
            return v[-1]
    elif k=='smooth_step':
        a,b=T*r.uniform(0,.4),T*r.uniform(.5,1.3); u,v=r.uniform(-1,1),r.uniform(-1,2); P=lambda U:{"type":"smooth_step","start_time":U(a,0,0,1),"start_value":u,"end_time":U(b,0,0,1),"end_value":v}
        def f(x): q=min(1,max(0,(x-a)/(b-a))); return u+(v-u)*q**3*(10-15*q+6*q*q)
    else:
        om=2*math.pi/T*r.uniform(.5,3); a0=r.uniform(-1,1); A,B=r.uniform(-1,1),r.uniform(-1,1); s=T*r.uniform(0,.3); P=lambda U:{"type":"periodic","frequency":U(om,0,0,-1),"start_time":U(s,0,0,1),"a0":a0,"terms":[{"a":A,"b":B}]}
        f=lambda x:a0 if x<s else a0+A*math.cos(om*(x-s))+B*math.sin(om*(x-s))
    return k,P,f
def integ(f,T,n=4000): h=T/n; return h*(sum(f(i*h) for i in range(1,n))+(f(0)+f(T))/2)
def integ2(f,T,n=4000):
    h=T/n; v=s=0.
    for i in range(n): a,b=f(i*h),f((i+1)*h); s+=v*h+(2*a+b)*h*h/6; v+=(a+b)*h/2
    return s
mean=lambda q,k='temperature': sum(n[k] for n in q['nodes'])/len(q['nodes'])
def judge(seed):
    r=random.Random(seed); U=Units(r.choice(list(Units.P)),r.choice(['K','°F','°C'])); kind=r.choice(['hex8','hex20','tet10','tet4']); which=CASES[seed%len(CASES)]; o=which(r,U,kind); return which.__name__,U.name+' '+U.deg+' '+kind,o
def rel(got,want,scale=None): return abs(got-want)/max(abs(scale if scale is not None else want),1e-12)
W_=lambda q:[x for a in q for x in (a['warnings'] if isinstance(a,dict) and isinstance(a.get('warnings'),list) else []) if 'not active' not in x and 'have no section' not in x and 'supplied and removed' not in x]
def heatup(r,U,kind):
    """insulated bar, a flux or a source that follows a curve: mean temperature rises by the heat put in"""
    T=r.uniform(5,50); kd,P,f=amp(r,T); T0=r.uniform(-20,80); m,c=base(U,kind); q=r.uniform(5,50); src=r.random()<.5; n=100
    c+=[("model.amplitude.create",{"name":"a",**P(U)}),("model.load.create",{"name":"q","type":"heat_source","set":"e","power":U(q/40,-1,1,-3),"amplitude":"a"} if src else {"name":"q","type":"surface_flux","set":"fx0","flux":U(q,0,1,-3),"amplitude":"a"}),
        ("model.step.create",{"name":"S","procedure":{"type":"heat_transfer","transient":{"end_time":U(T,0,0,1),"increment":U(T/n,0,0,1),"initial_temperature":U.temp(T0)}},"boundary_conditions":[],"loads":["q"]}),("solve.heat",{"step":"S"}),("model.set.create",{"name":"n","nodes":list(range(1,len(m.xyz)+1))}),("solve.probe",{"step":"S","set":"n"})]
    k=[p for a,p in c if a=='model.material.create'][0]['thermal']; k['conductivity']=U(5e5,1,1,-3,-1)
    x=w.run(c); 
    if isinstance(x,str): return 'REFUSED',x
    dT=q*100*integ(f,T)/(8e-9*5e8*4000); got=mean(x[-1]); want=U.temp(T0+dT); e=rel(got,want,max(abs(dT),.5*q*100*T/16000)*U.Q); return ('ok' if e<.02 else 'LOOK'),kd,'got %.4f want %.4f (%.1e)'%(got,want,e),W_(x)
def table_k(r,U,kind):
    """steady, conductivity from a table, ends beyond it or not"""
    t=sorted(r.uniform(-50,400) for _ in range(r.randint(2,5))); v=[r.uniform(10,90) for _ in t]; Ta,Tb=r.uniform(-50,450),r.uniform(-50,450)
    def k(x):
        if x<=t[0]: return v[0]
        for i in range(1,len(t)):
            if x<=t[i]: return v[i-1]+(v[i]-v[i-1])*(x-t[i-1])/(t[i]-t[i-1])
        return v[-1]
    out=min(Ta,Tb)<t[0]-15 or max(Ta,Tb)>t[-1]+15
    m,c=base(U,kind,n=(24,1,1),tdep={"conductivity":[[U.temp(a),U(b,1,1,-3,-1)] for a,b in zip(t,v)]})
    c+=[("model.boundary_condition.create",{"name":"A","type":"temperature","target":{"set":"nx0"},"value":U.temp(Ta)}),("model.boundary_condition.create",{"name":"B","type":"temperature","target":{"set":"nx1"},"value":U.temp(Tb)}),
        ("model.step.create",{"name":"S","procedure":{"type":"heat_transfer"},"boundary_conditions":["A","B"],"loads":[]}),("solve.heat",{"step":"S"}),("solve.probe",{"step":"S","set":"nx0"})]
    x=w.run(c)
    if isinstance(x,str): return 'REFUSED',x
    h=(Tb-Ta)/2000; I=sum(k(Ta+h*(i+.5)) for i in range(2000))*h; want=-I/40; fl=[n['heat_flux'][0]/U(1,0,1,-3) for n in x[-1]['nodes']]; got=x[-2]['heat_flows']; Q=[abs(b['heat']) for b in got['boundary_conditions']][0]/U(1,2,1,-3)/100 if 'boundary_conditions' in got else abs(sum(fl)/len(fl)); e=rel(Q,abs(want)); wn=W_(x); return ('ok' if e<.02 and (bool(wn) or not out) else 'LOOK'),'outside' if out else 'inside','got %.4f want %.4f (%.1e)'%(Q,abs(want),e),wn
def film_rad(r,U,kind):
    """steady, one temperature: source against film and radiation"""
    Ts,Ta,h,e_,p=r.uniform(-50,300),r.uniform(-100,300),r.uniform(.01,1),r.uniform(.1,1),r.uniform(0,.5)
    m,c=base(U,kind); [q for a,q in c if a=='model.material.create'][0]['thermal']['conductivity']=U(5e6,1,1,-3,-1)
    c+=[("model.load.create",{"name":"f","type":"convection","set":"fy0","film":U(h,0,1,-3,-1),"sink":U.temp(Ts)}),("model.load.create",{"name":"r","type":"radiation","set":"fy1","emissivity":e_,"ambient":U.temp(Ta)}),("model.load.create",{"name":"s","type":"heat_source","set":"e","power":U(p,-1,1,-3)}),
        ("model.step.create",{"name":"S","procedure":{"type":"heat_transfer"},"boundary_conditions":[],"loads":["f","r","s"]}),("solve.heat",{"step":"S"}),("solve.probe",{"step":"S","set":"nx0"})]
    x=w.run(c)
    if isinstance(x,str): return 'REFUSED',x
    g=lambda T:h*400*(T-Ts)+e_*SB*400*((T+273.15)**4-(Ta+273.15)**4)-p*4000; a,b=-273.,5000.
    for _ in range(100): q=(a+b)/2; a,b=(q,b) if g(q)<0 else (a,q)
    got,want=mean(x[-1]),U.temp(a); e=abs(got-want)/U.Q; return ('ok' if e<.05 else 'LOOK'),'','got %.3f want %.3f'%(got,want),W_(x)
def thermal(r,U,kind):
    """held bar: static, and nonlinear with a path for the whole step; stress-free temperature, a field as a formula in its own unit"""
    ref=r.uniform(-30,200); T=r.uniform(-50,300); field=r.random()<.5; d=r.choice(['K','°C','°F']); m,c=base(U,kind,ref=ref); V=Units('mm-t-s-N-MPa',d)
    a,b=r.uniform(-50,200),r.uniform(-3,3)   # field: a + b x
    ld={"name":"t","type":"temperature_field","target":{"set":"n"},"expression":"%.9g + %.9g*x"%(V.temp(a),b*V.Q),"length_unit":"mm","temperature_unit":d} if field else {"name":"t","type":"temperature","target":{"set":"n"},"value":U.temp(T)}
    mT=a+b*20 if field else T; lp=r.random()<.5; f2=r.uniform(-1,1)
    c+=[("model.set.create",{"name":"n","nodes":list(range(1,len(m.xyz)+1))}),("model.load.create",ld)]
    for n,s in (('hx','nx0'),('kx','nx1')): c.append(("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":s},"values":[0,None,None,None,None,None]}))
    c+=[("model.boundary_condition.create",{"name":"y","type":"symmetry","target":{"set":"ny0"},"plane":"y"}),("model.boundary_condition.create",{"name":"z","type":"symmetry","target":{"set":"nz0"},"plane":"z"})]; B=['hx','kx','y','z']
    P={"type":"nonlinear_static","nonlinear_geometry":False,"initial_increment":.25,"max_increment":.25}
    if lp: P["load_path"]=[[0,0],[.5,1],[1,f2]]
    c+=[("model.step.create",{"name":"L","procedure":{"type":"static"},"boundary_conditions":B,"loads":["t"]}),("model.step.create",{"name":"N","procedure":P,"boundary_conditions":B,"loads":["t"]}),("solve.static",{"step":"L"}),("results.reactions",{"step":"L","sets":["nx1"]}),("solve.nonlinear",{"step":"N"}),("solve.history",{"step":"N","sets":["nx1"]})]
    x=w.run(c)
    if isinstance(x,str): return 'REFUSED',x
    want=-2e5*1.2e-5*(mT-ref)*100; F=U(1,1,1,-2); s=x[-3]['sets'][0]['force'][0]/F; h=x[-1]; lf=h['load_factor']; R=[z[0]/F for z in h['sets'][0]['reaction']]; sc=max(abs(want),2400*5); e=max([rel(s,want,sc)]+[rel(q,want*l,sc) for l,q in zip(lf,R)]); endf=lf[-1]
    return ('ok' if e<1e-3 and abs(endf-(f2 if lp else 1))<1e-9 else 'LOOK'),('field ' if field else 'one ')+('path' if lp else 'ramp'),'static %.2f nl %s want %.2f (%.1e)'%(s,[round(q,1) for q in R],want,e),W_(x)
def diff(r,U,kind):
    """the difference of two temperature states, and limits"""
    a,b=r.uniform(-50,300),r.uniform(-50,300); m,c=base(U,kind)
    for n,v in (('A',a),('B',b)): c+=[("model.boundary_condition.create",{"name":n,"type":"temperature","target":{"set":"nx0"},"value":U.temp(v)}),("model.step.create",{"name":n,"procedure":{"type":"heat_transfer"},"boundary_conditions":[n],"loads":[]}),("solve.heat",{"step":n})]
    c+=[("results.difference",{"step":"A","minus":"B","field":"temperature"})]; x=w.run(c)
    if isinstance(x,str): return 'REFUSED',x
    d=x[-1]; got=d['max']['difference']; want=(a-b)*U.Q; return ('ok' if abs(got-want)<1e-3 else 'LOOK'),'','got %.4f want %.4f unit %s'%(got,want,d.get('unit') or d.get('units')),W_(x)
def explicit(r,U,kind):
    """a loose body under a load that follows a curve, and one pulled by a prescribed movement"""
    kind=r.choice(['hex8','tet4']); T=r.uniform(5e-4,3e-3); kd,P,f=amp(r,T); m,c=base(U,kind); how=r.choice(['gravity','force','pressure','body','move']); g=r.uniform(1e6,1e7); v0=r.uniform(-500,500) if how!='move' else 0; rho=8e-9; M=rho*4000
    L={'gravity':{"type":"gravity","acceleration":[U(g,1,0,-2),0,0]},'force':{"type":"force","target":{"set":"nx0"},"vector":[U(M*g,1,1,-2),0,0]},'pressure':{"type":"pressure","set":"fx0","magnitude":U(M*g/100,-1,1,-2)},'body':{"type":"body_force","set":"e","vector":[U(rho*g,-2,1,-2),0,0]}}
    [p for a,p in c if a=='model.section.create'][0].update({'formulation':{'integration':'reduced'}} if kind=='hex8' else {}); pr={"type":"explicit_dynamic","end_time":U(T,0,0,1),"history_nodes":"nx0"}; bc,ld=[],[]; c.append(("model.amplitude.create",{"name":"a",**P(U)}))
    if how=='move': c.append(("model.boundary_condition.create",{"name":"m","type":"displacement","target":{"set":"n"},"values":[U(3.,1),0,0,None,None,None],"amplitude":"a"})); bc=['m']
    else: c.append(("model.load.create",{"name":"l",**L[how],"amplitude":"a"})); ld=['l']; pr["initial_velocities"]=[{"set":"n","velocity":[U(v0,1,0,-1),0,0]}]
    i=next(k for k,z in enumerate(c) if z[0]=='model.set.create'); c.insert(i,("model.set.create",{"name":"n","nodes":list(range(1,len(m.xyz)+1))}))
    c+=[("model.step.create",{"name":"S","procedure":pr,"boundary_conditions":bc,"loads":ld}),("solve.explicit",{"step":"S"}),("solve.probe",{"step":"S","set":"n"})]; x=w.run(c)
    if isinstance(x,str): return 'REFUSED',x
    got=sum(n['displacement'][0] for n in x[-1]['nodes'])/len(x[-1]['nodes'])/U.L; want=3*(f(T)-f(0)) if how=='move' else v0*T+g*integ2(f,T); sc=3 if how=='move' else max(abs(want),.1*g*T*T/2); e=rel(got,want,sc); return ('ok' if e<.02 else 'LOOK'),how+' '+kd,'got %.5f want %.5f (%.1e)'%(got,want,e),W_(x)
CASES=[heatup,table_k,film_rad,thermal,diff,explicit]
if __name__=='__main__':
    from concurrent.futures import ThreadPoolExecutor as T; cnt={}
    with T(5) as ex:
        for s,(n,u,o) in zip(range(int(sys.argv[1]),int(sys.argv[2])),ex.map(judge,range(int(sys.argv[1]),int(sys.argv[2])))):
            cnt[n,o[0]]=cnt.get((n,o[0]),0)+1
            if o[0]!='ok' or '-v' in sys.argv: print(s,n,u,*[str(z)[:330] for z in o],flush=True)
    print(cnt)
