import sys,math; sys.path.insert(0,'..'); from fc import run
E,NU=210000.,.3
def model(ne=10,plates=False,rigid=False,sway=None,haunch=True,ehf=600.,theory='timoshenko'):
    L=30000;h=6000;t=math.tan(math.radians(5));c=[];N=[];El=[]
    def node(x,y): N.append((x,y)); return len(N)
    tab=[(0,15045,2005.00e6),(685,13870,1440.31e6),(1370,12686,981.15e6),(2055,11501,622.58e6),(2740,9880,337.40e6)]
    def hs(s): # s along rafter from column face
        s=max(0,min(2740,s))
        for (a,A,I),(b,B,J) in zip(tab,tab[1:]):
            if s<=b: f=(s-a)/(b-a); return A+f*(B-A),(I**(1/3)+f*(J**(1/3)-I**(1/3)))**3
    if plates: # the shell model's plates, without fillets
        def sec(h,b,w,f): return 2*b*f+(h-2*f)*w,(b*h**3-(b-w)*(h-2*f)**3)/12
        col_=(*sec(500,200,10.2,16),468*10.2); raf_=(*sec(450,190,9.4,14.6),420*9.4)
        def hs(s):
            d=503*(1-max(0,min(2740,s))/2740); P=[(190*14.6,217.7,14.6),(420.8*9.4,0,420.8),(190*14.6,-217.7,14.6)]
            if d>9: P+=[((d-8.6)*11.1,-225-(d-8.6)/2,d-8.6),(210*17.2*min(1,d/17.2),-225-d+8.6,17.2)]
            A=sum(p[0] for p in P);y=sum(p[0]*p[1] for p in P)/A
            return A,sum(p[0]*(p[2]**2/12+(p[1]-y)**2) for p in P)
    else: col_=(11600.,482.0e6,5987.); raf_=(9880,337.4e6,5085.)
    # columns, node at 5275
    ys=[5275*i/ne for i in range(ne+1)]+[5275+725*i/2 for i in (1,2)]
    left=[node(0,y) for y in ys]; right=[node(L,y) for y in ys]
    secs={}
    def el(a,b,key): El.append((a,b)); secs.setdefault(key,[]).append(len(El))
    for col in (left,right):
        for a,b in zip(col,col[1:]):
            r=rigid and N[a-1][1]>=5275; el(a,b,('kn',col_[0]*rigid,col_[1]*(50 if r else 1),col_[2]*(rigid if r else 1)) if r else ('col',*col_))
    cs=math.cos(math.radians(5)); xh=3020.; m=16
    xs=[260+ (xh-260)*i/m for i in range(m+1)]; xs=[0.]+xs+[xh+(L/2-xh)*i/(4*ne) for i in range(1,4*ne+1)]
    for side,col in ((0,left),(1,right)):
        prev=col[-1]
        ids=[prev]
        for x in xs[1:]:
            if side and x==L/2: n=apex
            else: n=node(L-x if side else x,h+x*t)
            if not side and x==L/2: apex=n
            ids.append(n)
        for k in range(len(ids)-1):
            xm=(xs[k]+xs[k+1])/2
            if rigid and xm<250: A,I=hs(0); key=('h%d'%k,A*rigid,I*50,A*.5*rigid)
            elif haunch and xm<xh: A,I=hs((xm-250)/cs); key=('h%d'%k,A,I,A*.5)
            else: key=('raf',*raf_)
            el(ids[k],ids[k+1],key)
        if side: rr=ids
        else: rl=ids
    c.append(("mesh.nodes",0))
    c=[("mesh.node.add",{"label":i+1,"xyz":[x,y,0]}) for i,(x,y) in enumerate(N)]
    c+=[("mesh.element.add",{"label":i+1,"kind":"beam2","nodes":list(e)}) for i,e in enumerate(El)]
    c.append(("model.material.create",{"name":"S","elastic":{"type":"isotropic","young":E,"poisson":NU},"density":7.85e-9}))
    allset={"name":"all","elements":list(range(1,len(El)+1))}; c.append(("model.set.create",allset))
    loads=[]
    for (k,A,I,As),els in secs.items():
        c.append(("model.set.create",{"name":k,"elements":els}))
        c.append(("model.section.create",{"name":k,"set":k,"material":"S","kind":{"type":"beam","profile":{"type":"general","area":A,"iy":I,"iz":I/20,"torsion":1e6,"shear_y":As,"shear_z":As},"orientation":[0,0,1]},"formulation":{"beam_theory":theory}}))
        # local 2 (z) must lie in the frame plane: iy = int z^2
        if k not in('col','kn'):
            w=(1.35*2.16+1.5*4.45)*cs # N/mm along the slope
            c.append(("model.load.create",{"name":"q"+k,"type":"body_force","set":k,"vector":[0,-w/A,0]})); loads.append("q"+k)
    c.append(("model.load.create",{"name":"g","type":"gravity","acceleration":[0,-9810*1.35,0]})); loads.append("g")
    c.append(("model.set.create",{"name":"bases","nodes":[left[0],right[0]]}))
    c.append(("model.set.create",{"name":"tops","nodes":[left[-1],right[-1]]}))
    for n,i in(("bl",left[0]),("br",right[0]),("tl",left[-1]),("ap",apex)): c.append(("model.set.create",{"name":n,"nodes":[i]}))
    c.append(("model.boundary_condition.create",{"name":"pin","type":"displacement","target":{"set":"bases"},"values":[0,0,0,0,0,None]}))
    c.append(("model.boundary_condition.create",{"name":"plane","type":"displacement","target":{"set":"all"},"values":[None,None,0,0,0,None]}))
    c.append(("model.load.create",{"name":"ehf","type":"force","target":{"set":"tops"},"vector":[2*(sway or ehf),0,0]}))
    if sway:
        c.append(("model.spring.create",{"name":"base","type":"spring","stiffness":.1*4*E*482e6/6000,"first":{"set":"bases"},"direction":{"dof":6}}))
        loads=[]
    c.append(("model.step.create",{"name":"U","procedure":{"type":"static"},"boundary_conditions":["pin","plane"],"loads":loads+["ehf"]}))
    c.append(("solve.static",{"step":"U"}))
    n0=len(c)
    c.append(("results.reactions",{"step":"U","sets":["bl","br"]}))
    c.append(("solve.probe",{"step":"U","nodes":[left[-1],right[-1],apex],"elements":list(range(1,len(El)+1))}))
    return c,dict(left=left,right=right,rl=rl,rr=rr,El=El,N=N,ne=ne,apex=apex)
if __name__=="__main__":
    import json
    for kw in ({},{'haunch':False},{'theory':'euler_bernoulli'}):
        c,g=model(**kw); r=run(c,'portal/beam.json' if 0 else None)
        rx,p=r[-2:]
        print(kw,[ (s['set'],[round(v/1e3,2) for v in s['force']]) for s in rx['sets']])
        els={e['label'] if 'label' in e else e['element']:e for e in p['elements']}
        print(json.dumps(p['nodes'][2])[:300]); print(json.dumps(p['elements'][0])[:600]) if not kw else 0
