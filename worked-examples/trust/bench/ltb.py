"""Sideways buckling of a narrow cantilever with the clamp that stops warping: E Gamma phi'''' - G J phi'' = P^2 (L-x)^2 phi/(E I), by Hermite elements. PYTHONPATH=numpy"""
import numpy as np,math
def crit(L=100.,b=5.,t=.2,E=1e4,nu=0.,warp=True,n=400):
    G=E/2/(1+nu); I=b*t**3/12; J=b*t**3/3*(1-192*t/math.pi**5/b*sum(math.tanh(k*math.pi*b/2/t)/k**5 for k in range(1,40,2))); W=E*b**3*t**3/144*(1 if warp else 1e-9); h=L/n; K=np.zeros((2*n+2,)*2); M=K.copy()
    x,w=np.polynomial.legendre.leggauss(4)
    for e in range(n):
        for xi,wi in zip((x+1)/2,w/2):
            N=np.array([1-3*xi**2+2*xi**3,h*(xi-2*xi**2+xi**3),3*xi**2-2*xi**3,h*(xi**3-xi**2)]); D=np.array([(-6*xi+6*xi**2)/h,1-4*xi+3*xi**2,(6*xi-6*xi**2)/h,3*xi**2-2*xi]); B=np.array([(-6+12*xi)/h**2,(-4+6*xi)/h,(6-12*xi)/h**2,(6*xi-2)/h]); s=slice(2*e,2*e+4); z=L-(e+xi)*h
            K[s,s]+=wi*h*(W*np.outer(B,B)+G*J*np.outer(D,D)); M[s,s]+=wi*h*z*z/(E*I)*np.outer(N,N)
    K,M=K[2:,2:],M[2:,2:]; return 1/math.sqrt(max(np.linalg.eigvals(np.linalg.solve(K,M)).real)),4.013*math.sqrt(E*I*G*J)/L**2
if __name__=='__main__':
    for L in (100.,200.,400.,800.): a,c=crit(L,n=200); b,_=crit(L,warp=False,n=200); print('L %g: with the clamp %.6f = %+.2f %% of 4.013 sqrt(EI GJ)/L2; without %+.3f %%'%(L,a,100*(a/c-1),100*(b/c-1)))
