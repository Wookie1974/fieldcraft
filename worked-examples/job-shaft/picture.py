from job import *
c=mesh(12,2.4,1.); c=model(c,nodes(c)); print(len(c))
c+=[("model.step.create",{"name":"Both","procedure":{"type":"static"},"boundary_conditions":["A","B","G"],"loads":["belt_z","gear_z","torque"]}),("solve.static",{"step":"Both","max_factor_entries":1200000000}),
    ("results.contour",{"step":"Both","field":"von_mises","bands":10,"range":{"min":0,"max":150}}),("results.deformed",{"step":"Both","show":True,"scale":100}),
    ("view.style",{"style":"shaded"}),("view.image.save",{"path":HERE+"/shaft.png","size":[1500,560],"camera":{"yaw":-20,"pitch":38,"fit":True,"fov":0}})]
r=run(c); print(r[-5]['dofs'])
