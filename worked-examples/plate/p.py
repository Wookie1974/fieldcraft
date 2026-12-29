import sys,math; sys.path.insert(0,'..'); from fc import *
E,NU=210000.,.3; d,t=500.,10.; D=E*t**3/12/(1-NU**2); b=2*d
def ritz(a,g,al,N=2,nt=60,GJ=0):
    """k of NACA TN 1825's stability problem: w = sin(m pi x/a) sum a_n sin(n pi y/b), one mid stiffener, no torsion (GJ over dD as an extra)"""
    best=9e9
    B=N*d; beta=a/d
    for m in range(1,9):
        for par in (0,1): # odd n (stiffener bends), even n (node there, only torsion)
            ns=range(1+par,nt,2); la=m*math.pi/a
            # plate: B a/4 D (la^2+(n pi/B)^2)^2 a_n^2 - sig t la^2 B a/4 ; stiffener: a/2 (EI la^4 - sig A la^2)(sum a_n sin)^2 ; torsion a/2 GJ la^2 (sum a_n n pi/B cos)^2 
            # secular equation: 1 = -c sum s_n^2 / p_n
            def f(k):
                sig=k*math.pi**2*D/d**2/t; p=[B/4*(D*(la**2+(n*math.pi/B)**2)**2-sig*t*la**2) for n in ns]
                if par==0: c=.5*(g*d*D*la**4-sig*al*d*t*la**2); s=[1.]*len(p)
                else: c=.5*GJ*d*D*la**2; s=[(n*math.pi/B)**2 for n in ns]
                return p,c,s
            def neg(k): # negative eigenvalues of diag(p) + c s s^T (inertia of the bordered matrix)
                p,c,s=f(k); n=sum(x<0 for x in p)
                if c==0: return n
                S=sum(y/x for x,y in zip(p,s)); return n+(-1/c-S<0)-(-1/c<0)
            lo,hi=0,60.0123457
            for _ in range(60):
                mid=(lo+hi)/2
                if neg(mid)>0: hi=mid
                else: lo=mid
            if hi<best: best,bm=hi,(m,'bends' if par==0 else 'node')
    return best,bm
if __name__=="__main__":
    for bb,g,read in ((2,0,.85),(4,2,1.47),(4,10,1.80),(4,20,2.32),(4,30,2.79),(4,40,3.18),(3,20,2.75),(4,60,4.0)): print(bb,g,[round(ritz(bb*d,g,.2)[0],3),ritz(bb*d,g,.2)[1]],'chart',read)
