from job import *
c=model(12.5); c=[x for x in c if not (x[0].startswith('solve') or x[0]=='results.reactions')]+[("solve.static",{"step":"LC2"}),("results.contour",{"step":"LC2","field":"von_mises","bands":10,"range":{"min":0,"max":250}}),("results.deformed",{"step":"LC2","show":True,"scale":60}),("view.image.save",{"path":os.path.abspath("lc2.png"),"size":[1500,850],"camera":{"yaw":-60,"pitch":22}})]
print(run(c)[-1])
