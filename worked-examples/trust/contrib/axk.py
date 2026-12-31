"""1674 (heated shells and beams) and 1801 (frequencies under load) against exact and published values."""
import sys,math,os; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))+'/../..'); from fc import run
E,nu,al,rho=210000.,.3,1.2e-5,7.85e-9
def base(*c): return [("model.units",{"system":"mm-t-s-N-MPa"}),*c]
def mat(**k): return ("model.material.create",{"name":"Steel","elastic":{"type":"isotropic","young":E,"poisson":nu},"density":rho,"thermal":{"expansion":al,"reference_temperature":20},**k})
def W(r): return ' | '+'; '.join(w[:230] for w in r.get('warnings',[])) if r.get('warnings') else ' | no warning'
def bc(n,s,v): return ("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":s},"values":v})
def cylinder():
    R,t,L,dT=100.,2.,240.,50.; nc=120; zs=[0]; 
    while zs[-1]<L/2: zs.append(min(L/2,zs[-1]+max(1.,min(5.,zs[-1]*.15))))
    zs=zs+[L-z for z in reversed(zs[:-1])]
    N=[("mesh.node.add",{"label":1+i+nc*j,"xyz":[R*math.cos(2*math.pi*i/nc),R*math.sin(2*math.pi*i/nc),z]}) for j,z in enumerate(zs) for i in range(nc)]
    M=[("mesh.element.add",{"label":1+i+nc*j,"kind":"quad4","nodes":[1+i+nc*j,1+(i+1)%nc+nc*j,1+(i+1)%nc+nc*(j+1),1+i+nc*(j+1)]}) for j in range(len(zs)-1) for i in range(nc)]
    ne=nc*(len(zs)-1); mid=1+nc*(len(zs)//2)
    r=run(base(*N,*M,("model.set.create",{"name":"all","elements":list(range(1,ne+1)),"nodes":list(range(1,nc*len(zs)+1))}),("model.set.create",{"name":"a","nodes":[mid]}),("model.set.create",{"name":"b","nodes":[mid+nc//2]}),("model.set.create",{"name":"c","nodes":[mid+nc//4]}),
      mat(),("model.section.create",{"name":"s","set":"all","material":"Steel","kind":{"type":"shell","thickness":t}}),bc('A','a',[None,0,0,None,None,None]),bc('B','b',[None,0,0,None,None,None]),bc('C','c',[0,None,0,None,None,None]),
      ("model.load.create",{"name":"T","type":"temperature","target":{"set":"all"},"value":20,"thickness_difference":dT}),("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":["A","B","C"],"loads":["T"]}),("solve.static",{"step":"S"}),
      ("solve.probe",{"step":"S","at":[[R,0,L/2],[R,0,0]]})),timeout=900)
    s=E*al*dT/2/(1-nu); p=r[-1]['nodes']; print('cylinder, warmer on one side by 50: middle %.1f (exact %.1f), free end %.1f (exact %.1f) MPa%s'%(p[0]['von_mises'],s,p[1]['von_mises'],s*((1-nu)+math.sqrt(1-nu**2)/math.sqrt(3)),W(r[-2])))
def portal():
    L,b,dT=2000.,20.,60.; n=8; I=b**4/12
    pts=[(0,0,L*i/n) for i in range(n+1)]+[(L*i/n,0,L) for i in range(1,n+1)]+[(L,0,L-L*i/n) for i in range(1,n+1)]
    for th in ('euler_bernoulli','timoshenko'):
        c=base(*[("mesh.node.add",{"label":i+1,"xyz":p}) for i,p in enumerate(pts)],*[("mesh.element.add",{"label":i+1,"kind":"beam2","nodes":[i+1,i+2]}) for i in range(3*n)],("model.set.create",{"name":"all","elements":list(range(1,3*n+1)),"nodes":list(range(1,3*n+2))}),("model.set.create",{"name":"girder","nodes":list(range(n+1,2*n+2))}),("model.set.create",{"name":"feet","nodes":[1,3*n+1]}),("model.set.create",{"name":"foot","nodes":[1]}),
          mat(),("model.section.create",{"name":"s","set":"all","material":"Steel","kind":{"type":"beam","profile":{"type":"rectangle","width":b,"height":b},"orientation":[0,1,0]},"formulation":{"beam_theory":th}}),("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"feet"}}),
          ("model.load.create",{"name":"T","type":"temperature","target":{"set":"girder"},"value":20+dT}),("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":["fix"],"loads":["T"]}),("solve.static",{"step":"S"}),("results.reactions",{"step":"S","sets":["foot"],"about":[0,0,0]}))
        r=run(c); d=al*dT*L/2; M=4*E*I*d/L**2; H=6*E*I*d/L**3; x=r[-1]['sets'][0]; print('portal, girder %d warmer, %s: push at a foot %.4f, by hand %.4f N%s'%(dT,th,x['force'][0],H,W(r[-2])))
def plate():
    a,t,n=1000.,10.,24; D=E*t**3/12/(1-nu**2); Ncr=4*math.pi**2*D/a**2
    lab=lambda i,j:1+i+(n+1)*j; edge=[lab(i,j) for i in range(n+1) for j in range(n+1) if i in(0,n) or j in(0,n)]
    for k in (None,0.,1.,-.5,5.):
        for proc in ({"type":"static"},{"type":"nonlinear_static"}):
            if k is None and proc['type']!='static': continue
            N=0 if k is None else k*Ncr
            edges=[(0,'x0',[lab(0,j) for j in range(n+1)],-1),(0,'x1',[lab(n,j) for j in range(n+1)],1)]
            c=base(*[("mesh.node.add",{"label":lab(i,j),"xyz":[a*i/n,a*j/n,0]}) for j in range(n+1) for i in range(n+1)],*[("mesh.element.add",{"label":1+i+n*j,"kind":"quad4","nodes":[lab(i,j),lab(i+1,j),lab(i+1,j+1),lab(i,j+1)]}) for j in range(n) for i in range(n)],
              ("model.set.create",{"name":"all","elements":list(range(1,n*n+1))}),("model.set.create",{"name":"edge","nodes":edge}),("model.set.create",{"name":"x0","nodes":edges[0][2]}),("model.set.create",{"name":"x1","nodes":edges[1][2]}),("model.set.create",{"name":"x1in","nodes":edges[1][2][1:-1]}),("model.set.create",{"name":"x1out","nodes":[lab(n,0),lab(n,n)]}),("model.set.create",{"name":"o","nodes":[1]}),
              mat(),("model.section.create",{"name":"s","set":"all","material":"Steel","kind":{"type":"shell","thickness":t}}),bc('w','edge',[None,None,0,None,None,None]),bc('u','x0',[0]+[None]*5),bc('v','o',[None,0]+[None]*4),
              ("model.load.create",{"name":"F","type":"force","target":{"set":"x1in"},"vector":[N*a/n,0,0],"distribution":"per_node"}),("model.load.create",{"name":"G","type":"force","target":{"set":"x1out"},"vector":[N*a/n/2,0,0],"distribution":"per_node"}))
            if k is not None: c+=[("model.step.create",{"name":"P","procedure":proc,"boundary_conditions":["w","u","v"],"loads":["F","G"]})]
            c+=[("model.step.create",{"name":"V","procedure":{"type":"frequency","modes":3,**({"preload":"P"} if k is not None else {})},"boundary_conditions":["w","u","v"],"loads":[]}),("solve.frequency",{"step":"V"})]
            try: r=run(c,timeout=900)[-1]
            except SystemExit as e: print('plate',k,proc['type'],' '.join(str(e).split())[:400]); continue
            ex=sorted(math.sqrt(((D*math.pi**4*(p*p+q*q)**2/a**4)+N*(p*math.pi/a)**2)/(rho*t))/2/math.pi for p in range(1,4) for q in range(1,4))[:3]
            print('plate, tension %s of its buckling load, %s: %s Hz, exact %s%s'%(k,proc['type'],' '.join('%.2f'%m['frequency'] for m in r['modes']),' '.join('%.2f'%x for x in ex),W(r)))
def blade():
    # Wright, Smith, Thresher, Wang 1982, uniform cantilever, no hub, flapwise: Omega L^2 sqrt(rho A/EI)
    tab={0:3.5160,1:3.6816,2:4.1373,3:4.7973,4:5.5850,5:6.4495,6:7.3604}
    L,b,h=1000.,40.,10.
    for way,sz in (('flap',(L,b,h)),('lag',(L,h,b))):
        I=b*h**3/12; s=math.sqrt(E*I/(rho*b*h))/L**2
        for eta in (0,3,6):
            c=base(("mesh.block",{"body":"B","kind":"hex20","corners":[[0,-sz[1]/2,-sz[2]/2],[L,-sz[1]/2,-sz[2]/2],[L,sz[1]/2,-sz[2]/2],[0,sz[1]/2,-sz[2]/2],[0,-sz[1]/2,sz[2]/2],[L,-sz[1]/2,sz[2]/2],[L,sz[1]/2,sz[2]/2],[0,sz[1]/2,sz[2]/2]],"divisions":[40,2 if way=='flap' else 1,1 if way=='flap' else 2],"faces":{"6":"root"}}),
              ("model.set.create",{"name":"all","geometry":[{"body":"B"}]}),("model.set.create",{"name":"root","geometry":[{"body":"B","face":"root"}]}),mat(),("model.section.create",{"name":"s","set":"all","material":"Steel","kind":{"type":"solid"}}),("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"root"}}),
              *([("model.load.create",{"name":"spin","type":"centrifugal","angular_velocity":eta*s,"point":[0,0,0],"axis":[0,0,1]}),("model.step.create",{"name":"P","procedure":{"type":"static"},"boundary_conditions":["fix"],"loads":["spin"]})] if eta else []),
              ("model.step.create",{"name":"V","procedure":{"type":"frequency","modes":1,**({"preload":"P"} if eta else {})},"boundary_conditions":["fix"],"loads":[]}),("solve.frequency",{"step":"V"}))
            r=run(c,timeout=900)[-1]; m=r['modes'][0]['frequency']*2*math.pi/s; ex=tab[eta] if way=='flap' else math.sqrt(tab[eta]**2-eta**2); print('blade spinning at %d, %s: %.3f, published %.3f%s'%(eta,'out of the plane of rotation' if way=='flap' else 'in the plane of rotation',m,ex,W(r)))
for f in (cylinder,portal,plate,blade):
    if sys.argv[1:] and f.__name__ not in sys.argv[1:]: continue
    try: f()
    except (SystemExit,KeyError,IndexError,TypeError) as e: print(f.__name__,'FAILED',type(e).__name__,str(e)[-600:])
