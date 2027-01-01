"""Three cases where the preload bends the beam: exact, beside solid bricks (hex20) in FieldCraft's own buckling step."""
import sys,os,math; sys.path[:0]=[os.path.dirname(os.path.abspath(__file__))+'/../..']; from fc import run,Mesh
E=210e3; NU=.3; G=E/2/(1+NU)
def J(b,t): return b*t**3*(1/3-64*t/math.pi**5/b*sum(math.tanh(k*math.pi*b/2/t)/k**5 for k in range(1,40,2)))
def strip(t,d,L,load,nt=1,nd=6,nl=60,nu=NU):
    """x across (t), y up (d), z along; load: list of (z, N, M about x, V up)"""
    m=Mesh(); m.hexes(lambda u,v,w:(t*(u-.5),d*(v-.5),L*w),nt,nd,nl,'b'); f='/tmp/sp.inp'; m.write(f); A,I=t*d,t*d**3/12
    N=lambda q:[i+1 for i,p in enumerate(m.xyz) if q(*p)]; near=lambda a,b:abs(a-b)<1e-3
    c=[("deck.read",{"format":"abaqus","units":"mm-t-s-N-MPa","path":f}),("model.material.create",{"name":"M","elastic":{"type":"isotropic","young":E,"poisson":nu}}),("model.section.create",{"name":"b","set":"b","material":"M","kind":{"type":"solid"}})]
    bc=[]; ls=[]
    def hold(n,q,v): c.extend([("model.set.create",{"name":n,"nodes":N(q)}),("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":n},"values":v+[None]*3})]); bc.append(n)
    # equivalent nodal forces of a stress s(y) on an end face of 8-node rectangles, by Gauss points
    g=[-math.sqrt(.6),0,math.sqrt(.6)]; w=[5/9,8/9,5/9]
    def face(z,s,axis):
        F={}
        for i in range(nt):
            for j in range(nd):
                x0,y0,hx,hy=t*(i/nt-.5),d*(j/nd-.5),t/nt/2,d/nd/2
                for a,wa in zip(g,w):
                    for b,wb in zip(g,w):
                        v=s(y0+hy*(1+b))*wa*wb*hx*hy
                        for p,q in ((-1,-1),(1,-1),(1,1),(-1,1),(0,-1),(1,0),(0,1),(-1,0)):
                            n=(1+p*a)*(1+q*b)*(p*a+q*b-1)/4 if p and q else (1-a*a)*(1+q*b)/2 if not p else (1+p*a)*(1-b*b)/2
                            k=m.node((x0+hx*(1+p),y0+hy*(1+q),z)); F[k]=F.get(k,0)+v*n
        for k,v in F.items():
            n='f%d_%d_%d'%(k,z,axis); c.extend([("model.set.create",{"name":n,"nodes":[k]}),("model.load.create",{"name":n,"type":"force","target":{"set":n},"vector":[v if q==axis else 0 for q in range(3)]})]); ls.append(n)
    return m,c,bc,ls,hold,face,near,A,I
def solve(c,bc,ls):
    c=c+[("model.step.create",{"name":"B","procedure":{"type":"buckle","modes":4},"boundary_conditions":bc,"loads":ls}),("solve.buckle",{"step":"B"})]; r=run(c)[-1]; return min(x['load_factor'] for x in r['modes'] if x['load_factor']>0)
def pinned(t,d,L,N,M,**k):
    m,c,bc,ls,hold,face,near,A,I=strip(t,d,L,None,**k)
    hold('side',lambda x,y,z:(near(z,0) or near(z,L)) and near(x,0),[0,None,None]); hold('up',lambda x,y,z:(near(z,0) or near(z,L)) and near(x,0) and near(y,0),[None,0,None]); hold('mid',lambda x,y,z:near(z,L/2) and near(x,0) and near(y,0),[None,None,0])
    for z,s in ((0.,1),(L,-1)): face(z,lambda y:s*(N/A+M*y/I),2)
    return solve(c,bc,ls)
def cantilever(t,d,L,**k):
    m,c,bc,ls,hold,face,near,A,I=strip(t,d,L,None,**k); hold('wall',lambda x,y,z:near(z,0),[0,0,0]); face(L,lambda y:-1.5/A*(1-4*y*y/d/d),1); return solve(c,bc,ls)
if __name__=='__main__':
    t,d=10.,100.; Iz=d*t**3/12; Iy=t*d**3/12; GJ=G*J(d,t); EIz=E*Iz; print('strip %g x %g: Iz %.1f, J %.1f'%(t,d,Iz,J(d,t)))
    L=3000.; ex=math.pi*math.sqrt(EIz*GJ)/L; f=pinned(t,d,L,0.,1e5)*1e5; print('uniform moment, L 3000: exact %.4f kNm, bricks %.4f (%+.2f %%)'%(ex/1e6,f/1e6,100*(f/ex-1)),flush=True)
    for L in (3000.,6000.): ex=4.0126*math.sqrt(EIz*GJ)/L**2; f=cantilever(t,d,L,nl=120); print('cantilever, force at the tip, L %g: %.2f N, bricks %.2f (%+.2f %%)'%(L,ex,f,100*(f/ex-1)),flush=True)
    L=3000.; Pz=math.pi**2*EIz/L**2; i2=(Iy+Iz)/(t*d); Pt=GJ/i2
    for e in (0.,200.,1000.):
        a,b,c=i2-e*e,-i2*(Pz+Pt),i2*Pz*Pt; ex=min(v for v in ((-b-s*math.sqrt(b*b-4*a*c))/2/a for s in (1,-1)) if v>0); f=pinned(t,d,L,1e3,1e3*e)*1e3
        print('pressed %g mm beside the middle: exact %.2f N, bricks %.2f (%+.2f %%)'%(e,ex,f,100*(f/ex-1)),flush=True)
