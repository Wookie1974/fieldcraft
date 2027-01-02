"""Own exact solution: square thin plate (Kirchhoff) buckling in shear, Ritz with Legendre polynomials times (1-x²)^s, s = 1 held, 2 clamped.
Energy D/2∫(w_xx+w_yy)² = τt∫w_x w_y; on [-1,1]², k = τ a² t/(π² D)"""
import numpy as np; from numpy.polynomial import legendre as L, polynomial as P
def k(s,N):
    x,w=L.leggauss(2*N+10); F=[]
    b=np.array([1.]); 
    for _ in range(s): b=P.polymul(b,[1,0,-1])
    for m in range(N):
        p=P.polymul(b,L.leg2poly([0]*m+[1])) if m else b
        v=[np.polyval(P.polyder(p,d)[::-1] if d else p[::-1],x) for d in (0,1,2)]; n=np.sqrt((w*v[2]**2).sum()); F.append([q/n for q in v])
    F=np.array(F); I=lambda a,c:np.einsum('iq,jq,q->ij',F[:,a],F[:,c],w)
    K=np.kron(I(2,2),I(0,0))+np.kron(I(0,0),I(2,2))+np.kron(I(2,0),I(0,2))+np.kron(I(0,2),I(2,0))
    G=np.kron(I(1,0),I(0,1)); G=G+G.T          # w_x w_y, symmetrised twice
    M=np.linalg.inv(np.linalg.cholesky(K)); mu=np.linalg.eigvalsh(M@G@M.T)[-1]
    return 1/mu*4/np.pi**2*1                    # a = 2: k = τt a²/(π²D), τt/D = 1/mu
for s,n in((1,'simply supported'),(2,'clamped')): print(n,[round(k(s,N),4) for N in(4,6,8,10,12,14)])
