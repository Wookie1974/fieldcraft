"""A very stiff block pressed on a gasket with 20 MPa, then pushed sideways until a quarter of the gasket is open, against the exact solution of a rigid block: the closure is linear over the width, forces and moments balance."""
import sys,os; sys.path[:0]=[os.path.join(os.path.dirname(os.path.abspath(__file__)),'../..')]; from fc import run
W,ARM,Q,EP,EL=40.,12.5,20.,500.,3000.      # the push acts 12.5 mm above the middle of the gasket
def exact(tilt,n=2000):
    """centre closure and slope of it: for each slope the closure that balances the force, and the slope that balances the moment, both by halving"""
    M=tilt*W*ARM; m=Q/EP
    def R(a,b):
        F=MM=0.
        for i in range(n):
            x=(i+.5)/n*W-W/2; c=a+b*x; p=EP*c if c>m else max(0.,Q-EL*(m-c)); F+=p*W/n; MM+=p*x*W/n
        return F-Q*W,MM-M
    def centre(b):
        lo,hi=-.5,.5
        for _ in range(45): a=(lo+hi)/2; lo,hi=(a,hi) if R(a,b)[0]<0 else (lo,a)
        return a
    lo,hi=0.,.02
    for _ in range(40): b=(lo+hi)/2; lo,hi=(b,hi) if R(centre(b),b)[1]<0 else (lo,b)
    return centre(b),b,0
def model(tilt,n):
    box=lambda z0,z1: [[0,0,z0],[W,0,z0],[W,4,z0],[0,4,z0],[0,0,z1],[W,0,z1],[W,4,z1],[0,4,z1]]
    c=[("model.units",{"system":"mm-t-s-N-MPa"}),("mesh.block",{"body":"S","kind":"hex20","corners":box(1,13),"divisions":[n,1,1],"faces":{"1":"bot","2":"top"}}),("mesh.block",{"body":"G","kind":"hex20","corners":box(0,1),"divisions":[n,1,1],"faces":{"1":"bot","2":"top"}})]
    S=lambda s,b,f=None: c.append(("model.set.create",{"name":s,"geometry":[{"body":b,**({"face":f} if f else {})}]}))
    S('S','S');S('G','G');S('stop','S','top');S('gbot','G','bot')
    c+=[("model.material.create",{"name":"S","elastic":{"type":"isotropic","young":1e9,"poisson":0}}),("model.material.create",{"name":"G","elastic":{"type":"isotropic","young":EP,"poisson":0},"gasket":{"loading":[{"strain":.1,"stress":50}],"unloading":[{"stress":0,"modulus":EL}]}})]
    c+=[("model.section.create",{"name":a,"set":a,"material":a,"kind":{"type":"solid"}}) for a in 'SG']+[("model.boundary_condition.create",{"name":"b","type":"fixed","target":{"set":"gbot"}}),("model.load.create",{"name":"p","type":"pressure","set":"stop","magnitude":Q}),("model.load.create",{"name":"v","type":"traction","set":"stop","vector":[tilt,0,0]})]
    N={"type":"nonlinear_static","nonlinear_geometry":False,"initial_increment":.1,"max_increment":.1,"line_search":True}
    c+=[("model.step.create",{"name":"T","procedure":N,"boundary_conditions":["b"],"loads":["p"]}),("model.step.create",{"name":"P","procedure":{**N,"continues_from":"T"},"boundary_conditions":["b"],"loads":["p","v"]}),("solve.nonlinear",{"step":"P"}),("solve.probe",{"step":"P","at":[[0,0,1],[W,0,1]]})]
    q=run(c)[-1]['nodes']; return [-x['displacement'][2] for x in q]
if __name__=='__main__':
    for tilt in (4.,8.,12.):
        a,b,_=exact(tilt); m=Q/EP; opened=max(0.,min(1.,((m-Q/EL-a)/b+W/2)/W)); print('pushed %g MPa: open on %.0f %% of the width; closure left and right, exact: %.5f %.5f'%(tilt,100*opened,a-b*W/2,a+b*W/2))
        for n in (10,40): print('   %d elements: %.5f %.5f'%(n,*model(tilt,n)))
