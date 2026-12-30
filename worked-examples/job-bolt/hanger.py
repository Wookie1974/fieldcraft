"""The hanger: two T pieces bolted back to back, the shape of test specimen T-10-16-100 (Neutelers, Corman and Demonceau, Nordic Steel 2024, Table 1).
x across the flange from the middle of the web, y along the web, z the direction of the pull, 0 between the flanges. Half of it (x > 0) with one whole bolt, or a quarter (y < 45)."""
from bolt import *
TW,TF,E,XB,LY,FY=10.,9.6,30.,50.,90.,310.; LEG=7*math.sqrt(2); XE=XB+E; HOLE,DB,HEAD,HH,NH=9.,8.,14.2,10.,13.; ZT=70.   # hole and bolt radius, head as a round disc of the area of its hexagon (27 mm across the flats, EN 14399-3), heights of head and nut, top of the web
AS=157.; PRE=.7*1000*AS                                                                                     # stress area and full preload of M16 10.9
def flow(fy=FY,A=517.54,N=.2328,n=8):                                                                       # yield plateau, then K e^N as the source fits its coupon, up to necking; plastic strain
    K=A/N**N; e0=(fy/K)**(1/N); pts=[(0.,fy)]; es=[e0+(N-e0)*i/n for i in range(n+1)]; return pts+[(e-K*e**N/210e3,K*e**N+ (0.01 if i==0 else 0)) for i,e in enumerate(es)]
def square(p,a=18.,yb=45.):                                                                                  # t radial 0..1, s around in eighths: from the hole to a square
    r0,t,s,z=p; k=math.floor(s+1e-9); u=s-k; e=[(1,0),(1,1),(0,1),(-1,1),(-1,0),(-1,-1),(0,-1),(1,-1)]; P,Q=e[k%8],e[(k+1)%8]; X,Y=a*(P[0]+(Q[0]-P[0])*u),a*(P[1]+(Q[1]-P[1])*u); h=math.hypot(X,Y)
    return (XB+X*(1-t)*r0/h+X*t,yb+Y*(1-t)*r0/h+Y*t,z)
