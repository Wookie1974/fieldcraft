"""Infinite orthotropic plate with a circular hole loaded by a radial pressure on its edge: Lekhnitskii's complex potentials (Anisotropic Plates, 1968, ch. 6), fitted by least squares.
Checks FieldCraft's hoop stress on the hole edge from its own contact pressure, without contact and without elements."""
import numpy as np
from lug import *
def hoop(lam,th,srr,remote=0.,R=.5,NT=40):
    """th, srr: radial stress on the whole edge (symmetric about x); returns hoop stress; the resultant leaves at infinity"""
    E1,E2,G,nu=LAM[lam]; a11,a22,a12,a66=1/E1,1/E2,-nu/E1,1/G
    r=np.roots([a11,0,2*a12+a66,0,a22]); mu=sorted([z for z in r if z.imag>0],key=lambda z:(z.real,z.imag))
    if abs(mu[0]-mu[1])<1e-6: mu[0]*=1+1e-4j*0+1e-3
    p=[a11*m*m+a12 for m in mu]; q=[a12*m+a22/m for m in mu]
    c,s=np.cos(th),np.sin(th); x,y=R*c,R*s
    cols=[]
    def zeta(k):
        z=x+mu[k]*y; # map to the outside of the unit circle; on the hole edge zeta = e^{i th}
        return np.exp(1j*th),z
    def add(k,F): # F = Phi_k'(z_k) on the edge: stresses sx=2Re mu^2 F, sy=2Re F, sxy=-2Re mu F
        for f in (1,1j): cols.append((2*(mu[k]**2*F*f).real,2*(F*f).real,-2*(mu[k]*F*f).real))
    disp=[]
    for k in (0,1):
        e=np.exp(1j*th); # z_k = R/2[(1-i mu) e + (1+i mu)/e] -> dz/dzeta
        dz=R/2*((1-1j*mu[k])-(1+1j*mu[k])/e**2)
        add(k,(1/e)/dz); disp+=[(2*np.pi*(1j*1*p[k])*1,2*np.pi*(1j*q[k])),(2*np.pi*(1j*1j*p[k]),2*np.pi*(1j*1j*q[k]))]   # log term A ln zeta
        for n in range(1,NT+1): add(k,(-n*e**(-n-1))/dz); disp+=[(0,0),(0,0)]
    C=np.array([[u for u in col] for col in cols]) # ncol,3,npt
    rr=(C[:,0]*c*c+C[:,1]*s*s+2*C[:,2]*s*c).T; rt=((C[:,1]-C[:,0])*s*c+C[:,2]*(c*c-s*s)).T; tt=(C[:,0]*s*s+C[:,1]*c*c-2*C[:,2]*s*c).T
    D=np.array([[2*np.real(u),2*np.real(v)] for u,v in disp]).T; W=1e3/abs(D).max()
    A=np.vstack([rr,rt,D*W]); b=np.concatenate([srr-remote*c*c,remote*s*c,[0,0]]); sc=np.linalg.norm(A,axis=0); sol,res,rk,_=np.linalg.lstsq(A/sc,b,rcond=1e-13); sol/=sc
    return tt@sol+remote*s*s,np.abs(A@sol-b)[:-2].max()
if __name__=="__main__":
    t=np.linspace(0,2*np.pi,721)[:-1]
    for lam in ('iso','90','45','0'): # open hole under tension 1: 3 for steel-like; 1+sqrt(2(sqrt(E1/E2)-nu)+E1/G) at 90 deg
        E1,E2,G,nu=LAM[lam]; h,e=hoop(lam,t,0*t,1.); print('open hole',lam,'%.3f'%h[180],'formula %.3f'%(1+math.sqrt(2*(math.sqrt(E1/E2)-nu)+E1/G)))
    for lam,w,nth in (('iso',20,180),('90',20,180),('45',20,180),('0',20,180),('90',40,180),('0',40,180)):
        K,a,ca,sr,n,wr,out=go(lam,w,nth,e=max(10.,w)); T=np.array([o[0] for o in out])*np.pi/180; S=np.array([o[2] for o in out]); H=np.array([o[1] for o in out]); S[T>math.radians(ca)]=0
        P=-2*.5*np.trapezoid(S*np.cos(T),T); S=S/P; t2=np.concatenate([T,2*np.pi-T[1:-1][::-1]]); s2=np.concatenate([S,S[1:-1][::-1]])
        h,err=hoop(lam,t2,s2,remote=.5/w); m=len(T); j=int(np.argmax(h[:m]))
        print(lam,'w/d',w,'FieldCraft %.3f at %g; Lekhnitskii %.3f at that angle, largest %.3f at %.1f; residual %.3f, pressure sum %.3f'%(K,a,h[int(np.argmax(H))],h[j],math.degrees(T[j]),err,P),flush=True)
