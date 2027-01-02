"""Stress under pressure, weight and water."""
from job import *
b=build(10); p=b.pressure(P); b.solve({'All':['water','steel']+p},keep=[("results.contour",{"step":"All","field":"von_mises","bands":10}),("view.image.save",{"path":HERE+"/stress.png","size":[1200,800],"camera":{"yaw":40,"pitch":14}})])