def build(f=1,mu=.3,quarter=False,plastic=True,bolt_fy=900.,dT=-20,shank=True,skew=0.,expansion=1.2e-4,mi=16,geo=True,nz=3,holdbolt=False,lower=1.,modes=True):
    g=Joint(); A=18.; hi=45. if quarter else LY; g.info=dict(f=f,mu=mu)
    ys=[(0,27,2),(27,45,2)]+([] if quarter else [(45,63,2),(63,90,2)])
    for part,s in (('upper',1),('lower',-1)):
        zz=lambda a,b:(s*a,s*b) if s>0 else (s*b,s*a); mir=lambda q:q
        n=lambda k,q=(f if s>0 else f*lower):max(1,round(k*q)); Z=zz(0,TF)
        for x0,x1,nx in ((0,TW/2,1),(TW/2,TW/2+LEG,3),(TW/2+LEG,XB-A,3),(XB-A,XB,2),(XB,XB+A,2),(XB+A,XE,2)):
            for y0,y1,ny in ys:
                if XB-A-.1<x0<XB+A-.1 and y0>26.9 and y1<63.1: continue
                g.box(part,(x0,y0,Z[0]),(x1,y1,Z[1]),(n(nx),n(ny),n(nz)),tag='flange')
        for k in range(4 if quarter else 8):                                                                 # around the hole
            j=1000+k+(4 if quarter else 0);                      # far from the flange's own coordinates, which name its nodes
            g.box(part,(0,j,Z[0]),(1,j+1,Z[1]),(n(3),n(2),n(nz)),lambda p:square((HOLE,)+tuple(p)),'ring')
        for y0,y1,ny in ys:                                                                                  # web and weld
            for a,b,m in ((TF,TF+LEG,3),(TF+LEG,ZT,6)): w=zz(a,b); g.box(part,(0,y0,w[0]),(TW/2,y1,w[1]),(n(1),n(ny),n(m)),tag='web')
            def weld(p):
                u,v=(p[0]-TW/2)/LEG,(abs(p[2])-TF)/LEG; return (TW/2+LEG*(u-.4*u*v),p[1],s*(TF+LEG*(v-.4*u*v)))
            w=zz(TF,TF+LEG); g.box(part,(TW/2,y0,w[0]),(TW/2+LEG,y1,w[1]),(n(3),n(ny),n(3)),weld,'weld')
    # the welded pieces share nodes by position; the ring too
    def merge():
        m={}; to={}
        for (k,i) in g.key.items(): q=(k[0],)+tuple(round(c,3)+0. for c in g.xyz[i-1]); to[i]=m.setdefault(q,i)
        used=sorted(set(to.values())); new={o:i+1 for i,o in enumerate(used)}; g.xyz=[g.xyz[o-1] for o in used]; g.el=[(p,[new[to[a]] for a in e],t) for p,e,t in g.el]; g.key={(q[0],)+q[1:]:new[i] for q,i in m.items()}
    def disc(p):                                                                                              # square -1..1 to a disc of radius DB, then rings to HEAD
        x,y,z=p; r=max(abs(x),abs(y)); R=DB*min(r,1)+(HEAD-DB)*max(0,r-1); h=math.hypot(x,y); q=(x*R/h,y*R/h) if h else (0,0)
        w=min(r,1)**2 if r<1 else 1.; b=(x*DB*.72,y*DB*.72); q=(b[0]*(1-w)+q[0]*w,b[1]*(1-w)+q[1]*w); a=skew; return (XB+q[0]*math.cos(a)-q[1]*math.sin(a),45+q[0]*math.sin(a)+q[1]*math.cos(a),z)
    n=lambda k:k; yy=(-1,0,2) if quarter else (-1,1,4)
    for z0,z1,m,t in ((-TF-NH,-TF,3,''),(-TF,TF,6,'shank'),(TF,TF+HH,3,'')):
        g.box('bolt',(-1,yy[0],z0),(1,yy[1],z1),(n(4),n(yy[2]),n(m)),disc,t)
        if not t:
            for o,e,d in (((-2,-2,z0),(-1,yy[1] if quarter else 2,z1),0),((1,-2,z0),(2,yy[1] if quarter else 2,z1),0),((-1,-2,z0),(1,-1,z1),1))+(() if quarter else (((-1,1,z0),(1,2,z1),1),)):
                g.box('bolt',o,e,((n(2),n((4 if quarter else 8)*.75) if False else (n(2)+n(2) if quarter else n(4)+2*n(2)),n(m)) if not d else (n(4),n(2),n(m))),disc,t)
    merge()
    st=[{"stress":round(b,3),"strain":round(a,6)} for a,b in flow()]
    g.material('Plate',210000,**({"plastic":{"type":"table","points":st}} if plastic else {}))
    g.material('Bolt',210000,thermal={"conductivity":50,"expansion":expansion},**({"plastic":{"type":"bilinear","yield_stress":bolt_fy,"hardening_modulus":1000}} if plastic else {}))
    for p,m in (('upper','Plate'),('lower','Plate'),('bolt','Bolt')): g.section(p,m,formulation={"incompatible_modes":modes})
    rr=lambda x:math.hypot(x[0]-XB,x[1]-45)
    for a,p,z in (('Ub','upper',0),('Dt','lower',0),('Ut','upper',TF),('Db','lower',-TF)): g.faces(a,p,lambda x,z=z:near(x[2],z) and x[0]>TW/2+LEG-.01 if abs(z)>1 else near(x[2],z))
    g.faces('Hb','bolt',lambda x:near(x[2],TF) and rr(x)>DB-.01); g.faces('Nt','bolt',lambda x:near(x[2],-TF) and rr(x)>DB-.01)
    g.contact('flanges','Dt','Ub',mu); g.contact('head','Ut','Hb',mu); g.contact('nut','Db','Nt',mu)
    if shank:
        for a,p in (('Uh','upper'),('Dh','lower')): g.faces(a,p,lambda x:abs(rr(x)-HOLE)<.05)
        g.faces('Sh','bolt',lambda x:abs(rr(x)-DB)<.05 and abs(x[2])<TF+.01); g.contact('bore_up','Uh','Sh',mu); g.contact('bore_low','Dh','Sh',mu)
    g.nodes('midU','upper',lambda x:near(x[0],0)); g.nodes('midD','lower',lambda x:near(x[0],0)); g.nodes('topU','upper',lambda x:near(x[2],ZT)); g.nodes('topD','lower',lambda x:near(x[2],-ZT))
    g.elements('shank',lambda e:e[2]=='shank'); g.cool('shank',dT); g.k=dict(nonlinear_geometry=geo,max_iterations=mi)
    g.hold('midU','midU',(0,None,None)); g.hold('midD','midD',(0,None,None))
    if holdbolt: g.nodes('axisB','bolt',lambda x:rr(x)<.01 and near(x[2],0)); g.hold('axisB','axisB',(0,None if quarter else 0,None))
    if quarter:
        for p in ('upper','lower','bolt'): g.nodes('cut_'+p,p,lambda x:near(x[1],45)); g.hold('cut_'+p,'cut_'+p,(None,0,None))
    return g
def volume(g):                                                                                                # of each part, from the hexahedra (a check on the mesh)
    out={}
    for p,n,_ in g.el:
        X=[g.xyz[i-1] for i in n]; v=0
        for a,b,c,d in ((0,1,2,6),(0,2,3,6),(0,3,7,6),(0,7,4,6),(0,4,5,6),(0,5,1,6)):
            q=[[X[j][i]-X[a][i] for i in range(3)] for j in (b,c,d)]; w=(q[0][0]*(q[1][1]*q[2][2]-q[1][2]*q[2][1])-q[0][1]*(q[1][0]*q[2][2]-q[1][2]*q[2][0])+q[0][2]*(q[1][0]*q[2][1]-q[1][1]*q[2][0]))/6; v+=w
            if w<=0: out['bad '+p]=out.get('bad '+p,0)+1
        out[p]=out.get(p,0)+v
    return {k:round(v) for k,v in out.items()}
if __name__=='__main__':
    import time
    for f in (1,):
        for sh in (False,True):
            g=build(f,quarter=True,shank=sh); g.hold('low','topD',(None,0,0)); g.c.append(("model.boundary_condition.create",{"name":"hang","type":"displacement","target":{"set":"topU"},"values":[None,None,0.]+[None]*3}))
            g.step('Tighten',['tighten'],initial_increment=.5,**g.k); t=time.time(); r=g.solve('Tighten')
            print(volume(g),len(g.xyz),'nodes',len(g.el),'%.0f s'%(time.time()-t),r[:600] if isinstance(r,str) else ([(c['name'],round(c['normal_force']),c['closed_nodes'],c['slipping_nodes']) for c in r['Tighten']['contacts']],r['Tighten']['warnings'],r['Tighten']['max_von_mises'],r['Tighten'].get('max_plastic_strain')))
