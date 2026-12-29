# own matrices (numpy): the paper's plane frame, full and after its Guyan reduction; and the earthquake response
import numpy as np
from tower import *
def frame(kscale=1.,steel=7850.):
    ys=sorted(Y+SPL); nid={}
    def nd(x,y): return nid.setdefault((round(x,6),round(y,6)),len(nid))
    M=[]
    for i in range(6):
        for a,b in zip(ys,ys[1:]): s=sum(1 for z in SPL if z<=a+1e-9); M.append((nd(6.1*i,a),nd(6.1*i,b),*prop((CO if i in(0,5) else CI)[s]),0.))
    ex={'L1':2.54e5,'L2':2.70e5,'roof':2.79e5}
    for l in name[2:]:
        for i in range(5): M.append((nd(6.1*i,Y[lev[l]]),nd(6.1*i+6.1,Y[lev[l]]),*prop(beam(l)),ex.get(l,2.63e5)/30.48))
    P=np.array([k for k in nid]); n=len(P); K=np.zeros((3*n,3*n)); Ms=np.zeros_like(K); E=2e11*kscale
    for a,b,A,I,m in M:
        d=P[b]-P[a]; L=np.hypot(*d); c,s=d/L; rA=steel*A+m
        k=np.zeros((6,6)); k[np.ix_([0,3],[0,3])]=E*A/L*np.array([[1,-1],[-1,1]]); q=E*I/L**3
        k[np.ix_([1,2,4,5],[1,2,4,5])]=q*np.array([[12,6*L,-12,6*L],[6*L,4*L*L,-6*L,2*L*L],[-12,-6*L,12,-6*L],[6*L,2*L*L,-6*L,4*L*L]])
        g=np.zeros((6,6)); g[np.ix_([0,3],[0,3])]=rA*L/6*np.array([[2,1],[1,2]])
        g[np.ix_([1,2,4,5],[1,2,4,5])]=rA*L/420*np.array([[156,22*L,54,-13*L],[22*L,4*L*L,13*L,-3*L*L],[54,13*L,156,-22*L],[-13*L,-3*L*L,-22*L,4*L*L]])
        T=np.zeros((6,6)); R=np.array([[c,s,0],[-s,c,0],[0,0,1]]); T[:3,:3]=R; T[3:,3:]=R; ix=[3*a,3*a+1,3*a+2,3*b,3*b+1,3*b+2]
        K[np.ix_(ix,ix)]+=T.T@k@T; Ms[np.ix_(ix,ix)]+=T.T@g@T
    # rigid floors, supports
    cols=[]; lab=[]; m={}
    for i,(x,y) in enumerate(P):
        l=[j for j,z in enumerate(Y) if abs(z-y)<1e-6]
        for d in range(3):
            if y<1e-6 and d<2: continue
            if d==0 and l:
                if name[l[0]]=='L1': continue
                m.setdefault(l[0],[]).append(3*i)
            else: v=np.zeros(3*n); v[3*i+d]=1; cols.append(v); lab.append((d,x,y))
    for l,ix in m.items(): v=np.zeros(3*n); v[ix]=1; cols.append(v); lab.append((0,None,Y[l]))
    B=np.array(cols).T; return B.T@K@B,B.T@Ms@B,lab,B
def eig(K,M,n=12):
    L=np.linalg.cholesky(M); Li=np.linalg.inv(L); w,v=np.linalg.eigh(Li@K@Li.T); return np.sqrt(w[:n].clip(0))/2/np.pi,(Li.T@v)[:,:n]
if __name__=="__main__":
    K,M,lab,B=frame(); print('DOFs',len(K)); print('own frame, full  ',np.round(eig(K,M)[0],3))
    lv=set(round(y,6) for y in Y[2:]); act=[i for i,(d,x,y) in enumerate(lab) if d==0 or (d==1 and round(y,6) in lv and abs(x-6.1)<1e-6 or d==1 and round(y,6) in lv and abs(x-24.4)<1e-6)]
    dep=[i for i in range(len(lab)) if i not in act]; T=np.vstack([np.eye(len(act)),-np.linalg.solve(K[np.ix_(dep,dep)],K[np.ix_(dep,act)])]); o=act+dep
    print('Guyan reduced to',len(act),np.round(eig(T.T@K[np.ix_(o,o)]@T,T.T@M[np.ix_(o,o)]@T)[0],3)); print('paper            ',[.26,.75,1.30,1.83,2.40,2.80,3.00,3.21,3.63,4.31])
