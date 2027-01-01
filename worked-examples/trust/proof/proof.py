"""Second, different cases behind two claims of gaps.md: the stress at a rounded place, and the pressure at which a part gives way. All against exact solutions. mm, N, MPa.
FC: the command line tool. SC: SolidCraft's, only to build the STEP file again."""
import sys,os,math,json,subprocess; H=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,H+'/../..'); from fc import run
E,NU,FY=210e3,.3,345.
U=("model.units",{"system":"mm-t-s-N-MPa"})
def part():
    """an eighth of a block of 120 mm with a round cavity of 6 mm radius in its middle"""
    c=[{"command":"solid.box","params":{"corner":[0,0,0],"length":60,"width":60,"height":60,"body_name":"P"}},{"command":"solid.sphere","params":{"center":[0,0,0],"radius":6,"operation":"cut","targets":["P"]}}]
    json.dump({"commands":c},open('/tmp/cavity.json','w')); print(subprocess.run([os.environ.get('SC','solidcraft-cli'),'run','/tmp/cavity.json','--out',H+'/cavity.step'],capture_output=True,text=True))
def cavity():
    """A block pulled with S: across the middle the stress at the cavity is S (27 - 15 nu)/(2 (7 - 5 nu)) (Southwell and Gough 1926; Timoshenko and Goodier, Theory of Elasticity, art. 137), and at its poles -S (3 + 15 nu)/(2 (7 - 5 nu))"""
    D=H+'/cavity.step'; S=100.; k=(27-15*NU)/(2*(7-5*NU)); q=-(3+15*NU)/(2*(7-5*NU)); print('round cavity: exact %.2f at the equator, %.2f at the pole'%(k*S,q*S))
    g=run([U,("geometry.open",{"path":D}),("geometry.bodies",{})])[-1][0]; F={k:'F1:face:%d'%v for k,v in dict(z1=0,x0=3,y0=4,z0=5,hole=6).items()}
    for n in (4,8,16,32):
        c=[U,("geometry.open",{"path":D}),("mesh.size.set",{"name":"h","size":math.pi*3/n,"faces":[{"body":g['name'],"face":F['hole']}],"growth":.25}),("mesh.tet.generate",{"size":12,"order":"quadratic"}),("model.set.create",{"name":"all","geometry":[{"body":g['name']}]}),
           *[("model.set.create",{"name":a,"geometry":[{"body":g['name'],"face":F[a]}]}) for a in ('x0','y0','z0','z1')],("model.material.create",{"name":"M","elastic":{"type":"isotropic","young":E,"poisson":NU}}),("model.section.create",{"name":"s","set":"all","material":"M","kind":{"type":"solid"}}),
           *[("model.boundary_condition.create",{"name":a,"type":"symmetry","target":{"set":a},"plane":a[0]}) for a in ('x0','y0','z0')],("model.load.create",{"name":"F","type":"traction","set":"z1","vector":[0,0,S]}),
           ("model.step.create",{"name":"L","procedure":{"type":"static"},"boundary_conditions":["x0","y0","z0"],"loads":["F"]}),("solve.static",{"step":"L"}),("solve.probe",{"step":"L","at":[[6,0,0],[0,6,0],[0,0,6]]})]
        r=run(c); a,b,p=[x['stress'] for x in r[-1]['nodes']]; print('   tet10, %d along a quarter circle, %d unknowns: equator %.2f and %.2f (%+.1f %%), pole %.2f'%(n,r[-2]['dofs'],a[2],b[2],100*(max(a[2],b[2],key=lambda v:abs(v-k*S))/k/S-1),p[0]))
def nonlinear(mesh,sets,bcs,press,top,geo=True,inc=.02):
    c=[U,*mesh,*[("model.set.create",{"name":n,**g}) for n,g in sets],("model.material.create",{"name":"M","elastic":{"type":"isotropic","young":E,"poisson":NU},"plastic":{"type":"table","points":[{"stress":FY,"strain":0}]}}),("model.section.create",{"name":"s","set":"all","material":"M","kind":{"type":"axisymmetric"}}),
       *[("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":n},"values":v}) for n,v in bcs],("model.load.create",{"name":"p","type":"pressure","set":press,"magnitude":top}),
       ("model.step.create",{"name":"P","procedure":{"type":"nonlinear_static","nonlinear_geometry":geo,"initial_increment":inc,"max_increment":inc,"min_increment":1e-5,"max_increments":800},"boundary_conditions":[n for n,_ in bcs],"loads":["p"]}),("solve.nonlinear",{"step":"P"})]
    return run(c)
def last(f):
    """the pressure at which the step stops"""
    try: r=f(); return None
    except SystemExit as e: m=str(e); i=m.find('load factor'); return float(m[i+12:].split()[0]) if i>=0 else m[:300]
