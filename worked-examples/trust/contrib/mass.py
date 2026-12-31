"""1794: mass, centre and inertia against closed formulas."""
import sys,math,os; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))+'/../..'); from fc import run
rho=7.85e-9
def base(*c): return [("model.units",{"system":"mm-t-s-N-MPa"}),*c]
mat=("model.material.create",{"name":"Steel","elastic":{"type":"isotropic","young":210000,"poisson":.3},"density":rho})
def show(n,r,m,c,I):
    print('%s: mass %.6e (%.6e); centre %s (%s); inertia %s (%s) | %s'%(n,r['mass'],m,[round(x,4) for x in r['center_of_mass']],[round(x,4) for x in c],['%.5e'%x for x in r['inertia']],['%.5e'%x for x in I],'; '.join(r.get('warnings',[]))[:300]))
# a skewed block: a brick 30 x 20 x 10 turned 30 degrees about z, at an offset
a,b,h=30.,20.,10.; t=math.radians(30); R=lambda x,y,z:[100+x*math.cos(t)-y*math.sin(t),50+x*math.sin(t)+y*math.cos(t),z+7]
P=[(-a/2,-b/2,-h/2),(a/2,-b/2,-h/2),(a/2,b/2,-h/2),(-a/2,b/2,-h/2),(-a/2,-b/2,h/2),(a/2,-b/2,h/2),(a/2,b/2,h/2),(-a/2,b/2,h/2)]
m=rho*a*b*h; J=[m*(b*b+h*h)/12,m*(a*a+h*h)/12,m*(a*a+b*b)/12]; c2,s2,cs=math.cos(t)**2,math.sin(t)**2,math.cos(t)*math.sin(t)
for k in ('hex8','hex20','tet4','tet10','wedge6'):
    try: r=run(base(("mesh.block",{"body":"B","kind":k,"corners":[R(*p) for p in P],"divisions":[3,2,2]}),("model.set.create",{"name":"all","geometry":[{"body":"B"}]}),mat,("model.section.create",{"name":"s","set":"all","material":"Steel","kind":{"type":"solid"}}),("model.mass",{})))[-1]
    except SystemExit as e: print(k,' '.join(str(e).split())[:200]); continue
    show(k,r,m,[100,50,7],[J[0]*c2+J[1]*s2,J[0]*s2+J[1]*c2,J[2],(J[0]-J[1])*cs,0,0])
# a shell plate with an offset, a beam and a point mass
L,W,T=200.,100.,4.; n=4; lab=lambda i,j:1+i+(n+1)*j
for off in (0.,.5):
    c=base(*[("mesh.node.add",{"label":lab(i,j),"xyz":[L*i/n,W*j/n,0]}) for j in range(n+1) for i in range(n+1)],*[("mesh.element.add",{"label":1+i+n*j,"kind":"quad4","nodes":[lab(i,j),lab(i+1,j),lab(i+1,j+1),lab(i,j+1)]}) for j in range(n) for i in range(n)],
       *[("mesh.node.add",{"label":100+i,"xyz":[0,0,50*i]}) for i in range(5)],*[("mesh.element.add",{"label":100+i,"kind":"beam2","nodes":[100+i,101+i]}) for i in range(4)],("mesh.node.add",{"label":200,"xyz":[300,0,0]}),
       ("model.set.create",{"name":"pl","elements":list(range(1,n*n+1))}),("model.set.create",{"name":"bm","elements":[100,101,102,103]}),("model.set.create",{"name":"pt","nodes":[200]}),mat,("model.section.create",{"name":"p","set":"pl","material":"Steel","kind":{"type":"shell","thickness":T,"offset":off}}),("model.section.create",{"name":"b","set":"bm","material":"Steel","kind":{"type":"beam","profile":{"type":"rectangle","width":10,"height":20},"orientation":[0,1,0]}}),
       ("model.mass.create",{"name":"m","target":{"set":"pt"},"mass":1e-4}),("model.mass",{}))
    try: r=run(c)[-1]
    except SystemExit as e: print(' '.join(str(e).split())[:300]); continue
    mp,mb,mm=rho*L*W*T,rho*200*200,1e-4; M=mp+mb+mm; z0=-off*T
    parts=[(mp,(100,50,z0),(mp*(W*W+T*T)/12,mp*(L*L+T*T)/12,mp*(L*L+W*W)/12)),(mb,(0,0,100),(mb*(200**2+10**2)/12,mb*(200**2+20**2)/12,mb*500/12)),(mm,(300,0,0),(0,0,0))]
    C=[sum(q*x[k] for q,x,_ in parts)/M for k in range(3)]; I=[0]*6
    for q,x,j in parts:
        d=[x[k]-C[k] for k in range(3)]; s=sum(v*v for v in d)
        for k in range(3): I[k]+=j[k]+q*(s-d[k]**2)
        I[3]-=q*d[0]*d[1]; I[4]-=q*d[0]*d[2]; I[5]-=q*d[1]*d[2]
    show('plate with offset %s, post and point mass'%off,r,M,C,I)
