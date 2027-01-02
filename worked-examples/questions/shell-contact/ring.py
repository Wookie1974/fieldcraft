"""our own ring: half a ring of 720 straight beams with bending and stretching, nodes that may not go through a rigid cradle (found by trying which of them touch)"""
import math
class Band:
    """symmetric positive matrix with half bandwidth 6, factored L D L^T"""
    def __init__(s,n,w=6): s.n,s.w=n,w; s.a=[[0.]*(w+1) for _ in range(n)]
    def add(s,i,j,v):
        if i>=j: s.a[i][i-j]+=v
    def hold(s,d):
        for k in range(1,s.w+1):
            s.a[d][k]=0.
            if d+k<s.n: s.a[d+k][k]=0.
        s.a[d][0]=1.
    def factor(s):
        a,w=s.a,s.w
        for i in range(s.n):
            for j in range(max(0,i-w),i):
                v=a[i][i-j]
                for k in range(max(0,i-w),j): v-=a[i][i-k]*a[j][j-k]*a[k][0] if j-k<=w else 0.
                a[i][i-j]=v/a[j][0]
            a[i][0]-=sum(a[i][i-k]**2*a[k][0] for k in range(max(0,i-w),i))
    def solve(s,f):
        a,w,n=s.a,s.w,s.n; x=list(f)
        for i in range(n): x[i]-=sum(a[i][i-k]*x[k] for k in range(max(0,i-w),i))
        for i in range(n): x[i]/=a[i][0]
        for i in range(n-1,-1,-1): x[i]-=sum(a[k][k-i]*x[k] for k in range(i+1,min(n,i+w+1)))
        return x
def dense(A,b):
    n=len(b); M=[r[:]+[v] for r,v in zip(A,b)]
    for i in range(n):
        p=max(range(i,n),key=lambda r:abs(M[r][i])); M[i],M[p]=M[p],M[i]
        for r in range(i+1,n):
            q=M[r][i]/M[i][i]
            if q: M[r]=[x-q*y for x,y in zip(M[r],M[i])]
    x=[0.]*n
    for i in range(n-1,-1,-1): x[i]=(M[i][n]-sum(M[i][k]*x[k] for k in range(i+1,n)))/M[i][i]
    return x
