"""A mass on a spring under a half-sine shock: exact answer, and FieldCraft's. mm, t, s, N."""
import sys,os,math; HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE+'/..')
from fc import run
def pulse(w,z,A,tau,T,n):
    """relative movement u of u'' + 2 z w u' + w**2 u = -a(t), a = A sin(pi t / tau) while t < tau; exact: during the pulse the steady part plus a free swing, after it a free swing"""
    p=math.pi/tau; wd=w*math.sqrt(1-z*z); D=(w*w-p*p)**2+(2*z*w*p)**2; S=-A*(w*w-p*p)/D; C=A*2*z*w*p/D                     # steady: S sin pt + C cos pt
    def free(u0,v0,t): e=math.exp(-z*w*t); return e*(u0*math.cos(wd*t)+(v0+z*w*u0)/wd*math.sin(wd*t))
    def vfree(u0,v0,t): h=1e-7; return (free(u0,v0,t+h)-free(u0,v0,t-h))/2/h
    on=lambda t:S*math.sin(p*t)+C*math.cos(p*t)+free(-C,-S*p,t); u1=on(tau); v1=S*p*math.cos(math.pi)-C*p*math.sin(math.pi)+vfree(-C,-S*p,tau)
    return [(t,on(t) if t<=tau else free(u1,v1,t-tau)) for t in (T*i/n for i in range(n+1))]
def factor(f,tau,z=0.,n=20000):
    """largest spring force over mass times peak acceleration"""
    w=2*math.pi*f; return max(abs(u) for t,u in pulse(w,z,1.,tau,tau+3/f,n))*w*w
def superpose(y,dt,tau):
    """the answer to a half-sine load from the answer y to the same load put on at once and held: every rise of the pulse is a small sudden load (Duhamel). Trapezoidal rule on the solver's own times"""
    p=math.pi/tau; n=len(y); out=[]
    for i in range(n):
        s=0.; m=min(i,int(math.floor(tau/dt+1e-9)))
        for j in range(m): s+=(p*math.cos(p*j*dt)*y[i-j]+p*math.cos(p*(j+1)*dt)*y[i-j-1])*dt/2
        out.append(s)
    return out
def single(m,k): return [("model.units",{"system":"mm-t-s-N-MPa"}),("mesh.node.add",{"label":1,"xyz":[0,0,0]}),("model.set.create",{"name":"m","nodes":[1]}),("model.mass.create",{"name":"box","target":{"set":"m"},"mass":m}),
    ("model.spring.create",{"name":"k","type":"spring","stiffness":k,"first":{"set":"m"},"direction":{"dof":1}}),("model.boundary_condition.create",{"name":"line","type":"displacement","target":{"set":"m"},"values":[None,0,0,None,None,None]})]
if __name__=='__main__':
    m,f,A,tau,T=.006,90.,30*9806.65,.011,.044; w=2*math.pi*f; k=m*w*w; exact=lambda z:max(abs(u) for t,u in pulse(w,z,A,tau,T,8000))
    print('30 g for 11 ms on 90 Hz: the spring force is %.3f times mass x 30 g without damping'%factor(f,tau))
    for z in (0.,.02,.05):
        for n in (10,20,40,100):
            dt=tau/round(tau*f*n); N=round(T/dt)
            r=run(single(m,k)+[("model.load.create",{"name":"F","type":"force","target":{"set":"m"},"vector":[-m*A,0,0]}),("model.step.create",{"name":"S","procedure":{"type":"implicit_dynamic","end_time":T,"increment":dt*(1+1e-9),"history_interval":dt,"history_nodes":"m","damping":{"alpha":2*z*w,"beta":0}},"boundary_conditions":["line"],"loads":["F"]}),
                ("solve.implicit_dynamic",{"step":"S"}),("solve.history",{"step":"S"})])
            h=r[-1]; y=[q[0] for q in (h['nodes'][0]['displacement'] if 'nodes' in h else h['history_nodes'][0]['displacement'])]; u=superpose(y,T/(len(y)-1),tau); sw=max(abs(v) for v in y)
            wd=w*math.sqrt(1-z*z); step=m*A/k*(1+math.exp(-z*w*math.pi/wd)); print('damping %.0f %%, %3d steps in a swing: sudden load, largest %.4f mm (exact %.4f, %+.1f %%); half-sine by superposition %.4f (exact %.4f, %+.1f %%)%s'%(z*100,n,sw,step,(sw/step-1)*100,max(abs(v) for v in u),exact(z),(max(abs(v) for v in u)/exact(z)-1)*100,' '.join(['| says:']+r[-2]['warnings']) if r[-2]['warnings'] else ''))
    for s in (1.,.5,.2,.1):
        r=run(single(m,k)+[("model.amplitude.create",{"name":"shock","type":"tabular","points":[{"time":tau*i/200,"value":math.sin(math.pi*i/200)} for i in range(201)]}),("model.load.create",{"name":"F","type":"force","target":{"set":"m"},"vector":[-m*A,0,0],"amplitude":"shock"}),
            ("model.step.create",{"name":"S","procedure":{"type":"explicit_dynamic","end_time":T,"dt_scale":s*.9,"history_nodes":"m","history_interval":1e-5},"boundary_conditions":["line"],"loads":["F"]}),("solve.explicit",{"step":"S"}),("solve.history",{"step":"S"})])
        h=r[-1]; y=[q[0] for q in (h['nodes'][0]['displacement'] if 'nodes' in h else h['history_nodes'][0]['displacement'])]; print('explicit with the pulse itself, %.0f steps in a swing: largest %.4f (exact %.4f, %+.1f %%), energy balance %.1f %% %s'%(r[-2]['increments']/T/f,max(map(abs,y)),exact(0),(max(map(abs,y))/exact(0)-1)*100,r[-2]['energy_balance']*100,'| says '+r[-2]['warnings'][-1] if r[-2]['warnings'] else ''))
