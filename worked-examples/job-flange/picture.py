"""The flange under pressure: von Mises stress, moved 50 times too far."""
from job import *
c=model(8.,4.,500.,'tie')+[("model.boundary_condition.create",{"name":"u","type":"displacement","target":{"set":"ends"},"values":[None,None,-.1366,None,None,None]})]+pressure(4.)
c+=[("model.step.create",{"name":"Press","procedure":{"type":"static"},"boundary_conditions":['x0','y0','g0','u'],"loads":LOADS}),("solve.static",{"step":"Press"}),("results.contour",{"step":"Press","field":"von_mises","bands":10,"range":{"min":0,"max":250}}),("results.deformed",{"step":"Press","show":True,"scale":50}),("view.image.save",{"path":HERE+"/flange.png","size":[1100,900],"camera":{"yaw":-135,"pitch":18,"distance":290,"target":[55,55,45]}})]
run(c)
