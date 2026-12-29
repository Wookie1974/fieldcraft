"""Aluminium panel with a central hole pulled until the whole net section yields, and let go again: G. E. Griffith, NACA TN 1705 (1948). Units inch, pound."""
import sys,math; sys.path.insert(0,'..'); from fc import *
R,W,L,E,NU=2.,12.,29.,10.5e6,1/3; NET=24.*.0892-4.*.0892
T=.0892
# tension curve: from the report's Fig. 5 (stress and strain factor at the same load), and by eye through the middle of Fig. 4
F5=[(.00447,46900),(.0050,49600),(.0069,52500),(.0097,53300),(.0135,54000),(.0185,55000),(.0251,57600),(.0338,60500),(.045,64000)]
F4=[(.00447,46900),(.0050,50500),(.0060,53000),(.0100,54900),(.0150,56500),(.0250,58900),(.0373,61500),(.045,63100)]
# the lowest and the highest coupon of Fig. 4
LOW=[(.0042,44500),(.0050,47500),(.0060,49800),(.0080,51800),(.0100,53000),(.0150,54800),(.0274,58300),(.0373,61000),(.045,63000)]
HIGH=[(.0048,50500),(.0055,54500),(.0070,56200),(.0100,57200),(.0204,60000),(.0373,64000),(.045,65800)]
MEAS=[(10,1.4),(30,4.15),(40,5.9),(45,6.95),(50,8.6),(55,10.1),(57,11.5),(64,14.8),(65,15.1),(73,19.3),(75,20.5),(80,24.1),(82,24.6),(91,37.3)]   # kips, 1e-3, Fig. 3 (+-0.2)
def solve(curve,nth=24,q='C3D20R',geom=False,loads=None,full=False):
    m=Mesh(tol=1e-6)
    def ring(i,j):
        th=math.pi/2*i/(2*nth); c,s=math.cos(th),math.sin(th); k=W/max(c,s); u=rr[j//2] if j%2==0 else (rr[j//2]+rr[j//2+1])/2; return ((1-u)*R*c+u*k*c,(1-u)*R*s+u*k*s,0.)
    rr=graded(0,1,math.pi*R/2/nth/(W-R)*.7,.15)
    # one layer of bricks, half the sheet's thickness
    N=[(0,0),(0,2),(2,2),(2,0),(0,1),(1,2),(2,1),(1,0)]
    flat=q.startswith('CPS')
    def brick(P): # P: the quad's 8 points
        if flat: return m.add(q[:4],[m.node((p[0],p[1],0.)) for p in P[:8 if q[3]=='8' else 4]],'p')
        h=T/2; z=lambda p,v:m.node((p[0],p[1],v)); n=[z(p,0.) for p in P[:4]]+[z(p,h) for p in P[:4]]
        if q=='C3D20R': n+=[z(p,0.) for p in P[4:]]+[z(p,h) for p in P[4:]]+[z(p,h/2) for p in P[:4]]
        return m.add('C3D20' if q=='C3D20R' else 'C3D8',n,'p')
    for a in range(nth):
        for b in range(len(rr)-1): brick([ring(2*a+x,2*b+y) for x,y in N])
    ys=sorted({round(ring(2*i,2*(len(rr)-1))[0],9) for i in range(nth+1) if abs(ring(2*i,2*(len(rr)-1))[1]-W)<1e-6}); xs=[W+(L-W)*i/8 for i in range(9)]
    mid=lambda A,i:A[i//2] if i%2==0 else (A[i//2]+A[i//2+1])/2
    tops=[]
    for i in range(len(ys)-1):
        for j in range(8): e_=brick([(mid(ys,2*i+x),mid(xs,2*j+y)) for x,y in ((0,0),(2,0),(2,2),(0,2),(1,0),(2,1),(1,2),(0,1))])
        tops.append({"element":e_,("edge" if q.startswith("CPS") else "face"):3 if q.startswith("CPS") else 5})
    m.write('hole.inp'); pts=[{"strain":round(max(0,e-s/E),7),"stress":s} for e,s in curve]; pts[0]["strain"]=0
    c=[("deck.read",{"format":"abaqus","units":"in-lbf-s-psi","path":os.path.abspath('hole.inp')}),("model.units",{"system":"in-lbf-s-psi"}),
       ("model.material.create",{"name":"Al24ST","elastic":{"type":"isotropic","young":E,"poisson":NU},"plastic":{"type":"table","points":pts}}),
       ("model.set.create",{"name":"a","elements":m.sets['p']}),("model.section.create",{"name":"a","set":"a","material":"Al24ST","kind":{"type":"plane_stress","thickness":T} if flat else {"type":"solid"},**({"formulation":{"integration":"reduced"}} if q in ('C3D20R','CPS8R') and not full else {})})]
    S=lambda n,f,v:c.extend([("model.set.create",{"name":n,"nodes":[i+1 for i,p in enumerate(m.xyz) if f(p)]}),("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":n},"values":(v+[None]*6)[:6]})])
    S('sx',lambda p:p[0]<1e-9,[0,None]); S('sy',lambda p:p[1]<1e-9,[None,0]); flat or S('sz',lambda p:p[2]<1e-9,[None,None,0])
    c.append(("model.set.create",{"name":"top",("edges" if flat else "faces"):tops}))
    probe=sorted([i+1 for i,p in enumerate(m.xyz) if p[2]<1e-9 and (p[1]<1e-9 or abs(math.hypot(p[0],p[1])-R)<1e-6)]); tags=[]; prev=None
    for k,P in enumerate(loads if loads else sorted({x[0] for x in MEAS})):
        tags.append(P); ln=[]
        if P: c.append(("model.load.create",{"name":f"F{k}","type":"traction","set":"top","vector":[0,P*1e3/(2*W*T),0]})); ln.append(f"F{k}")
        c.append(("model.step.create",{"name":f"P{k}","procedure":{"type":"nonlinear_static","nonlinear_geometry":geom,"initial_increment":.25,**({"continues_from":prev} if prev else {})},"boundary_conditions":["sx","sy"]+([] if flat else ["sz"]),"loads":ln})); prev=f"P{k}"
        c+=[("solve.nonlinear",{"step":prev}),("solve.probe",{"step":prev,"nodes":probe})]
    r=[x for x in run(c,'hole.json') if x and 'nodes' in x and 'stress' in str(x)[:3000]]; out=[]
    r=[x for x in r if isinstance(x.get('nodes'),list) and x['nodes'] and 'displacement' in x['nodes'][0]]
    hole=sorted([(math.atan2(m.xyz[k-1][1],m.xyz[k-1][0]),k) for k in probe if abs(math.hypot(*m.xyz[k-1][:2])-R)<1e-6])
    for P,x in zip(tags,r):
        by={y['node']:y for y in x['nodes']}; v=[(m.xyz[k-1][1],by[k]['displacement'][1]) for _,k in hole]
        i=next(i for i in range(1,len(v)) if v[i][0]>=.25); f=(.25-v[i-1][0])/(v[i][0]-v[i-1][0]); g=(v[i-1][1]+f*(v[i][1]-v[i-1][1]))/.25
        e0=v[1][1]/v[1][0]; net=[(m.xyz[k-1][0]-R,by[k]['stress'][1]/1e3) for k in probe if m.xyz[k-1][1]<1e-9]
        out.append((P,g*1e3,e0*1e3,by[hole[0][1]]['stress'][1]/1e3,sorted(net)))
    return out
