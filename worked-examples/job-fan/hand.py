"""The console by hand: a plate that bends and shears (Timoshenko beam with its own mass), exact at every frequency, with the machine as a rigid body on its end.
State along the plate: z movement w, turn about y, bending moment M, shear force Q, and movement u along the plate with its force N. Complex stiffness E(1+i eta)."""
import math,cmath
E,NU,RHO,ETA=210000.,.3,7.85e-9,.02          # MPa, t/mm3
L,B,T=300.,200.,20.                           # plate between wall and machine, mm
MM,JM,XC,ZC=.030,300.,75.,140.                # machine: 30 kg, 0.30 kg m2 about its own centre, centre 75 mm beyond the plate's end and 140 mm above its middle plane
U=6e-4                                        # out-of-balance 0.6 kg mm = 6e-4 t mm
def mul(a,b): return [[sum(a[i][k]*b[k][j] for k in range(len(b))) for j in range(len(b[0]))] for i in range(len(a))]
def expm(A,l):
    n=len(A); s=12; h=l/2**s; I=[[1.+0j if i==j else 0j for j in range(n)] for i in range(n)]; R=[r[:] for r in I]; P=[r[:] for r in I]
    for k in range(1,14): P=[[x*h/k for x in r] for r in mul(P,A)]; R=[[a+b for a,b in zip(r,q)] for r,q in zip(R,P)]
    for _ in range(s): R=mul(R,R)
    return R
def solve(A,b):
    n=len(b); M=[r[:]+[x] for r,x in zip(A,b)]
    for i in range(n):
        p=max(range(i,n),key=lambda k:abs(M[k][i])); M[i],M[p]=M[p],M[i]
        for k in range(n):
            if k!=i: f=M[k][i]/M[i][i]; M[k]=[x-f*y for x,y in zip(M[k],M[i])]
    return [M[i][n]/M[i][i] for i in range(n)]
def response(f,Fx=1.,Fz=-1j,eta=ETA,extra=None,T=T,nu=NU,at=()):
    """amplitudes of the machine's centre (x, z, turn) and the moment at the wall, for a force Fx, Fz at the centre. `extra`(w) is the force per movement with which something hung on the machine pulls it back"""
    w=2*math.pi*f; e=E*(1+1j*eta); g=e/2/(1+nu); I=B*T**3/12; A=B*T; k=5/6.
    # z: w' = Q/(kGA) - th ; th' = M/EI ; M' = Q - rho I w2 th; th is the turn about +y, which moves what lies further out down
    S=[[0,-1,0,1/(k*g*A)],[0,0,1/(e*I),0],[0,-RHO*I*w*w,0,1],[-RHO*A*w*w,0,0,0]]
    H=expm(S,L); al=cmath.sqrt(RHO*w*w/e); c,s=cmath.cos(al*L),cmath.sin(al*L)
    # unknown at the wall: M0, Q0, N0. At the end: w,th,M,Q from H; u=N0/(EA al) s ; N=N0 c
    def end(M0,Q0,N0): v=[H[i][2]*M0+H[i][3]*Q0 for i in range(4)]; return [*v,N0*s/(e*A*al),N0*c]
    rows=[]; 
    def resid(x):
        W,th,M,Q,u,N=end(*x); uc=u+ZC*th; wc=W-XC*th       # centre of the machine
        fz=extra(w)*wc if extra else 0
        # machine: mass times acceleration = F minus what it gives the plate
        return [-MM*w*w*uc+N, -MM*w*w*wc+Q+fz, -JM*w*w*th+M+Q*XC-N*ZC, uc,wc,th,W,M]
    z=resid((0,0,0)); cols=[resid(tuple(1. if i==j else 0. for i in range(3))) for j in range(3)]
    x=solve([[cols[j][i] for j in range(3)] for i in range(3)],[Fx,Fz,0]); r=[sum(cols[j][i]*x[j] for j in range(3)) for i in range(8)]
    def top(a): G=expm(S,a); return abs((G[2][2]*x[0]+G[2][3]*x[1])/(B*T*T/6)+x[2]*cmath.cos(al*a)/A)     # stress on top of the plate at a: bending and the force along it
    return dict(top=[top(a) for a in at],x=abs(r[3]),z=abs(r[4]),turn=abs(r[5]),end=abs(r[6]),M0=abs(x[0]),Q0=abs(x[1]))
def absorber(m,k,c):
    """a mass m on a spring k and a damper c: the force that holds back what it hangs on, per movement"""
    return lambda w:-m*w*w*(k+1j*w*c)/(k+1j*w*c-m*w*w)
def peaks(lo,hi,n=4000,what='z',**k):
    a=[(lo+(hi-lo)*i/n) for i in range(n+1)]; r=[response(f,**k)[what] for f in a]; return [(a[i],r[i]) for i in range(1,n) if r[i]>r[i-1] and r[i]>r[i+1]]
if __name__=='__main__':
    print('static, 1 N down:',response(.01,0,1,0)); I=B*T**3/12; print(' by formula at the end',L**3/3/E/I+XC*L*L/2/E/I+L/(5/6*E/2.6*B*T)); 
    print('peaks',peaks(5,400,2000))
    for f in (10,16.7,24.7,30,35,40,50): r=response(f); F=U*(2*math.pi*f)**2; print(f,'F %.1f N'%F,{k:round(v*F,4) for k,v in r.items() if k!='top'})
