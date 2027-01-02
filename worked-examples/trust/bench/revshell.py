"""our own thin shell of revolution, apart from FieldCraft, in plain Python: Kirchhoff shell on the true curved meridian, r- and z-displacement as cubic Hermite in the arc length, energy from stretch and change of curvature. Shows whether a published target is right."""
import math
GP=[(-.9061798459386640,.2369268850561891),(-.5384693101056831,.4786286704993665),(0.,.5688888888888889),(.5384693101056831,.4786286704993665),(.9061798459386640,.2369268850561891)]
def herm(q,h): return [1-3*q*q+2*q**3,h*(q-2*q*q+q**3),3*q*q-2*q**3,h*(q**3-q*q)],[(-6*q+6*q*q)/h,1-4*q+3*q*q,(6*q-6*q*q)/h,3*q*q-2*q],[(-6+12*q)/h/h,(-4+6*q)/h,(6-12*q)/h/h,(6*q-2)/h]
def rows(f,k,s,q,h):
    r,z,c,d=f(s); N,N1,N2=herm(q,h); c1,d1=-k*d,k*c; es=[0.]*8;et=[0.]*8;ks=[0.]*8;kt=[0.]*8;w=[0.]*8;b=[0.]*8
    for a,i,j in ((0,0,2),(1,1,3),(2,4,6),(3,5,7)):                     # unknowns of a node: u, u', w, w'
        es[i]=c*N1[a]; es[j]=d*N1[a]; et[i]=N[a]/r; b[i]=d*N1[a]; b[j]=-c*N1[a]; ks[i]=d1*N1[a]+d*N2[a]; ks[j]=-c1*N1[a]-c*N2[a]; w[i]=d*N[a]; w[j]=-c*N[a]
    return r,es,et,ks,[c/r*x for x in b],w,b
def run(pieces,t,E,nu,press,fix,join,ask):
    D=E*t/(1-nu*nu); B=D*t*t/12; off=[]; nn=0
    for p in pieces: off.append(nn); nn+=p[2]+1
    n=4*nn; K=[{} for _ in range(n)]; F=[0.]*n
    def add(i,j,v): K[i][j]=K[i].get(j,0.)+v
    for (f,L,m,k),p,o in zip(pieces,press,off):
        h=L/m
        for e in range(m):
            for x,g in GP:
                q=(x+1)/2; r,es,et,ks,kt,w,_=rows(f,k,(e+q)*h,q,h); J=g*h/2*r
                for a in range(8):
                    F[4*(o+e)+a]+=J*p*w[a]
                    for b in range(8): add(4*(o+e)+a,4*(o+e)+b,J*(D*(es[a]*es[b]+et[a]*et[b]+nu*(es[a]*et[b]+et[a]*es[b]))+B*(ks[a]*ks[b]+kt[a]*kt[b]+nu*(ks[a]*kt[b]+kt[a]*ks[b]))))
    nod=lambda p,e:off[p]+(pieces[p][2] if e else 0)
    def rot(p,e): r,z,c,d=pieces[p][0](pieces[p][1] if e else 0.); i=4*nod(p,e); return {i+1:d,i+3:-c}
    C=[]
    for p,e,w in fix: i=4*nod(p,e); C+=[{i:1.}]*('r' in w)+[{i+2:1.}]*('z' in w)+[rot(p,e)]*('b' in w)
    for (p,e),(q,g) in join:
        i,j=4*nod(p,e),4*nod(q,g); R=rot(p,e)
        for a,v in rot(q,g).items(): R[a]=R.get(a,0.)-v
        C+=[{i:1.,j:-1.},{i+2:1.,j+2:-1.},R]
    big=1e7*D/t                                                             # held by stiff springs
    for c in C:
        for a,v in c.items():
            for b,w in c.items(): add(a,b,big*v*w*(t if len(c)>1 and (a%2) else 1))
    for i in range(n):                                                      # elimination, sparse rows
        pv=K[i][i]
        for j in [j for j in K[i] if j>i]:
            l=K[j].get(i,0.)/pv
            if l:
                for k_,v in K[i].items():
                    if k_>=i: K[j][k_]=K[j].get(k_,0.)-l*v
                F[j]-=l*F[i]
    x=[0.]*n
    for i in range(n-1,-1,-1): x[i]=(F[i]-sum(v*x[j] for j,v in K[i].items() if j>i))/K[i][i]
    o=[]
    for p,e in ask:
        f,L,m,k=pieces[p]; h=L/m; a=4*(nod(p,e)-(1 if e else 0)); u=x[a:a+8]; r,es,et,ks,kt,w,b=rows(f,k,L if e else 0.,1. if e else 0.,h); es,et,ks,kt=[sum(y*z for y,z in zip(v,u)) for v in (es,et,ks,kt)]
        o.append([[E/(1-nu*nu)*(es+y*ks+nu*(et+y*kt))/1e6,E/(1-nu*nu)*(et+y*kt+nu*(es+y*ks))/1e6] for y in (-t/2,0,t/2)])
    return o
def ln(a,b): L=math.dist(a,b); c,d=(b[0]-a[0])/L,(b[1]-a[1])/L; return (lambda s:(a[0]+c*s,a[1]+d*s,c,d)),L,0.
def ar(c,R,a,b): g=1 if b>a else -1; return (lambda s:(c[0]+R*math.cos(a+g*s/R),c[1]+R*math.sin(a+g*s/R),-g*math.sin(a+g*s/R),g*math.cos(a+g*s/R))),R*abs(b-a),g/R
if __name__=='__main__':
    pi=math.pi; P=lambda q,n:(q[0],q[1],n,q[2]); E=210e9; eps=1e-6; sh=lambda o,i:[[round(a[j][i],2) for j in (0,1,2)] for a in o]
    o=run([P(ln([1,0],[1,3]),60)],.01,E,.3,[1e6],[(0,0,'zb')],[],[(0,0)]); print('tube: round 100, along 0:',sh(o,1),sh(o,0))
    for n in (15,30,60):
        th=math.asin(.6); cyl=ln([.25,0],[.25,.5]); tor=ar([.1875,.5],.0625,0,pi/2+th); dish=ar([0,.75],.25,-pi/2+th,-pi/2+eps)
        o=run([P(cyl,2*n),P(tor,n),P(dish,n)],.01,E,.3,[1e6]*3,[(0,0,'zb'),(2,1,'rb')],[((0,1),(1,0)),((1,1),(2,0))],[(1,1),(2,0),(0,0)]); print('LE8',n,'inside, middle, outside; round at D',sh(o,1),'along',sh(o,0),flush=True)
        r=1/math.sqrt(2); lo=ln([r,0],[r,1]); up=ln([r,1],[r,2]); cap=ar([0,1+r],1,-pi/2+eps,-pi/4)
        o=run([P(lo,2*n),P(cap,2*n),P(up,2*n)],.01,E,.3,[0,1e6,1e6],[(0,0,'rzb'),(1,0,'rb')],[((0,1),(1,1)),((0,1),(2,0))],[(2,0),(0,1),(1,1)]); print('LE9',n,'along at C: upper, lower, dish',sh(o,0),flush=True)
