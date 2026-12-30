"""The hole's edge in service, hole 40: plastic strain on the true shape."""
from job import *
j=lug(60,plastic=True); N=push(j,(SER,ED),False)
r=j.solve([("solve.nonlinear",{"step":q}) for q in N]+[("results.contour",{"step":N[-1],"field":"von_mises","bands":10,"range":{"min":0,"max":400}}),("view.image.save",{"path":HERE+"/lug.png","size":[1300,800],"camera":{"yaw":-90,"pitch":89,"distance":330,"target":[-20,30,0]}})]); print(r if isinstance(r,str) else r[-1])
