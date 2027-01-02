from b import *
# ---------- T1: hot spot in a square plate; quarter: disc r<1, ring r 1..1.. to the square 10 ----------
def T1(k,n):
    kind,f=el(k); c=[units("mm-t-s-N-MPa")]
    if k in P2:
        B=[("Hot",[[0,0,0],[.5,0,0],[.42,.42,0],[0,.5,0]],[n,n],[]),("Hot",[[.5,0,0],[1,0,0],[math.sqrt(.5)]*2+[0],[.42,.42,0]],[n,n],[{"corners":[2,3],"arc":{"center":[0,0,0]}}]),("Hot",[[.42,.42,0],[math.sqrt(.5)]*2+[0],[0,1,0],[0,.5,0]],[n,n],[{"corners":[2,3],"arc":{"center":[0,0,0]}}]),
           ("Cold",[[1,0,0],[10,0,0],[10,10,0],[math.sqrt(.5)]*2+[0]],[4*n,n],[{"corners":[1,4],"arc":{"center":[0,0,0]}}]),("Cold",[[math.sqrt(.5)]*2+[0],[10,10,0],[0,10,0],[0,1,0]],[4*n,n],[{"corners":[1,4],"arc":{"center":[0,0,0]}}])]
        for i,(b,co,d,e) in enumerate(B):
            e=e+([{"corners":[1,2],"name":"y0"}] if i in(0,1,3) else [])+([{"corners":[3,4],"name":"x0"}] if i in (2,4) else [{"corners":[1,4],"name":"x0"}] if i==0 else [])
            c.append(("mesh.block",{"body":b,"kind":kind,"corners":co,"divisions":d,**({"bias":[30,1]} if b=='Cold' else {}),"edges":e,"vertices":{"1":"D"} if i==3 else {}}))
        c+=sets(all=[("Hot","face","area"),("Cold","face","area")],hot=[("Hot","face","area")],x0=[("Hot","edge","x0"),("Cold","edge","x0")],y0=[("Hot","edge","y0"),("Cold","edge","y0")],cold=[("Cold","face","area")],D=[("Cold","vertex","D")])+[sec({"type":"plane_stress","thickness":1.},f)]
    c=[x for x in c if x[0]!='model.section.create']; c+=[mat(1e5,.3,n='Hot',thermal={"expansion":1e-5,"reference_temperature":0.}),mat(1e5,.3,n='Cold',thermal={"expansion":1e-15,"reference_temperature":0.}),sec({"type":"plane_stress","thickness":1.},f,'hot','Hot'),sec({"type":"plane_stress","thickness":1.},f,'cold','Cold'),sym('x0','x'),sym('y0','y'),("model.load.create",{"name":"T","type":"temperature","target":{"set":"all"},"value":100.}),step({"type":"static"},['x0','y0'],['T'])]
    e1=3*n*n*(2 if kind[:3]=='tri' else 1)+1; r=run(c+[("solve.static",{"step":"S"}),("solve.probe",{"step":"S","set":"D","elements":[e1,e1+1]})]); p=r[-1]
    q=p['elements']; v=[q[0]['stress'][0][1]]+([q[1]['stress'][0][1]] if kind[:3]=='tri' else []); return sum(v)/len(v)
# ---------- T4, T3, T2: heat in a block ----------
def box(k,n,L,d,names,b='B'): return ("mesh.block",{"body":b,"kind":el(k)[0],"corners":[[x,y,z] for z in (0,L[2]) for x,y in ((0,0),(L[0],0),(L[0],L[1]),(0,L[1]))],"divisions":d,"faces":names})
def heat(c,sets_,loads,bcs,**tr): return c+sets(all=[("B",None,None)],**{s:[("B","face",s)] for s in sets_})+loads+bcs
def T4(k,n):
    "0.6 x 1.0 m, 100 C below, convection h 750 to 0 C right and above, left insulated; T at (0.6,0.2)"
    c=[units(temperature="\u00b0C"),box(k,n,(.6,1.,.2/n),[3*n,5*n,1],{"3":"AB","4":"BC","5":"CD"})]+sets(all=[("B",None,None)],AB=[("B","face","AB")],conv=[("B","face","BC"),("B","face","CD")])
    c+=[mat(1e9,.3,thermal={"conductivity":52.}),sec({"type":"solid"}),("model.boundary_condition.create",{"name":"AB","type":"temperature","target":{"set":"AB"},"value":100.}),("model.load.create",{"name":"c","type":"convection","set":"conv","film":750.,"sink":0.}),step({"type":"heat_transfer"},['AB'],['c'])]
    r=run(c+[("solve.heat",{"step":"S"}),("solve.probe",{"step":"S","at":[[.6,.2,0]]})]); return r[-1]['nodes'][0]['temperature']
