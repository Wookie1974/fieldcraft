"""The checks beside the three steps: FieldCraft's own fatigue, the wall against the exact solution, and the pressure the vessel cannot hold."""
import life,linear,overload,model,sys
from life import *
# 1. results.fatigue on the linear step, 0 to p
for kind,n in (('quad8',4),('quad8',8),('quad4',2),('quad4',4),('quad4',8)):
    ex=[("model.material.strength",{"name":"S355","yield":FY,"ultimate":FU}),("model.material.fatigue",{"name":"S355","fatigue":{"curve":{"type":"table","points":[{"cycles":1e3,"amplitude":.9*FU},{"cycles":1e6,"amplitude":SE}]},"endurance_limit":SE}})]
    for p in (35,50):
        c=base(mesh(n,kind))+ex+[("model.load.create",{"name":"p","type":"pressure","set":"inside","magnitude":p}),("model.step.create",{"name":"Work","procedure":{"type":"static"},"boundary_conditions":["axis","flange"],"loads":["p"]}),
            ("model.fatigue.set",{"step":"Work","loading":{"type":"constant_amplitude","max":1,"min":0},"measure":"signed_von_mises","mean_stress":"goodman"}),("solve.static",{"step":"Work"}),("results.fatigue",{"step":"Work"})]
        r=run(c)[-1]; m=r['min_life']; print('%s %d, 0 to %d MPa: safety %.3f (use %.2f), amplitude %.1f mean %.1f life %s | %s'%(kind,n,p,r['min_safety_factor']['value'],1/r['min_safety_factor']['value'],m['stress_amplitude'] if m else 0,m['mean_stress'] if m else 0,m and m['life'],[w[:80] for w in r['warnings']]))
