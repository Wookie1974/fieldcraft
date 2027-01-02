"""R0031/1 laminated strip, R0031/3 sandwich plate: every layer a layer of solids"""
from b import *
import json
def ortho(n,E1,E2,E3,n12,n13,n23,G12,G13,G23,turn=False):
    if turn: E1,E2,n12,n13,n23,G13,G23=E2,E1,n12*E2/E1,n23,n13,G23,G13
    return ("model.material.create",{"name":n,"elastic":{"type":"engineering_constants","young":[E1,E2,E3],"poisson":[n12,n13,n23],"shear":[G12,G13,G23]}})
def block(xs,ys,zs,lay,k,sub):
    """a brick of layers; xs, ys break points, zs layer faces, lay material of each, sub elements through each layer"""
    import itertools; kind,f=el(k); q=2 if kind=='hex20' else 1; B=lambda b:[x for a,c in zip(b,b[1:]) for x in ([a,(a+c)/2] if q==2 else [a])]+[b[-1]]
    Z=[];M=[]
    for a,b,m,s in zip(zs,zs[1:],lay,sub): Z+=[a+(b-a)*i/s for i in range(s)]; M+=[m]*s
    Z.append(zs[-1]); X,Y,Zz=B(xs),B(ys),B(Z); N={}; c=[]; E={}
    def nd(i,j,l):
        if (i,j,l) not in N: N[i,j,l]=len(N)+1; c.append(("mesh.node.add",{"label":N[i,j,l],"xyz":[X[i],Y[j],Zz[l]]}))
        return N[i,j,l]
    o8=[(0,0,0),(1,0,0),(1,1,0),(0,1,0),(0,0,1),(1,0,1),(1,1,1),(0,1,1)]; ed=[(0,1),(1,2),(2,3),(3,0),(4,5),(5,6),(6,7),(7,4),(0,4),(1,5),(2,6),(3,7)]; e=0; top=[]
    for l in range(len(Z)-1):
        for j in range(len(ys)-1):
            for i in range(len(xs)-1):
                P=[((i+a)*q,(j+b)*q,(l+d)*q) for a,b,d in o8]; P+=[tuple((u+v)//2 for u,v in zip(P[a],P[b])) for a,b in ed] if q==2 else []; e+=1; c.append(("mesh.element.add",{"label":e,"kind":kind,"nodes":[nd(*p) for p in P]})); E.setdefault(M[l],[]).append(e)
                if l==len(Z)-2: top.append(e)
    S=lambda t:sorted(v for p,v in N.items() if t(X[p[0]],Y[p[1]],Zz[p[2]])); return c,N,E,S,top,f
def R1(k,nx,ny,sub=(1,1,1,2,1,1,1)):
    "quarter: x 0..25 (support at 10, load at 25), y 0..5 (edge at 0, middle at 5); mm, N, MPa"
    zs=[0,.1,.2,.3,.7,.8,.9,1.]; lay=['along','across','along','across','along','across','along']; xs=[i*10/(nx*2//5) for i in range(nx*2//5)]+[10+15*i/(nx-nx*2//5) for i in range(nx-nx*2//5+1)]; ys=[5*i/ny for i in range(ny+1)]
    c,N,E,S,top,f=block(xs,ys,zs,lay,k,sub); eps=1e-6; c=[units("mm-t-s-N-MPa")]+c; prop=(1e5,5e3,5e3,.4,.3,.3,3e3,2e3,2e3); c+=[ortho('along',*prop),ortho('across',*prop,turn=True)]
    for m in E: c+=[("model.set.create",{"name":"p"+m,"elements":E[m]}),sec({"type":"solid"},f,"p"+m,m)]
    D=lambda n,t,v:c.extend([("model.set.create",{"name":n,"nodes":S(t)})]+([("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":n},"values":v+[None]*3})] if v else []))
    D('A',lambda x,y,z:abs(x-10)<eps and z<eps,[None,None,0]); D('mid',lambda x,y,z:x>25-eps,[0,None,None]); D('my',lambda x,y,z:y>5-eps,[None,0,None])
    ed=[("model.set.create",{"name":"C","nodes":S(lambda x,y,z:x>25-eps and z>1-eps)})]; q=2 if el(k)[0]=='hex20' else 1
    line=S(lambda x,y,z:x>25-eps and z>1-eps); w=[1/6,4/6,1/6] if q==2 else [.5,.5]; F={}                         # 5 N/mm on the half, spread over the line as the elements want it
    for a in range(ny):
        for b in range(q+1): n=sorted(line,key=lambda v:next(p[1] for p,x in N.items() if x==v))[a*q+b]; F[n]=F.get(n,0)-5*5/ny*w[b]
    V=sorted(set(round(x,9) for x in F.values())); loads=["l%d"%i for i in range(len(V))]
    for v,nm in zip(V,loads):
        c+=[("model.set.create",{"name":nm,"nodes":[n for n in F if round(F[n],9)==v]}),("model.load.create",{"name":nm,"type":"force","target":{"set":nm},"vector":[0,0,v],"distribution":"per_node"})]
    c+=[step({"type":"static"},['A','mid','my'],loads),("solve.static",{"step":"S"}),("solve.probe",{"step":"S","at":[[25,5,0],[25,0,0],[25,2.5,0]]}),("solve.probe",{"step":"S","at":[[17.5,5,.1],[17.5,2.5,.1]]})]; return c
def R3(k,n,sub=(1,4,1),E3=1e7):
    "quarter 0..5, edges x = 0 and y = 0 simply supported over the whole height; inch, pound, psi"
    zs=[-.403,-.375,.375,.403]; xs=[5*i/n for i in range(n+1)]; c,N,E,S,top,f=block(xs,xs,zs,['face','core','face'],k,sub); eps=1e-6; c=[units("in-lbf-s-psi")]+c
    c+=[ortho('face',1e7,4e6,4e6,.3,0,0,1.875e6,1.875e6,1.875e6),ortho('core',10,10,E3,0,0,0,10,3e4,1.2e4)]
    for m in E: c+=[("model.set.create",{"name":"p"+m,"elements":E[m]}),sec({"type":"solid"},f,"p"+m,m)]
    D=lambda n,t,v:c.extend([("model.set.create",{"name":n,"nodes":S(t)}),("model.boundary_condition.create",{"name":n,"type":"displacement","target":{"set":n},"values":v+[None]*3})])
    D('x0',lambda x,y,z:x<eps,[None,0,0]); D('y0',lambda x,y,z:y<eps,[0,None,0]); D('x1',lambda x,y,z:x>5-eps,[0,None,None]); D('y1',lambda x,y,z:y>5-eps,[None,0,None])
    c+=[("model.set.create",{"name":"skin","faces":[{"element":e,"face":2} for e in top]}),("model.load.create",{"name":"p","type":"pressure","set":"skin","magnitude":100.}),step({"type":"static"},['x0','y0','x1','y1'],['p']),("solve.static",{"step":"S"}),("solve.probe",{"step":"S","at":[[5,5,0],[5,5,-.403],[2.5,2.5,-.403],[2.5,2.5,.403],[0,0,-.403]]})]; return c
def R3x(nm=60,K=1.,x=2.5,y=2.5):
    "Navier series for an orthotropic plate that also shears (first order), the core's stiffness in shear G (c+t)^2/c as sandwich theory has it"
    t,cc,p=.028,.75,100.; E1,E2,nu,G=1e7,4e6,.3,1.875e6; q=1-nu*nu*E2/E1; I=2*(t**3/12+t*((cc+t)/2)**2); D1,D2,D12,D6=E1/q*I,E2/q*I,nu*E2/q*I,G*I; S1,S2=3e4*(cc+t)**2/cc,1.2e4*(cc+t)**2/cc; w=sx=sy=sxy=0; h=.403
    for m in range(1,nm,2):
        for n in range(1,nm,2):
            a,b=m*pi/10,n*pi/10; L=[[D1*a*a+D6*b*b+S1,(D12+D6)*a*b,S1*a],[(D12+D6)*a*b,D6*a*a+D2*b*b+S2,S2*b],[S1*a,S2*b,S1*a*a+S2*b*b]]; r=[0,0,16*p/(pi*pi*m*n)]
            A=[L[i]+[r[i]] for i in range(3)]
            for i in range(3):
                for j in range(3):
                    if j!=i: f=A[j][i]/A[i][i]; A[j]=[u-f*v for u,v in zip(A[j],A[i])]
            X,Y,W=[A[i][3]/A[i][i] for i in range(3)]; s=(-1)**((m-1)//2+(n-1)//2); w+=W*s; sx+=-(E1/q*(a*X+nu*E2/E1*b*Y))*h*s; sy+=-(E2/q*(b*Y+nu*a*X))*h*s; sxy+=G*h*(b*X+a*Y)*math.cos(a*x)*math.cos(b*y)
    return w,sx,sy,sxy
if __name__=='__main__':
    print('R0031/3 target 0.123, 34449, 13350 (13932), 5068; series',R3x(),R3x(x=0,y=0)[3])
    for k in ('hex8 IM','hex20','hex20 R','hex8'):
        for nx,ny in ((10,1),(10,2),(20,4)):
            r=run(R1(k,nx,ny)); a,b=r[-2]['nodes'],r[-1]['nodes']; print('R1',k,nx,ny,'E: w',round(a[0]['displacement'][2],4),'sxx middle, edge, quarter',[round(z['stress'][0],1) for z in a],'D sxz',[round(z['stress'][5],2) for z in b],[round(z['stress'][4],2) for z in b],flush=True)
    for k in ('hex20','hex20 R','hex8 IM'):
        for n in (4,8,16): r=run(R3(k,n)); a=r[-1]['nodes']; print('R3',k,n,round(a[0]['displacement'][2],4),[round(x) for x in a[1]['stress'][:2]],[round(a[i]['stress'][3]) for i in (2,3,4)],flush=True)
