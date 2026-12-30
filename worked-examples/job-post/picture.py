"""The picture of the report: von Mises on the 5 mm mesh, the deflection drawn 200 times too large"""
from job import *
c=mesh(5); n=nodes(c); c,k=model(c,n); c=c[:k]
c+=[("results.contour",{"step":"Push","field":"von_mises","bands":10,"range":{"min":0,"max":50}}),("results.deformed",{"step":"Push","show":True,"scale":200}),
    ("view.image.save",{"path":HERE+"/post.png","size":[1200,1100],"camera":{"yaw":-55,"pitch":18}})]
print(run(c)[-1])
