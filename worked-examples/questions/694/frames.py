"""Exact buckling loads for beams, each found twice: from its characteristic equation and with a small beam program of our own (cubic shapes, consistent K_sigma, Sturm count)."""
import math
E=210e3; A=B=50.; I=50.**4/12; EI=E*I
def root(f,lo,hi,n=4000):
    """first sign change of f that is not a pole"""
    x0,f0=lo,f(lo)
    for i in range(1,n+1):
        x=lo+(hi-lo)*i/n; y=f(x)
        if f0*y<0 and abs(y)<50*(1+abs(f0)):
            a,b=x0,x
            for _ in range(80):
                m=(a+b)/2
                if f(a)*f(m)<=0: b=m
                else: a=m
            if abs(f(a))<1e-3*(1+abs(f0)): return a
        x0,f0=x,y
class Plane:
    def __init__(s): s.P=[]; s.E=[]; s.fix=set()
    def node(s,x,y): s.P.append((x,y)); return len(s.P)-1
    def member(s,i,j,n,I,N,EA=1e12):
        """N: compression for load factor 1"""
        a,b=s.P[i],s.P[j]; L=[i]+[s.node(a[0]+(b[0]-a[0])*k/n,a[1]+(b[1]-a[1])*k/n) for k in range(1,n)]+[j]
        for p,q in zip(L,L[1:]): s.E.append((p,q,I,N,EA))
        return L
    def count(s,lam):
        """how many buckling loads lie below lam: negative pivots of K - lam K_sigma"""
        d=[i for i in range(3*len(s.P)) if i not in s.fix]; at={v:k for k,v in enumerate(d)}; n=len(d); K=[dict() for _ in range(n)]
        for p,q,I,N,EA in s.E:
            (x0,y0),(x1,y1)=s.P[p],s.P[q]; L=math.hypot(x1-x0,y1-y0); c,t=(x1-x0)/L,(y1-y0)/L; k=E*I/L**3; g=-lam*N/30/L
            b=[[12*k+36*g,(6*k+3*g)*L,-12*k-36*g,(6*k+3*g)*L],[0,(4*k+4*g)*L*L,(-6*k-3*g)*L,(2*k-g)*L*L],[0,0,12*k+36*g,(-6*k-3*g)*L],[0,0,0,(4*k+4*g)*L*L]]
            T=[(-t,c,0,0,0,0),(0,0,1,0,0,0),(0,0,0,-t,c,0),(0,0,0,0,0,1)]; U=(c,t,0,-c,-t,0); D=[3*p,3*p+1,3*p+2,3*q,3*q+1,3*q+2]
            for i in range(6):
                for j in range(6):
                    if D[i] in at and D[j] in at:
                        v=EA/L*U[i]*U[j]+sum((b[m][o] if m<=o else b[o][m])*T[m][i]*T[o][j] for m in range(4) for o in range(4))
                        r=K[at[D[i]]]; r[at[D[j]]]=r.get(at[D[j]],0)+v
        neg=0
        for i in range(n):
            r=K[i]; p=r[i]; neg+=p<0
            for j in [j for j in r if j>i]:
                f=r[j]/p
                for m,v in r.items():
                    if m>=i: K[j][m]=K[j].get(m,0)-f*v
        return neg
    def first(s,guess):
        lo,hi=0.,guess*1.5
        while s.count(hi)<1: hi*=2
        for _ in range(60): m=(lo+hi)/2; lo,hi=(lo,m) if s.count(m) else (m,hi)
        return hi
def column(L,bottom,top,n=16):
    f=Plane(); a,b=f.node(0,0),f.node(0,L); f.member(a,b,n,I,1.)
    f.fix|={0,1}|({2} if bottom=='fixed' else set())|({3} if top!='free' else set())|({5} if top=='fixed' else set()); return f
def portal(h,L,Ib,base,sway,P=(1.,1.),n=12):
    f=Plane(); a,b,c,d=f.node(0,0),f.node(0,h),f.node(L,h),f.node(L,0); f.member(a,b,n,I,P[0]); f.member(b,c,n,Ib,0.); f.member(d,c,n,I,P[1])
    f.fix|={0,1,9,10}|({2,11} if base=='fixed' else set())|(set() if sway else {3}); return f
if __name__=='__main__':
    L=5000.
    for name,u,bc in (('pinned, pinned',math.pi,('pinned','pinned')),('fixed, free',math.pi/2,('fixed','free')),('fixed, pinned',root(lambda x:math.tan(x)-x,4.,4.6),('fixed','pinned')),('fixed, fixed',2*math.pi,('fixed','fixed'))):
        ex=u*u*EI/L**2; print('column %-16s u %.6f  N %.3f kN  own program %.3f'%(name,u,ex/1e3,column(L,*bc).first(ex)/1e3))
    h,S=4000.,6000.
    for Ib in (I,2*I):
        r=Ib*h/I/S
        for name,f,lo,hi,a in (('pinned feet, sways',lambda u:u*math.tan(u)-6*r,1e-6,math.pi/2-1e-9,('pinned',True)),('fixed feet, sways',lambda u:u/math.tan(u)+6*r,math.pi/2,math.pi-1e-9,('fixed',True)),
            ('pinned feet, braced',lambda u:u*u/(1-u/math.tan(u))+2*r,math.pi,4.49,('pinned',False)),('fixed feet, braced',lambda u:u*(math.sin(u)-u*math.cos(u))/(2*(1-math.cos(u))-u*math.sin(u))+2*r,4.4935,2*math.pi-1e-6,('fixed',False))):
            u=root(f,lo,hi,200000); ex=u*u*EI/h**2; print('portal, beam I x %g, %-20s u %.6f  each column %.3f kN  own program %.3f'%(Ib/I,name,u,ex/1e3,portal(h,S,Ib,*a).first(ex)/1e3))
    q=portal(h,S,I,'pinned',True,(1.,0.)).first(20e3); print('portal, pinned feet, sways, load on one column only: %.3f kN'%(q/1e3))
