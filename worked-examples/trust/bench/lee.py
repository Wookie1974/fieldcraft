"""Lee's frame as an elastica: column L from the hinge B up, stiff corner, beam L to the hinge C, load P down at 0.2 L from the corner. No stretching, no shear. Everything over L, load as P L^2/(E I). PYTHONPATH=numpy"""
import numpy as np,math
def path(z,n=200):
    "z = (Hx, Hy, turn at B, P): integrate the two bars; returns what must vanish at C and where A is"
    Hx,Hy,tb,P=z; h=1/n
    # state: angle of the axis, curvature, x, y. Moment of what lies before the cut: curvature' = t x F (E I = 1)
    def bar(s,Fx,Fy,l,m):
        k=l/m
        f=lambda s:np.array([s[1],(Fy*math.cos(s[0])-Fx*math.sin(s[0])),math.cos(s[0]),math.sin(s[0])])
        for _ in range(m): a=f(s); b=f(s+k/2*a); c=f(s+k/2*b); d=f(s+k*c); s=s+k/6*(a+2*b+2*c+d)
        return s
    s=bar(np.array([math.pi/2+tb,0.,0.,0.]),Hx,Hy,1.,n); s[0]-=math.pi/2; s=bar(s,Hx,Hy,.2,n//4); A=(s[2]-.2,s[3]-1); s=bar(s,Hx,Hy-P,.8,n); return np.array([s[1],s[2]-1,s[3]-1]),A
def trace(ds=.05,N=900):
    z=np.array([0.,0.,0.,0.]); W=np.array([1/20,1/20,1.,1/20]); t=np.array([0,0,0,1.]); o=[(0.,0.,0.)]
    for k in range(N):
        y=z+t*ds/np.linalg.norm(t*W)
        for _ in range(12):
            r,A=path(y); J=np.array([(path(y+e)[0]-r)/1e-6 for e in np.eye(4)*1e-6]).T; M=np.vstack([J,(t*W*W)]); R=np.append(r,np.dot(t*W*W,y-z)-ds*np.linalg.norm(t*W)); d=np.linalg.solve(M,-R); y=y+d
            if np.abs(d).max()<1e-10: break
        t=y-z; z=y; o.append((z[3],path(z)[1][0],path(z)[1][1]))
        if o[-1][2]<-.95 or z[3]>40: break
    return o
if __name__=='__main__':
    o=trace()
    for a,b,c in zip(o,o[1:],o[2:]):
        for i,nm in ((0,'load'),(2,'down'),(1,'side')):
            if (b[i]-a[i])*(c[i]-b[i])<0: print('turning point of the %s: P L2/EI %.3f, A moves side %.4f, down %.4f of L'%(nm,*b))
    print('end',o[-1],len(o))
