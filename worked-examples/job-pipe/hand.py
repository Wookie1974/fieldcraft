"""The pipe by hand: two anchors, two legs, one elbow, warmed up. Force method: cut it loose at the far anchor, let it grow, and find the force and moment that bring the end back.
The elbow bends k times as easily as the same length of straight pipe, because its round section goes oval (von Karman 1911; k = 1.65/h, h = t R / r^2, as in the ASME piping codes)."""
import math
D,T=168.3,7.11; RO,RI=D/2,D/2-T; RM=(D-T)/2; R=1.5*152.4      # 6 inch schedule 40, long elbow 1.5 x nominal
E,NU=203e3,.3; AL=1.2e-5; DT=180.                            # carbon steel, 20 to 200 degC
LA,LB=6000.,4000.                                            # anchor to the corner where the legs would meet
AR=math.pi*(RO**2-RI**2); I=math.pi/4*(RO**4-RI**4); Z=I/RO; G=E/2/(1+NU)
H=T*R/RM**2; K=1.65/H; SIF=.9/H**(2/3)
KS=2*(1+NU)/(4+3*NU)                                         # shear factor of a thin round tube (Cowper 1966)
def path(n=2000):
    """pieces (middle x, y, direction, length, elbow?) from the anchor at (0,0) along x, round the elbow, up along y to (LA,LB)"""
    o=[]; a=LA-R; b=LB-R
    for L,f in ((a,lambda s:(s,0.,0.)),(b,None)): 
        if f: o+=[(L*(i+.5)/n,0.,0.,L/n,0) for i in range(n)]
    o+=[(a+R*math.sin((i+.5)/n*math.pi/2),R-R*math.cos((i+.5)/n*math.pi/2),(i+.5)/n*math.pi/2,R*math.pi/2/n,1) for i in range(n)]
    return o+[(LA,R+b*(i+.5)/n,math.pi/2,b/n,0) for i in range(n)]
def solve3(A,b):
    A=[r[:]+[v] for r,v in zip(A,b)]
    for i in range(3):
        p=max(range(i,3),key=lambda r:abs(A[r][i])); A[i],A[p]=A[p],A[i]
        for r in range(3):
            if r!=i: f=A[r][i]/A[i][i]; A[r]=[x-f*y for x,y in zip(A[r],A[i])]
    return [A[i][3]/A[i][i] for i in range(3)]
def expand(k=K,shear=True,n=2000):
    """force (Fx,Fy) and moment M of the far anchor on the pipe, and the moment M(x,y) anywhere"""
    F=[[0.]*3 for _ in range(3)]
    for x,y,t,ds,el in path(n):
        m=(-(LB-y),LA-x,1.); c,s=math.cos(t),math.sin(t); nn=(c,s,0.); v=(-s,c,0.)
        for i in range(3):
            for j in range(3): F[i][j]+=ds*(m[i]*m[j]*(k if el else 1)/E/I+nn[i]*nn[j]/E/AR+(v[i]*v[j]/G/AR/KS if shear else 0))
    fx,fy,mz=solve3(F,[-AL*DT*LA,-AL*DT*LB,0.])
    return fx,fy,mz,lambda x,y:-fx*(LB-y)+fy*(LA-x)+mz
if __name__=='__main__':
    print('h %.3f, elbow bends %.2f times as easily, stress factor %.2f; A %.0f mm2, I %.4g mm4, Z %.4g mm3'%(H,K,SIF,AR,I,Z))
    for k in (1.,K):
        fx,fy,mz,M=expand(k); e=[abs(M(x,y)) for x,y,t,ds,el in path(400) if el]; print('k %.2f: far anchor %.0f, %.0f N, %.4g N mm; near anchor moment %.4g; largest in the elbow %.4g: M/Z %.1f MPa at the anchor, %.1f in the elbow (times %.2f = %.1f)'%(k,fx,fy,mz,M(0,0),max(e),max(abs(mz),abs(M(0,0)))/Z,max(e)/Z,SIF,SIF*max(e)/Z))
