# uniform cantilever turning at eta: w = x^2 .. x^(n+1), exact integrals; smallest root of det via inverse iteration in fractions->floats
from fractions import Fraction as F
import math
def low(eta,n=9):
    p=[k+2 for k in range(n)]; K=[[F(a*(a-1)*b*(b-1),a+b-3)+F(eta*eta*a*b,2)*(F(1,a+b-1)-F(1,a+b+1)) for b in p] for a in p]; M=[[F(1,a+b+1) for b in p] for a in p]
    def solve(A,y):
        A=[r[:]+[v] for r,v in zip(A,y)]
        for i in range(n):
            q=next(j for j in range(i,n) if A[j][i]); A[i],A[q]=A[q],A[i]
            for j in range(n):
                if j!=i and A[j][i]: f=A[j][i]/A[i][i]; A[j]=[u-f*v for u,v in zip(A[j],A[i])]
        return [A[i][n]/A[i][i] for i in range(n)]
    x=[F(1)]+[F(0)]*(n-1)
    for _ in range(8):
        y=solve(K,[sum(m*v for m,v in zip(r,x)) for r in M]); s=max(map(abs,y)); x=[F(v/s).limit_denominator(10**12) for v in y]
    d=lambda A: sum(x[i]*A[i][j]*x[j] for i in range(n) for j in range(n)); return math.sqrt(d(K)/d(M))
for e in (0,3,6): f=low(e); print(e,round(f,4),round(math.sqrt(f*f-e*e),4))