def ring(R,t,b,E,P=0.,q=0.,beta=60.,c=0.,n=360,free=False,every=2):
    """P: line force down on the top (whole ring); q: force down per area (weight); cradle up to beta degrees from the bottom, radius larger by c, touching at the bottom.
    gives angles from the bottom, movement outward and down there, moments (whole width, + = tension inside), force of the cradle on each node (radial, half ring), down movement of the top"""
    A=b*t; I=b*t**3/12; N=3*n+3; ph=[math.pi*i/n for i in range(n+1)]; x=[R*math.sin(p) for p in ph]; z=[-R*math.cos(p) for p in ph]; K=Band(N); f=[0.]*N; ke=[]
    for e in range(n):
        dx,dz=x[e+1]-x[e],z[e+1]-z[e]; L=math.hypot(dx,dz); C,S=dx/L,dz/L; T=[[0.]*6 for _ in range(6)]
        for o in (0,3): T[o][o],T[o][o+1],T[o+1][o],T[o+1][o+1],T[o+2][o+2]=C,S,-S,C,1.
        a=E*A/L; k=E*I/L**3; k1=[[a,0,0,-a,0,0],[0,12*k,6*k*L,0,-12*k,6*k*L],[0,6*k*L,4*k*L*L,0,-6*k*L,2*k*L*L],[-a,0,0,a,0,0],[0,-12*k,-6*k*L,0,12*k,-6*k*L],[0,6*k*L,2*k*L*L,0,-6*k*L,4*k*L*L]]
        kt=[[sum(k1[i][l]*T[l][j] for l in range(6)) for j in range(6)] for i in range(6)]
        for i in range(6):
            for j in range(6): K.add(3*e+i,3*e+j,sum(T[l][i]*kt[l][j] for l in range(6)))
        ke.append(kt); f[3*e+1]-=q*b*L/2; f[3*e+4]-=q*b*L/2
    f[3*n+1]-=P/2; hold=[0,2,3*n,3*n+2]+([1] if free else [])
    if not free:
        for i in range(n+1): K.a[3*i+1][0]+=E*I/R**3*1e-7          # so that the ring can be asked without its cradle
    for d in hold: K.hold(d); f[d]=0.
    K.factor(); u=K.solve(f); m=[] if free else [i for i in range(0,n+1,every) if math.degrees(ph[i])<=beta+1e-9]; lam=[0.]*len(m)
    if m:
        g=[c*(1-math.cos(ph[i])) for i in m]; out=lambda u,i: u[3*i]*math.sin(ph[i])-u[3*i+1]*math.cos(ph[i]); cols=[]
        for i in m:
            e=[0.]*N; e[3*i],e[3*i+1]=math.sin(ph[i]),-math.cos(ph[i])
            for d in hold: e[d]=0.
            cols.append(K.solve(e))
        F=[[out(cj,i) for cj in cols] for i in m]; h=[out(u,i)-gi for i,gi in zip(m,g)]; act=[]
        for _ in range(3000):
            w=[h[r]-sum(F[r][k]*lam[k] for k in act) for r in range(len(m))]; j=max((r for r in range(len(m)) if r not in act),key=lambda r:w[r],default=None)
            if j is None or w[j]<1e-8: break
            act.append(j)
            while True:
                s=dense([[F[r][k] for k in act] for r in act],[h[r] for r in act])
                if min(s)>0:
                    lam=[0.]*len(m)
                    for r,v in zip(act,s): lam[r]=v
                    break
                al=min(lam[r]/(lam[r]-v) for r,v in zip(act,s) if v<=0)
                for r,v in zip(act,s): lam[r]+=al*(v-lam[r])
                top=max(lam); act=[r for r in act if lam[r]>1e-13*top]; lam=[lam[r] if r in act else 0. for r in range(len(m))]
        u=[a-sum(lam[r]*cols[r][d] for r in act) for d,a in enumerate(u)]
    M=[sum(k[2][i]*u[3*e+i] for i in range(6)) for e,k in enumerate(ke)]; M.append(-sum(ke[-1][5][i]*u[3*(n-1)+i] for i in range(6)))
    return [math.degrees(p) for p in ph],[u[3*i]*math.sin(p)-u[3*i+1]*math.cos(p) for i,p in enumerate(ph)],[-u[3*i+1] for i in range(n+1)],M,dict((math.degrees(ph[i]),l) for i,l in zip(m,lam)),-u[3*n+1]
if __name__=='__main__':
    R,t,b,E=50.,2.,10.,210000.; I=b*t**3/12
    r=ring(R,t,b,E,P=20.,free=True); print('squeezed between two points: %.5f, book 0.1488 P R^3/EI = %.5f (+ stretching); moment at the top %.3f, book 0.3183 P R = %.3f'%(r[5],.1488*20*R**3/E/I,abs(r[3][-1]),.3183*20*R))
    for k in (dict(P=20.),dict(q=.02),dict(P=20.,c=.3),dict(q=.02,c=.3),dict(q=.02,c=1.)):
        for n in (120,360):
            a,w,d,M,lam,top=ring(R,t,b,E,n=n,every=2 if n==360 else 1,**k); i=[x for x in lam if lam[x]>0]
            print(k,n,'top down %.4f, bottom up %.4f, cradle up %.4f, touches at %s (%d points), moment top %.2f bottom %.2f'%(top,-d[0],2*sum(l*math.cos(math.radians(x)) for x,l in lam.items()),i[:3]+['..']+i[-3:],len(i),M[-1],M[0]),flush=True)
