"""A mass at the end of a clamped bar 200 x 10 x 10, on a reference point coupled to the end face. The mass weighs as much as the bar. Exact: Euler and Bernoulli's bar with a mass at its end,
1 + cos b cosh b + b (cos b sinh b - sin b cosh b) = 0. Then the same bar pulled along by a point 50 mm beyond its end: the force there bends it with that arm."""
from ties import *
def root(m):
    q=lambda b:1+math.cos(b)*math.cosh(b)+m*b*(math.cos(b)*math.sinh(b)-math.sin(b)*math.cosh(b)); lo,hi=.1,1.9
    for _ in range(80):
        x=(lo+hi)/2
        if q(lo)*q(x)>0: lo=x
        else: hi=x
    return lo
b=root(1.); fm=b*b/2/math.pi*math.sqrt(E*I/RHO/A/L**4); arm=50.; far=(L**3/3+arm*L*L+arm*arm*L)/E/I+L/K
for k in KINDS:
    for kind in ('kinematic','distributing'):
        e,fo=KINDS[k]; base=[("model.units",{"system":"mm-t-s-N-MPa"}),("model.material.create",{"name":"Steel","elastic":{"type":"isotropic","young":E,"poisson":NU},"density":RHO}),box('A',0,L,e,[40,4,4],{"6":"root","4":"tip"}),g('A','A'),g('root','A','root'),g('tip','A','tip'),
            ("model.section.create",{"name":"A","set":"A","material":"Steel","kind":{"type":"solid"},**({"formulation":fo} if fo else {})}),("model.boundary_condition.create",{"name":"fix","type":"fixed","target":{"set":"root"}})]
        pt=lambda x:[("model.reference_point.create",{"name":"P","xyz":[x,a/2,a/2]}),("model.coupling.create",{"name":"end","reference_point":"P","set":"tip","kind":kind})]
        v=run(base+pt(L)+[("model.mass.create",{"name":"m","target":{"reference_point":"P"},"mass":RHO*A*L}),("model.step.create",{"name":"S","procedure":{"type":"frequency","modes":2},"boundary_conditions":["fix"],"loads":[]}),("solve.frequency",{"step":"S"})])[-1]
        u=run(base+pt(L+arm)+[("model.load.create",{"name":"F","type":"force","target":{"reference_point":"P"},"vector":[0,0,-1]}),("model.step.create",{"name":"S","procedure":{"type":"static"},"boundary_conditions":["fix"],"loads":["F"]}),("solve.static",{"step":"S"})])[-1]
        print('%-6s %-13s first frequency %.4f of the exact one; the point beyond the end sinks %.4f of the exact way | %s'%(k,kind,v['modes'][0]['frequency']/fm,-point(u)['displacement'][2]/far,'; '.join(v['warnings']+u['warnings'])[:200]))
