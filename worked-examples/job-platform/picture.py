from job import *
V=lambda f,yaw=-60,pitch=22,dist=9200:("view.image.save",{"path":HERE+"/"+f,"size":[1100,800],"camera":{"yaw":yaw,"pitch":pitch,"target":[1500,1000,-1450],"distance":dist,"fov":35}})
show=lambda top:[("results.contour",{"step":"Sx","field":"von_mises","bands":10,"range":{"min":0,"max":top}}),("results.deformed",{"step":"Sx","show":True,"scale":10}),("view.style",{"style":"shaded"})]
if AFTER: m,c=model('shells',15.); run(c+[("solve.static",{"step":"Sx"})]+show(180)+[V('after.png',-60,22)]+[("view.image.save",{"path":HERE+"/corner-after.png","size":[1100,800],"camera":{"yaw":-35,"pitch":-12,"target":[2980,30,-150],"distance":900,"fov":35}})])
else:
    for kind in ('shells','beams'):
        m,c=model(kind,25.); run(c+[("solve.static",{"step":"Sx"})]+show(180)+[V(kind+'.png')])
    m,c=model('shells',25.); run(c+[("solve.buckle",{"step":"Buckle"}),("results.modes",{"step":"Buckle","mode":1}),("view.style",{"style":"shaded"}),("results.modes",{"step":"Buckle","mode":3}),V('buckle3.png',-60,40)])
