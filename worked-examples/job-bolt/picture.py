"""The hanger lifted by 3 mm: plastic strain on the moved shape."""
from job import *
g=build(1,.3,quarter=True,dT=-31.9,geo=False,mi=30,lower=1.5,shank=False); g.hold('low','topD',(None,0,0)); g.step('Tighten',['tighten'],bc=g.bc+[move(g,'still','topU',(None,None,0))],initial_increment=.5,**g.k); g.step('Pull',['tighten'],after='Tighten',bc=g.bc+[move(g,'up','topU',(None,None,3.))],**g.k)
r=g.solve('Tighten','Pull',more=[("results.contour",{"step":"Pull","field":"equivalent_plastic_strain","bands":10,"range":{"min":0,"max":.05}}),("results.deformed",{"step":"Pull","show":True,"scale":1}),("view.image.save",{"path":HERE+"/hanger.png","size":[1500,950],"camera":{"yaw":-60,"pitch":12}})])
print(r if isinstance(r,str) else r[1][-1])
