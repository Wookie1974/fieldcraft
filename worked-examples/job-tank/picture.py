"""The first buckling shape of the tank in the wind, without the ring."""
from model import *
b=Tank(n=240,m=48); b.wind(); b.step('B',{"type":"buckle","modes":1})
b.solve([("solve.buckle",{"step":"B"}),("results.contour",{"step":"B","field":"displacement","bands":10}),("view.image.save",{"path":HERE+"/buckled.png","size":[1200,900],"camera":{"yaw":-35,"pitch":22}})])
