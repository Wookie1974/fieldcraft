"""residual.svg and stress.png"""
from overload import *; from chart import chart; import overload,model
r=solve(8,120,[[0,0],[.5,1],[1,0]],steps=.025,extra=[("solve.probe",{"step":"Over","at":[[50+i,180,0] for i in range(0,21,2)]})])
S=sorted({(round(x['xyz'][0],2),x['stress'][2]) for x in r[-1]['nodes']})
xs=[50+.1*i for i in range(201)]
chart(H+'/residual.svg','Hoop stress left in the wall after one overload of 1,200 bar','radius, mm','MPa',(50,70),(-100,40),[('exact solution (Hill)','#c2410c',[(x,residual(x,120)) for x in xs],'line'),('FieldCraft','#1d4ed8',S,'dots')],range(50,71,5),range(-100,41,20),left=False)
c=base(mesh(8))+[("model.load.create",{"name":"p","type":"pressure","set":"inside","magnitude":P}),("model.step.create",{"name":"Work","procedure":{"type":"static"},"boundary_conditions":["axis","flange"],"loads":["p"]}),("solve.static",{"step":"Work"}),("results.contour",{"step":"Work","field":"von_mises"}),
   ("view.image.save",{"path":H+"/stress.png","size":[1200,900],"camera":{"yaw":0,"pitch":90,"target":[36,42,0],"distance":170}})]
print(run(c)[-1])