if __name__=="__main__":
    true=lambda cv:[(math.log(1+e),s*(1+e)) for e,s in cv] # the measured curve is force over first area
    lo=sorted({x[0] for x in MEAS}); me=dict(MEAS)
    for name,cv in (('Fig 5 curve',F5),('Fig 4 curve',F4)):
        o=solve(true(cv),nth=48,full=True,geom=True); print(name); print('\n'.join('%g kips: test %.1f FC %.2f'%(p[0],me[p[0]],p[1]) for p in o),flush=True)
        # each panel with its own measured thickness: the load scaled to T; strain at the top load and left after letting go
        for top,t,a,left in ((64,.0891,14.8,'5.0'),(73,.0886,19.3,'8.7 / 8.2'),(82,.0892,24.6,'13.1 / 12.4'),(91,.0882,37.3,'24.2 / 26.1')):
            o=solve(true(cv),nth=48,full=True,geom=True,loads=[40,top*T/t,0]); print(name,'own thickness, %d kips: test %.1f FC %.2f, let go: test %s FC %.2f; stress at the hole then %.1f ksi'%(top,a,o[1][1],left,o[-1][1],o[-1][3]),flush=True)
    for name,cv in (('lowest coupon',LOW),('highest coupon',HIGH)):
        o=solve(true(cv),nth=48,full=True,geom=True,loads=[40,50,57,64*T/.0891,73*T/.0886,82,91*T/.0882]); print(name,'40 50 57 64 73 82 91 kips: FC',' '.join('%.1f'%p[1] for p in o),flush=True)
