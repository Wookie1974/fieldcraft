# response of the pre-earthquake model to the El Centro record from FieldCraft's modes and participation factors
from check import *
def sdof(w,z,a,dt):
    """exact step for a piecewise linear ground acceleration (Nigam and Jennings 1969): relative displacement and absolute acceleration"""
    A=np.array([[0,1],[-w*w,-2*z*w]]); big=np.zeros((4,4)); big[:2,:2]=A; big[:2,2]=[0,-1]; big[2,3]=1.
    E=np.eye(4); t=np.eye(4)
    s=20; X=big*dt/2**s
    for k in range(1,12): t=t@X/k; E=E+t
    for _ in range(s): E=E@E
    x=np.zeros(2); D=[0.];Ac=[0.]
    for p,q in zip(a,a[1:]): 
        v=E@np.array([x[0],x[1],p,(q-p)/dt]); x=v[:2]; D.append(x[0]); Ac.append(-2*z*w*x[1]-w*w*x[0])
    return np.array(D),np.array(Ac)
rec=[[float(x) for x in l.split()] for l in open(sys.argv[1]) if len(l.split())==2]; dt=.02; n=4; ag=np.array([r[1] for r in rec])*9.81
ag=np.interp(np.arange(0,(len(ag)-1)*n+1)/n,np.arange(len(ag)),ag); dt/=n; print('peak ground acceleration %.3f m/s2 (paper 3.417)'%abs(ag).max())
nm=20; c,N=model(kscale=1.21/1.0,modes=nm); r=run(c)[-1]; f=[m['frequency'] for m in r['modes']]; print('frequencies',[round(x,3) for x in f][:12],'paper pre-earthquake .29 .83 1.43 2.01 2.64 3.08 3.30 3.53 3.99 4.74')
lv=['L%d'%k for k in range(2,21)]+['roof']; pt=[N[(0.,round(Y[lev[l]],6))] for l in lv]
rs=run(c+[("solve.probe",{"step":"F","nodes":pt,"mode":k+1}) for k in range(nm)])[-nm:]
Phi=np.array([[ {x['node']:x for x in q['nodes']}[p]['shape'][0] for q in rs] for p in pt]); G=np.array([m['participation'][0] for m in r['modes']])
ms=np.array([2.83e5]+[2.76e5]*18+[2.92e5]); s=(ms@Phi)/np.where(abs(G)>1,G,np.nan); print('sum m phi / participation',np.round(s[:8],3))
w1=2*np.pi*f[0]; X=0;Aabs=0
for k in range(nm):
    if abs(G[k])<30: continue
    w=2*np.pi*f[k]; z=min(.02*w/w1,.10); D,A=sdof(w,z,ag,dt); X=X+np.outer(Phi[:,k]*G[k],D); Aabs=Aabs+np.outer(Phi[:,k]*G[k],A)
h=np.array([5.49]+[3.96]*19); dr=np.diff(np.vstack([0*X[0],X]),axis=0)/h[:,None]
print('floor displacement %.3f m (paper 0.380)'%abs(X).max()); print('storey drift ratio %.3e (paper 6.230e-3)'%abs(dr).max()); print('absolute acceleration %.2f m/s2 (paper 3.14)'%abs(Aabs).max()); print('base shear %.3e N (paper 4.353e6)'%abs(ms@Aabs).max())
