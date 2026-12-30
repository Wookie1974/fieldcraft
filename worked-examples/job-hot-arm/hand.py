"""By hand: heat along the tube as a fin (conduction inside, air and radiation outside), then the force of a bar that cannot grow."""
from model import *
SB=5.670374419e-8*1e-3   # W/(m2 K4) in mW/(mm2 K4)
def profile(film=FILM,eps=EPS,hot=HOT,n=1600):
    """steady temperatures at the middles of n slices, plates included"""
    dx=LEN/n; X=[(i+.5)*dx for i in range(n)]; ar=[PL*PL if x<TP or x>LEN-TP else A for x in X]; pe=[0. if x<TP or x>LEN-TP else P for x in X]; Th=[hot+(COLD-hot)*x/LEN for x in X]
    for _ in range(60):
        a=[0.]*n; b=[0.]*n; c=[0.]*n; d=[0.]*n
        for i in range(n):
            g=lambda j: K*2/(dx/ar[i]+dx/ar[j]); w=g(i-1) if i else 2*K*ar[i]/dx; e=g(i+1) if i<n-1 else 2*K*ar[i]/dx; T0=Th[i]+273.15; Ta=AIR+273.15
            hr=eps*SB*(T0*T0+Ta*Ta)*(T0+Ta); s=(film+hr)*pe[i]*dx; a[i]=-w; c[i]=-e; b[i]=w+e+s; d[i]=s*AIR+(w*hot if i==0 else 0)+(e*COLD if i==n-1 else 0)
        for i in range(1,n): m=a[i]/b[i-1]*(1 if i else 0); b[i]-=m*c[i-1]; d[i]-=m*d[i-1]
        t=[0.]*n; t[-1]=d[-1]/b[-1]
        for i in range(n-2,-1,-1): t[i]=(d[i]-c[i]*t[i+1])/b[i]
        if max(abs(p-q) for p,q in zip(t,Th))<1e-9: break
        Th=t
    return X,t
def heat_in(X,t,hot=HOT): return 2*K*PL*PL*(hot-t[0])/(X[1]-X[0])
def force(X,t): dx=X[1]-X[0]; free=sum(AL*(q-AIR) for q in t)*dx; soft=2*TP/(E*PL*PL)+LT/(E*A); return free/soft,free
if __name__=='__main__':
    for n,k in (('air and radiation',{}),('air only',dict(eps=0.)),('insulated',dict(eps=0.,film=0.))):
        X,t=profile(**k); N,u=force(X,t); at=lambda x:t[min(range(len(X)),key=lambda i:abs(X[i]-x))]; print('%-18s 100 mm %.1f C, 400 mm %.1f C, heat %.1f W, free growth %.3f mm, force %.1f kN, stress %.1f MPa'%(n,at(100),at(400),heat_in(X,t)/1e3,u,N/1e3,N/A))
    m=math.sqrt(FILM*P/K/A)/1; th=230*math.sinh(m*(LT-388))/math.sinh(m*LT); print('air only, exact fin without plates: %.1f C in the middle'%(AIR+th))
    print('fixed ends moved 1 mm apart sideways: %.1f MPa; buckling of the tube, ends fixed: %.0f kN'%(6*E*I/LT**2/(I/(B/2)),4*math.pi**2*E*I/LT**2/1e3))
