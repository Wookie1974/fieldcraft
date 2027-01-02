"""The foot with the empty bridge, moved 30 times too far."""
from job import *
V=(('foot.png',14,16,850),)
f=Foot(1,N=50e3); f.solve([("results.deformed",{"step":"S","scale":30}),("results.contour",{"step":"S","field":"von_mises","bands":10,"range":{"min":0,"max":300}}),*[("view.image.save",{"path":HERE+"/"+n,"size":[1200,800],"camera":{"yaw":y,"pitch":p,"target":[0,100,40],"distance":d}}) for n,y,p,d in V]]); print(f.r[2]['contour']['range'],[f.m.xyz[f.r[2]['contour']['range']['max']['node']-1]])