ed=lambda *l: {"geometry":[{"body":"B","edge":x} for x in l]}
def sphere():
    """A thick ball under inside pressure yields all through at 2 fy ln(b/a) (Hill, The Mathematical Theory of Plasticity, 1950, ch. V)"""
    a,b=50.,70.; p=2*FY*math.log(b/a); print('thick ball: exact %.1f MPa'%p); O={"center":[0,0,0]}
    for n in (2,4,8):
        m=[("mesh.block",{"body":"B","kind":"quad8","corners":[[a,0,0],[b,0,0],[0,b,0],[0,a,0]],"divisions":[n,3*n],"edges":[{"corners":[1,2],"name":"flat"},{"corners":[2,3],"arc":O,"name":"out"},{"corners":[3,4],"name":"axis"},{"corners":[4,1],"arc":O,"name":"in"}]})]
        f=last(lambda: nonlinear(m,[("all",{"geometry":[{"body":"B"}]}),("axis",ed("axis")),("flat",ed("flat")),("in",ed("in"))],[("axis",[0]+[None]*5),("flat",[None,0]+[None]*4)],"in",1.2*p)); print('   quad8, %d through the wall: gives way at %s'%(n,'%.1f MPa (%+.1f %%)'%(f*1.2*p,100*(f*1.2-1)) if isinstance(f,float) else f))
def limit_plate():
    """p R^2/Mp of a round plate on a simple support, von Mises: r dm/dr = n - m - c r^2/2 with m^2 - m n + n^2 = 1, m = n = 1 in the middle, m = 0 at the edge. Hopkins and Wang, J. Mech. Phys. Solids 3 (1954), give 6.51"""
    def edge(c,N=4000):
        m,h=1.,1./N
        d=lambda r,m: ((m+math.sqrt(max(0,4-3*m*m)))/2-m-c*r*r/2)/r
        for i in range(N):
            r=i*h
            if i==0: m=1-c*h*h/8; continue      # near the middle m = 1 - a r^2 and n = 1 + a r^2, so a = c/8
            k1=d(r,m); k2=d(r+h/2,m+h/2*k1); k3=d(r+h/2,m+h/2*k2); k4=d(r+h,m+h*k3); m+=h*(k1+2*k2+2*k3+k4)/6
        return m
    lo,hi=5.,8.
    for _ in range(50):
        c=(lo+hi)/2; lo,hi=(c,hi) if edge(c)>0 else (lo,c)
    return lo
def plate():
    R,t=200.,10.; c=limit_plate(); p=c*FY*t*t/4/R/R; print('round plate on a simple support: by hand p R^2/Mp = %.3f, %.3f MPa'%(c,p))
    for n in (1,2,4):
        m=[("mesh.block",{"body":"B","kind":"quad8","corners":[[0,-t/2,0],[R,-t/2,0],[R,t/2,0],[0,t/2,0]],"divisions":[20*n,2*n],"edges":[{"corners":[3,4],"name":"top"},{"corners":[4,1],"name":"axis"}]})]
        pre=[U,*m,("model.set.create",{"name":"all","geometry":[{"body":"B"}]}),("model.set.create",{"name":"axis",**ed("axis")}),("model.material.create",{"name":"M","density":7.85e-9,"elastic":{"type":"isotropic","young":E,"poisson":NU}}),("model.section.create",{"name":"s","set":"all","material":"M","kind":{"type":"axisymmetric"}}),("model.boundary_condition.create",{"name":"axis","type":"displacement","target":{"set":"axis"},"values":[0,0]+[None]*4}),("model.load.create",{"name":"g","type":"gravity","acceleration":[0,-1,0]}),
             ("model.step.create",{"name":"T","procedure":{"type":"static"},"boundary_conditions":["axis"],"loads":["g"]}),("solve.static",{"step":"T"}),("solve.probe",{"step":"T","at":[[R,0,0]]})]
        s=[x['node'] for x in run(pre)[-1]['nodes']][0]
        for top in (1.15,1.25):
            f=last(lambda: nonlinear(m,[("all",{"geometry":[{"body":"B"}]}),("axis",ed("axis")),("rim",{"nodes":[s]}),("top",ed("top"))],[("axis",[0]+[None]*5),("rim",[None,0]+[None]*4)],"top",top*p,geo=False,inc=.02))
            print('   quad8, %d through the thickness, load aimed at %.2f: gives way at %s'%(2*n,top,'%.3f MPa (%+.1f %%)'%(f*top*p,100*(f*top-1)) if isinstance(f,float) else f))
if __name__=='__main__':
    for a in sys.argv[1:]:
        if a in ('part','cavity','sphere','plate'): globals()[a]()
