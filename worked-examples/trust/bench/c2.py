from b import *
STEEL=dict(E=200e9,nu=.3,rho=8000.)
def freq(c,bc,m,**k): r=run(c+[step({"type":"frequency","modes":m,**k},bc,[]),("solve.frequency",{"step":"S"})]); return [x['frequency'] for x in r[-1]['modes']]
# ---------- FV52: plate 10 x 10 x 1 in solids, u_z = 0 along the lower edges of its four sides ----------
def FV52(k,n,nz=1,m=10):
    kind,f=el(k); B="P"; c=[units(),("mesh.block",{"body":B,"kind":kind,"corners":[[x,y,z] for z in (-.5,.5) for x,y in ((0,0),(10,0),(10,10),(0,10))],"divisions":[n,n,nz],"edges":[{"corners":q,"name":"e%d"%i} for i,q in enumerate(([1,2],[2,3],[3,4],[4,1]))]})]
    c+=sets(all=[(B,None,None)],e=[(B,"edge","e%d"%i) for i in range(4)])+[mat(**STEEL),sec({"type":"solid"},f),("model.boundary_condition.create",{"name":"e","type":"displacement","target":{"set":"e"},"values":[None,None,0,None,None,None]})]; return freq(c,["e"],m)
# ---------- FV41: cylinder r 1.8..2.2, 10 long, free; FV42: hollow sphere r 1.8..6 ----------
def FV41(k,n,m=6):
    kind,f=el(k); c=[units(),("mesh.block",{"body":"C","kind":kind,"corners":[[1.8,0,0],[2.2,0,0],[2.2,10,0],[1.8,10,0]],"divisions":[max(1,n//8),n]})]+sets(all=[("C","face","area")])+[mat(**STEEL),sec({"type":"axisymmetric"},f)]; return freq(c,[],m)
def FV42(k,n,m=5,alpha=1.5):
    "a wedge of the sphere, its two flat sides may only slide outwards"
    kind,f=el(k); a=math.radians(alpha); P=lambda r,t:[r*math.cos(t),r*math.sin(t),0]; c=[units(),("mesh.block",{"body":"C","kind":kind,"corners":[P(1.8,-a),P(6,-a),P(6,a),P(1.8,a)],"divisions":[n,1],"edges":[{"corners":[1,2],"name":"lo"},{"corners":[3,4],"name":"hi"},{"corners":[2,3],"arc":{"center":[0,0,0]}},{"corners":[4,1],"arc":{"center":[0,0,0]}}]})]
    c+=sets(all=[("C","face","area")],lo=[("C","edge","lo")],hi=[("C","edge","hi")])+[mat(**STEEL),sec({"type":"axisymmetric"},f),sym("lo",{"normal":[math.sin(a),math.cos(a),0]}),sym("hi",{"normal":[-math.sin(a),math.cos(a),0]})]; return freq(c,["lo","hi"],m)
def FV42x(m=5):
    "exact: u = d/dr of sin(hr)/r and cos(hr)/r, no radial stress at both faces"
    E,nu,rho=200e9,.3,8000.; la,mu=E*nu/(1+nu)/(1-2*nu),E/2/(1+nu); cl=math.sqrt((la+2*mu)/rho); a,b=1.8,6.
    def s(h,r,g):                    # radial stress / (la+2mu) of phi = g(hr)/r ; phi'' + 2 phi'/r = -h^2 phi
        G=math.sin if g else math.cos; dG=math.cos if g else (lambda z:-math.sin(z)); ph=G(h*r)/r; d=(h*dG(h*r)-ph)/r; return -(la+2*mu)*h*h*ph-4*mu*d/r
    D=lambda h:s(h,a,1)*s(h,b,0)-s(h,a,0)*s(h,b,1); o=[]; h=.01
    while len(o)<m:
        x,y=h,h+.005
        if D(x)*D(y)<0:
            for _ in range(80): z=(x+y)/2; x,y=(x,z) if D(x)*D(z)<0 else (z,y)
            o.append(x*cl/2/pi)
        h+=.005
    return o
# ---------- FV15, FV22: clamped rhombic plate 10 x 10, 45 degrees; FV12, FV16 are in issue 1517 ----------
def rhomb(k,n,t,m=6):
    P=lambda u,v:[10*u+10*v*math.cos(pi/4),10*v*math.sin(pi/4),0]; g,N,e=shell_grid(P,n,n,el(k)[0]); c=[units()]+g+[("model.set.create",{"name":"all","elements":e}),("model.set.create",{"name":"every","nodes":sorted(N.values())}),("model.set.create",{"name":"rim","nodes":sorted(v for (i,j),v in N.items() if i in(0,n) or j in(0,n))}),mat(**STEEL),sec({"type":"shell","thickness":t},el(k)[1]),
       ("model.boundary_condition.create",{"name":"flat","type":"displacement","target":{"set":"every"},"values":[0,0,None,None,None,0]}),("model.boundary_condition.create",{"name":"rim","type":"displacement","target":{"set":"rim"},"values":[None,None,0,0,0,None]})]; return freq(c,["flat","rim"],m)
def rhomb3(k,n,t,nz=1,m=6):
    "the same in solids, middle plane held like the shell: sides fully held"
    s=10*math.sin(pi/4); kind,f=el(k); c=[units(),("mesh.block",{"body":"P","kind":kind,"corners":[[x,y,z] for z in (0,t) for x,y in ((0,0),(10,0),(10+s,s),(s,s))],"divisions":[n,n,nz],"faces":{"3":"a","4":"b","5":"c","6":"d"}})]+sets(all=[("P",None,None)],rim=[("P","face",x) for x in "abcd"])+[mat(**STEEL),sec({"type":"solid"},f),("model.boundary_condition.create",{"name":"rim","type":"fixed","target":{"set":"rim"}})]; return freq(c,["rim"],m)
s=lambda l:' '.join('%.2f'%x if x>.05 else '~0' for x in l)
if __name__=='__main__':
    w=sys.argv[1:]
    if 'FV42' in w:
        print('FV42 target 369.91 838.03 1451.2 2111.7 2795.8 | exact',s(FV42x()))
        for k in P2:
            for n in (10,40): print('FV42 %-9s %3d'%(k,n),s(FV42(k,n)),flush=True)
    if 'FV41' in w:
        print('FV41 target ~0 243.53 377.41 394.11 397.72 405.28')
        for k in P2:
            for n in (16,64): print('FV41 %-9s %3d'%(k,n),s(FV41(k,n)),flush=True)
    if 'FV52' in w:
        print('FV52 target ~0 x3 44.092 106.66 106.66 156.23 193.58 200.13 200.13')
        for k in P3:
            for n,nz in (((8,1),(16,2)) if k not in('tet10','hex20','hex20 R') else ((4,1),(8,1),(16,2))): print('FV52 %-9s %2dx%d'%(k,n,nz),s(FV52(k,n,nz)),flush=True)
    if 'FV15' in w:
        for t,T in ((.05,'FV15 7.938 12.835 17.941 19.133 24.009 27.922'),(1.,'FV22 133.95 201.41 265.81 282.74 334.45')):
            print(T)
            for k in ('tri3','quad4'):
                for n in (8,16,32,64): print('%-9s %3d'%(k,n),s(rhomb(k,n,t)),flush=True)
        for k,n,nz in (('hex20',8,1),('hex20',16,2),('tet10',12,2)): print('FV22 in solids %-6s %d'%(k,n),s(rhomb3(k,n,1.,nz)),flush=True)