def T3(k,n,dt=.25,theta=.5):
    "bar 0.1 m, 0 C at A, 100 sin(pi t/40) C at B; T at 0.08 m after 32 s"
    c=[units(temperature="K"),box(k,n,(.1,.01,.01),[5*n,1,1],{"6":"A","4":"B"})]+sets(all=[("B",None,None)],A=[("B","face","A")],E=[("B","face","B")])
    c+=[mat(1e9,.3,7200.,thermal={"conductivity":35.,"specific_heat":440.5}),sec({"type":"solid"}),("model.amplitude.create",{"name":"s","type":"periodic","frequency":pi/40,"a0":0,"terms":[{"a":0,"b":1}]}),("model.boundary_condition.create",{"name":"A","type":"temperature","target":{"set":"A"},"value":0.}),("model.boundary_condition.create",{"name":"E","type":"temperature","target":{"set":"E"},"value":100.,"amplitude":"s"}),step({"type":"heat_transfer","transient":{"end_time":32,"increment":dt,"theta":theta,"initial_temperature":0}},['A','E'],[])]
    r=run(c+[("solve.heat",{"step":"S"}),("solve.probe",{"step":"S","at":[[.08,0,0]]})]); return r[-1]['nodes'][0]['temperature']
def T2(k,n):
    c=[units(temperature="K"),box(k,n,(.1,.01,.01),[5*n,1,1],{"6":"A","4":"B"})]+sets(all=[("B",None,None)],A=[("B","face","A")],E=[("B","face","B")])
    c+=[mat(1e9,.3,7850.,thermal={"conductivity":55.6,"specific_heat":460.}),sec({"type":"solid"}),("model.boundary_condition.create",{"name":"A","type":"temperature","target":{"set":"A"},"value":1000.}),("model.load.create",{"name":"r","type":"radiation","set":"E","emissivity":.98,"ambient":300.}),step({"type":"heat_transfer"},['A'],['r'])]
    r=run(c+[("solve.heat",{"step":"S"}),("solve.probe",{"step":"S","at":[[.1,0,0]]})]); return r[-1]['nodes'][0]['temperature']
def exact():
    # T2: k (1000 - T)/L = eps s (T^4 - 300^4)
    a,b=300.,1000.
    for _ in range(200): m=(a+b)/2; a,b=(m,b) if 55.6*(1000-m)/.1>.98*5.67e-8*(m**4-300**4) else (a,m)
    # T3: u = f x/L + sum b_n sin(n pi x/L), b_n' = -l b_n - f' 2(-1)^(n+1)/(n pi)
    D=35/(440.5*7200); w=pi/40; t,x,L=32.,.08,.1; u=100*math.sin(w*t)*x/L
    for n in range(1,4001): l=D*(n*pi/L)**2; u+=-2*(-1)**(n+1)/(n*pi)*100*w*(l*math.cos(w*t)+w*math.sin(w*t)-l*math.exp(-l*t))/(l*l+w*w)*math.sin(n*pi*x/L)
    # T4: cosines in x with m tan(m a) = h/k; above, the same convection
    H=750/52.; A,B=.6,1.; T=0.
    for i in range(400):
        p,q=i*pi/A+1e-12,(i+.5)*pi/A-1e-12
        for _ in range(200): m=(p+q)/2; p,q=(m,q) if m*math.tan(m*A)<H else (p,m)
        c=100*(math.sin(m*A)/m)/(A/2+math.sin(2*m*A)/(4*m)); s=B-.2; e=lambda z:math.exp(m*(z-B)); num=(m*(1+math.exp(-2*m*s))+H*(1-math.exp(-2*m*s)))/2*math.exp(m*(s-B)); den=(m*(1+math.exp(-2*m*B))+H*(1-math.exp(-2*m*B)))/2; T+=c*math.cos(m*A)*num/den
    return dict(T2=a,T3=u,T4=T)
if __name__=='__main__':
    print('exact',exact(),flush=True)
    for k in P2: print('T1  %-9s'%k,['%.2f'%T1(k,n) for n in (2,4,8)],'target 50',flush=True)
    for k in P3:
        if k=='hex8 IM': continue
        print('T2  %-9s'%k,['%.2f'%T2(k,n) for n in (1,2)],'target 927'); print('T3  %-9s'%k,['%.3f'%T3(k,n) for n in (1,2,4)],'target 36.60',flush=True); print('T4  %-9s'%k,['%.3f'%T4(k,n) for n in (1,2,4)],'target 18.3',flush=True)
