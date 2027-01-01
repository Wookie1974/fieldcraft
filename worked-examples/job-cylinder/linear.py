"""Step 1: the working pressure, in a linear step."""
from model import *
def lame(r,p=P,a=A,b=B): k=p*a*a/(b*b-a*a); return k*(1+b*b/r/r),k*(1-b*b/r/r),k     # hoop, radial, along the axis
def vm(h,r,z): return math.sqrt(.5*((h-r)**2+(r-z)**2+(z-h)**2))
def solve(n,kind='quad8',r=R,t=T,extra=()):
    c=base(mesh(n,kind,r,t))+[("model.load.create",{"name":"p","type":"pressure","set":"inside","magnitude":P}),("model.step.create",{"name":"Work","procedure":{"type":"static"},"boundary_conditions":["axis","flange"],"loads":["p"]}),*extra,("solve.static",{"step":"Work"}),
       ("solve.probe",{"step":"Work","set":"fillet"}),("solve.probe",{"step":"Work","at":[[A,180,0],[B,180,0],[0,0,0],[0,t,0]]}),("results.reactions",{"step":"Work","sets":["flange"]}),("mesh.quality",{})]
    return run(c)
if __name__=='__main__':
    h=lame(A); print('by hand, wall: inside hoop %.1f radial %.1f along %.1f von Mises %.1f; outside hoop %.1f; force %.0f N'%(*h,vm(*h),lame(B)[0],P*math.pi*A*A))
    for kind in ('quad8','quad4'):
        for n in (2,4,8,16):
            r=solve(n,kind); s,f,w,q=r[-5:-1]; m=max(f['nodes'],key=lambda x:x['von_mises']); g=max(f['nodes'],key=lambda x:x['principal'][0]); N=w['nodes']
            print('%s %2d: %6d unknowns | wall hoop %.2f radial %.2f along %.2f vM %.2f, outside hoop %.2f | fillet vM %.1f, largest pull %.1f | force %s | outside of the bottom %.1f | %s'%(kind,n,s['dofs'],N[0]['stress'][2],N[0]['stress'][0],N[0]['stress'][1],N[0]['von_mises'],N[1]['stress'][2],m['von_mises'],g['principal'][0],q['total']['force'],N[2]['von_mises'],s['warnings']))
