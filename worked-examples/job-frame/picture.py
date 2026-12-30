"""The two pictures of the report: the first proposal swinging sideways, and the stress in the proposed frame during the emergency stop."""
import os,sys
if len(sys.argv)<2:
    os.system('%s %s modes'%(sys.executable,__file__)); os.environ['FEET']='150,700,1300,1850'
from model import *
f=Frame(4)                                                                   # a coarse mesh: its lines do not hide the colours
if len(sys.argv)>1:
    f.c.append(("model.step.create",{"name":"Modes","procedure":{"type":"frequency","modes":3},"boundary_conditions":list(f.feet)}))
    f.solve([("solve.frequency",{"step":"Modes"}),("results.modes",{"step":"Modes","mode":1}),("results.contour",{"step":"Modes","field":"displacement","bands":10}),("view.image.save",{"path":HERE+"/sideways.png","size":[1300,750],"camera":{"yaw":-60,"pitch":24,"distance":2900}})])
else:
    n,_,g,F,m=[x for x in table() if x[0]=='Stoppp'][0]; f.case(n,g,F,m)
    f.solve([("solve.static",{"step":n}),("results.contour",{"step":n,"field":"von_mises","bands":10}),("view.image.save",{"path":HERE+"/stop.png","size":[1300,750],"camera":{"yaw":-60,"pitch":24,"distance":2900}})])
