"""Exact values to check a shell with large movements against, each from its own equation and not from a finite element program.
elastica: strip clamped at one end, force across the other end (inextensible, no shear), by its elliptic form as an initial value problem
roll: strip under an end moment: a circle
plate: round clamped plate under pressure, von Karman's equations for a plate with moderately large deflection, by Newton on finite differences"""
import math
def elastica(a,n=4000):
    "a = P L^2/(E I); tip: (down, towards the clamp) / L. theta'' = -a cos(theta), theta(0)=0, theta'(1)=0"
    def shoot(k):
        th,m,x,y=0.,k,0.,0.; h=1/n
        f=lambda th,m:(m,-a*math.cos(th),math.cos(th),math.sin(th))
        for _ in range(n):
            k1=f(th,m); k2=f(th+h/2*k1[0],m+h/2*k1[1]); k3=f(th+h/2*k2[0],m+h/2*k2[1]); k4=f(th+h*k3[0],m+h*k3[1])
            th+=h/6*(k1[0]+2*k2[0]+2*k3[0]+k4[0]); m+=h/6*(k1[1]+2*k2[1]+2*k3[1]+k4[1]); x+=h/6*(k1[2]+2*k2[2]+2*k3[2]+k4[2]); y+=h/6*(k1[3]+2*k2[3]+2*k3[3]+k4[3])
        return m,x,y
    lo,hi=0.,a
    for _ in range(80): mid=(lo+hi)/2; lo,hi=(mid,hi) if shoot(mid)[0]<0 else (lo,mid)
    _,x,y=shoot(lo); return y,1-x
def roll(f): a=2*math.pi*f; return (1-math.cos(a))/a,1-math.sin(a)/a                      # tip across, tip back, over the length, at the share f of the moment that closes the circle
def plate(Q,nu=.3,n=200):
    """Q = q R^4/(E t^4): middle deflection / t. Unknown slope s = w' and radial force; r 0..1. D(s''+s'/r-s/r^2) = N s + q r/2 ; N: r (1/r (r^2 N)')' = -E t s^2/2"""
    h=1/n; c=1/(12*(1-nu*nu)); r=[i*h for i in range(n+1)]; s=[0.]*(n+1); N=[0.]*(n+1); w0=0.
    def tri(a,b,c_,d):
        m=len(b); b=b[:]; d=d[:]
        for i in range(1,m): k=a[i]/b[i-1]; b[i]-=k*c_[i-1]; d[i]-=k*d[i-1]
        x=[0.]*m; x[-1]=d[-1]/b[-1]
        for i in range(m-2,-1,-1): x[i]=(d[i]-c_[i]*x[i+1])/b[i]
        return x
    steps=max(1,int(Q/5)); 
    for st in range(1,steps+1):
        q=Q*st/steps
        for it in range(400):
            # F = r N: F'' + F'/r - F/r^2 = -s^2/2, F(0)=0, u(1)=0: F'(1)-nu F(1)=0
            a=[0.]*(n+1);b=[1.]*(n+1);e=[0.]*(n+1);d=[0.]*(n+1)
            for i in range(1,n): a[i]=1/h/h-1/2/h/r[i]; b[i]=-2/h/h-1/r[i]**2; e[i]=1/h/h+1/2/h/r[i]; d[i]=-s[i]**2/2/r[i]
            # ghost point at the rim
            a[n]=2/h/h; b[n]=-2/h/h+2*h*nu*(1/h/h+1/2/h)-1; d[n]=-s[n]**2/2
            F=tri(a,b,e,d); 
            a=[0.]*(n+1);b=[1.]*(n+1);e=[0.]*(n+1);d=[0.]*(n+1)
            for i in range(1,n): a[i]=c*(1/h/h-1/2/h/r[i]); b[i]=c*(-2/h/h-1/r[i]**2)-F[i]/r[i]; e[i]=c*(1/h/h+1/2/h/r[i]); d[i]=q*r[i]/2
            new=tri(a,b,e,d); g=max(abs(x-y) for x,y in zip(new,s)); s=[.5*x+.5*y for x,y in zip(new,s)]
            if g<1e-10: break
    return h*(sum(s[1:-1])+(s[0]+s[-1])/2)*-1,3/16*(1-nu*nu)*Q
if __name__=='__main__':
    for a in (1,4,10): print('elastica %g: down %.5f, back %.5f of the length'%(a,*elastica(a)))
    for f in (.25,.5,1.): print('roll %g: across %.5f back %.5f'%(f,*roll(f)))
    for Q in (.1,1,2,5,10,20,50,100): w,l=plate(Q); w2,_=plate(Q,n=400); print('plate Q %g: %.5f (finer %.5f) of the thickness; linear %.4f, %.2f times too much'%(Q,w,w2,l,l/w2))
